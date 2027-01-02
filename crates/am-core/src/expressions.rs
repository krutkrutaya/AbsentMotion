//! Safe, bounded expression evaluator for animated layer properties.
//!
//! Supports numeric literals, identifiers (`time`, `fps`, `duration`, `width`, `height`,
//! `value`, `pi`), arithmetic (`+ - * / % ^`), comparisons, logical ops, ternary `c ? a : b`,
//! and built-in math/motion functions (`sin`, `cos`, `tan`, `abs`, `sqrt`, `pow`, `min`, `max`,
//! `clamp`, `lerp`, `floor`, `ceil`, `round`, `mod`, `smoothstep`, `wiggle`).

use std::collections::BTreeMap;
use std::f64::consts::PI;

/// Maximum AST evaluation steps/tokens to guarantee expressions cannot hang or OOM.
pub const MAX_EXPR_TOKENS: usize = 512;
pub const MAX_EXPR_DEPTH: usize = 32;

/// Evaluation context passed to every expression call.
#[derive(Debug, Clone, Default)]
pub struct ExprContext {
    pub time_sec: f64,
    pub fps: f64,
    pub duration_sec: f64,
    pub width: f64,
    pub height: f64,
    pub value: f64,
    pub vars: BTreeMap<String, f64>,
}

impl ExprContext {
    pub fn get_var(&self, name: &str) -> Option<f64> {
        match name {
            "time" | "t" => Some(self.time_sec),
            "fps" => Some(self.fps),
            "duration" | "dur" => Some(self.duration_sec),
            "width" | "w" => Some(self.width),
            "height" | "h" => Some(self.height),
            "value" | "val" => Some(self.value),
            "pi" | "PI" => Some(PI),
            other => self.vars.get(other).copied(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
    Comma,
    Question,
    Colon,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
    Bang,
}

/// Evaluate an expression string against `ctx`, returning a finite `f64`.
pub fn eval_expression(source: &str, ctx: &ExprContext) -> Result<f64, String> {
    let tokens = tokenize(source)?;
    if tokens.is_empty() {
        return Err("empty expression".to_string());
    }
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        ctx,
        depth: 0,
    };
    let result = parser.parse_ternary()?;
    if parser.pos < parser.tokens.len() {
        return Err("unexpected trailing tokens".to_string());
    }
    if result.is_finite() {
        Ok(result)
    } else {
        Ok(0.0)
    }
}

fn tokenize(src: &str) -> Result<Vec<Token>, String> {
    let mut out = Vec::new();
    let bytes = src.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if out.len() >= MAX_EXPR_TOKENS {
            return Err("expression exceeds maximum token count".to_string());
        }
        let ch = bytes[i] as char;
        if ch.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let next = if i + 1 < bytes.len() {
            bytes[i + 1] as char
        } else {
            '\0'
        };
        match ch {
            '+' => {
                out.push(Token::Plus);
                i += 1;
            }
            '-' => {
                out.push(Token::Minus);
                i += 1;
            }
            '*' => {
                out.push(Token::Star);
                i += 1;
            }
            '/' => {
                out.push(Token::Slash);
                i += 1;
            }
            '%' => {
                out.push(Token::Percent);
                i += 1;
            }
            '^' => {
                out.push(Token::Caret);
                i += 1;
            }
            '(' => {
                out.push(Token::LParen);
                i += 1;
            }
            ')' => {
                out.push(Token::RParen);
                i += 1;
            }
            ',' => {
                out.push(Token::Comma);
                i += 1;
            }
            '?' => {
                out.push(Token::Question);
                i += 1;
            }
            ':' => {
                out.push(Token::Colon);
                i += 1;
            }
            '<' if next == '=' => {
                out.push(Token::Le);
                i += 2;
            }
            '<' => {
                out.push(Token::Lt);
                i += 1;
            }
            '>' if next == '=' => {
                out.push(Token::Ge);
                i += 2;
            }
            '>' => {
                out.push(Token::Gt);
                i += 1;
            }
            '=' if next == '=' => {
                out.push(Token::Eq);
                i += 2;
            }
            '!' if next == '=' => {
                out.push(Token::Ne);
                i += 2;
            }
            '!' => {
                out.push(Token::Bang);
                i += 1;
            }
            '&' if next == '&' => {
                out.push(Token::And);
                i += 2;
            }
            '|' if next == '|' => {
                out.push(Token::Or);
                i += 2;
            }
            c if c.is_ascii_digit() || c == '.' => {
                let start = i;
                while i < bytes.len() && ((bytes[i] as char).is_ascii_digit() || bytes[i] == b'.') {
                    i += 1;
                }
                let val = src[start..i]
                    .parse::<f64>()
                    .map_err(|_| format!("invalid number '{}'", &src[start..i]))?;
                out.push(Token::Num(val));
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < bytes.len()
                    && ((bytes[i] as char).is_ascii_alphanumeric() || bytes[i] == b'_')
                {
                    i += 1;
                }
                out.push(Token::Ident(src[start..i].to_string()));
            }
            other => return Err(format!("unexpected character '{other}'")),
        }
    }
    Ok(out)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    ctx: &'a ExprContext,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) -> Option<&Token> {
        let tok = self.tokens.get(self.pos);
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn parse_ternary(&mut self) -> Result<f64, String> {
        let cond = self.parse_or()?;
        if matches!(self.peek(), Some(Token::Question)) {
            self.advance();
            let a = self.parse_ternary()?;
            if !matches!(self.advance(), Some(Token::Colon)) {
                return Err("expected ':' in ternary expression".to_string());
            }
            let b = self.parse_ternary()?;
            Ok(if cond.abs() > 1e-12 { a } else { b })
        } else {
            Ok(cond)
        }
    }

    fn parse_or(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_and()?;
        while matches!(self.peek(), Some(Token::Or)) {
            self.advance();
            let rhs = self.parse_and()?;
            lhs = if lhs.abs() > 1e-12 || rhs.abs() > 1e-12 {
                1.0
            } else {
                0.0
            };
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_cmp()?;
        while matches!(self.peek(), Some(Token::And)) {
            self.advance();
            let rhs = self.parse_cmp()?;
            lhs = if lhs.abs() > 1e-12 && rhs.abs() > 1e-12 {
                1.0
            } else {
                0.0
            };
        }
        Ok(lhs)
    }

    fn parse_cmp(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_add()?;
        loop {
            let op = match self.peek() {
                Some(Token::Lt) => 0,
                Some(Token::Le) => 1,
                Some(Token::Gt) => 2,
                Some(Token::Ge) => 3,
                Some(Token::Eq) => 4,
                Some(Token::Ne) => 5,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_add()?;
            lhs = if match op {
                0 => lhs < rhs,
                1 => lhs <= rhs,
                2 => lhs > rhs,
                3 => lhs >= rhs,
                4 => (lhs - rhs).abs() < 1e-9,
                _ => (lhs - rhs).abs() >= 1e-9,
            } {
                1.0
            } else {
                0.0
            };
        }
        Ok(lhs)
    }

    fn parse_add(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_mul()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => {
                    self.advance();
                    lhs += self.parse_mul()?;
                }
                Some(Token::Minus) => {
                    self.advance();
                    lhs -= self.parse_mul()?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_pow()?;
        loop {
            match self.peek() {
                Some(Token::Star) => {
                    self.advance();
                    lhs *= self.parse_pow()?;
                }
                Some(Token::Slash) => {
                    self.advance();
                    let rhs = self.parse_pow()?;
                    lhs = if rhs.abs() <= 1e-12 { 0.0 } else { lhs / rhs };
                }
                Some(Token::Percent) => {
                    self.advance();
                    let rhs = self.parse_pow()?;
                    lhs = if rhs.abs() <= 1e-12 {
                        0.0
                    } else {
                        lhs.rem_euclid(rhs)
                    };
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_pow(&mut self) -> Result<f64, String> {
        let lhs = self.parse_unary()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.advance();
            let rhs = self.parse_pow()?;
            Ok(lhs.powf(rhs))
        } else {
            Ok(lhs)
        }
    }

    fn parse_unary(&mut self) -> Result<f64, String> {
        self.depth += 1;
        if self.depth > MAX_EXPR_DEPTH {
            return Err("expression nesting too deep".to_string());
        }
        let val = match self.peek() {
            Some(Token::Plus) => {
                self.advance();
                self.parse_unary()
            }
            Some(Token::Minus) => {
                self.advance();
                Ok(-self.parse_unary()?)
            }
            Some(Token::Bang) => {
                self.advance();
                let v = self.parse_unary()?;
                Ok(if v.abs() <= 1e-12 { 1.0 } else { 0.0 })
            }
            _ => self.parse_primary(),
        };
        self.depth -= 1;
        val
    }

    fn parse_primary(&mut self) -> Result<f64, String> {
        let tok = self
            .advance()
            .cloned()
            .ok_or_else(|| "unexpected end of expression".to_string())?;
        match tok {
            Token::Num(v) => Ok(v),
            Token::LParen => {
                let v = self.parse_ternary()?;
                if !matches!(self.advance(), Some(Token::RParen)) {
                    return Err("missing closing ')'".to_string());
                }
                Ok(v)
            }
            Token::Ident(name) => {
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.advance();
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        loop {
                            args.push(self.parse_ternary()?);
                            if matches!(self.peek(), Some(Token::Comma)) {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    if !matches!(self.advance(), Some(Token::RParen)) {
                        return Err("missing ')' after function arguments".to_string());
                    }
                    call_builtin(&name, &args, self.ctx)
                } else {
                    self.ctx
                        .get_var(&name)
                        .ok_or_else(|| format!("unknown variable '{name}'"))
                }
            }
            _ => Err("unexpected token in expression".to_string()),
        }
    }
}

fn call_builtin(name: &str, args: &[f64], ctx: &ExprContext) -> Result<f64, String> {
    let arg = |i: usize| args.get(i).copied().unwrap_or(0.0);
    let val = match name {
        "sin" => arg(0).sin(),
        "cos" => arg(0).cos(),
        "tan" => arg(0).tan(),
        "abs" => arg(0).abs(),
        "sqrt" => arg(0).max(0.0).sqrt(),
        "floor" => arg(0).floor(),
        "ceil" => arg(0).ceil(),
        "round" => arg(0).round(),
        "exp" => arg(0).clamp(-40.0, 40.0).exp(),
        "ln" => arg(0).max(1e-12).ln(),
        "pow" => arg(0).powf(arg(1)),
        "min" => arg(0).min(arg(1)),
        "max" => arg(0).max(arg(1)),
        "mod" => {
            let b = arg(1);
            if b.abs() <= 1e-12 {
                0.0
            } else {
                arg(0).rem_euclid(b)
            }
        }
        "clamp" => {
            let lo = arg(1).min(arg(2));
            let hi = arg(1).max(arg(2));
            arg(0).clamp(lo, hi)
        }
        "lerp" => {
            let a = arg(0);
            let b = arg(1);
            a + (b - a) * arg(2)
        }
        "smoothstep" => {
            let e0 = arg(0);
            let e1 = arg(1);
            let x = arg(2);
            let denom = e1 - e0;
            if denom.abs() <= 1e-12 {
                0.0
            } else {
                let t = ((x - e0) / denom).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            }
        }
        "wiggle" => {
            let freq = arg(0).clamp(0.0, 100.0);
            let amp = arg(1);
            let t = ctx.time_sec * freq;
            let wave = (t * 2.0 * PI).sin() * 0.6
                + (t * 4.37 * PI + 1.3).sin() * 0.25
                + (t * 9.11 * PI + 2.7).sin() * 0.15;
            ctx.value + wave * amp
        }
        other => return Err(format!("unknown function '{other}'")),
    };
    Ok(val)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_arithmetic_functions_and_conditionals() {
        let ctx = ExprContext {
            time_sec: 0.5,
            fps: 30.0,
            duration_sec: 2.0,
            width: 1920.0,
            height: 1080.0,
            value: 10.0,
            vars: BTreeMap::new(),
        };
        assert!((eval_expression("2 + 3 * 4 ^ 2", &ctx).unwrap() - 50.0).abs() < 1e-9);
        assert!((eval_expression("lerp(0, 100, time)", &ctx).unwrap() - 50.0).abs() < 1e-9);
        assert_eq!(eval_expression("time > 0.25 ? 1 : 0", &ctx).unwrap(), 1.0);
        assert_eq!(eval_expression("10 / 0", &ctx).unwrap(), 0.0);
        let w = eval_expression("wiggle(2, 25)", &ctx).unwrap();
        assert!(w.is_finite() && (w - 10.0).abs() <= 25.1);
        assert!(eval_expression("unknown_fn(1)", &ctx).is_err());
    }
}
