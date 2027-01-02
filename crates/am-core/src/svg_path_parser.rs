//! Complete SVG path `d` attribute tokenizer & command parser (`M/L/H/V/C/S/Q/Z`).

use crate::path2d::{Point2, Rect2};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SvgPathCmd {
    MoveTo(Point2),
    LineTo(Point2),
    CubicTo { c1: Point2, c2: Point2, to: Point2 },
    QuadTo { c: Point2, to: Point2 },
    Close,
}

/// Parses an SVG `d` string into absolute [`SvgPathCmd`] operations.
pub fn parse_svg_path(d: &str) -> Vec<SvgPathCmd> {
    let tokens = tokenize_svg_d(d);
    let mut cmds = Vec::new();
    let mut i = 0usize;
    let mut cur = Point2::ZERO;
    let mut sub_start = Point2::ZERO;
    let mut last_ctrl: Option<Point2> = None;
    let mut active_cmd = 'M';

    while i < tokens.len() {
        if let Token::Cmd(ch) = tokens[i] {
            active_cmd = ch;
            i += 1;
            if matches!(active_cmd, 'Z' | 'z') {
                cmds.push(SvgPathCmd::Close);
                cur = sub_start;
                last_ctrl = None;
                continue;
            }
        }
        let rel = active_cmd.is_ascii_lowercase();
        let next_num = |idx: &mut usize| -> Option<f32> {
            match tokens.get(*idx) {
                Some(Token::Num(v)) => {
                    *idx += 1;
                    Some(*v)
                }
                _ => None,
            }
        };
        let to_abs = |dx: f32, dy: f32, base: Point2| -> Point2 {
            if rel {
                Point2::new(base.x + dx, base.y + dy)
            } else {
                Point2::new(dx, dy)
            }
        };

        match active_cmd {
            'M' | 'm' => {
                let (Some(x), Some(y)) = (next_num(&mut i), next_num(&mut i)) else {
                    break;
                };
                let p = to_abs(x, y, cur);
                cmds.push(SvgPathCmd::MoveTo(p));
                cur = p;
                sub_start = p;
                last_ctrl = None;
                active_cmd = if rel { 'l' } else { 'L' };
            }
            'L' | 'l' => {
                let (Some(x), Some(y)) = (next_num(&mut i), next_num(&mut i)) else {
                    break;
                };
                let p = to_abs(x, y, cur);
                cmds.push(SvgPathCmd::LineTo(p));
                cur = p;
                last_ctrl = None;
            }
            'H' | 'h' => {
                let Some(x) = next_num(&mut i) else { break };
                let p = Point2::new(if rel { cur.x + x } else { x }, cur.y);
                cmds.push(SvgPathCmd::LineTo(p));
                cur = p;
                last_ctrl = None;
            }
            'V' | 'v' => {
                let Some(y) = next_num(&mut i) else { break };
                let p = Point2::new(cur.x, if rel { cur.y + y } else { y });
                cmds.push(SvgPathCmd::LineTo(p));
                cur = p;
                last_ctrl = None;
            }
            'C' | 'c' => {
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) = (
                    next_num(&mut i),
                    next_num(&mut i),
                    next_num(&mut i),
                    next_num(&mut i),
                    next_num(&mut i),
                    next_num(&mut i),
                ) else {
                    break;
                };
                let c1 = to_abs(x1, y1, cur);
                let c2 = to_abs(x2, y2, cur);
                let to = to_abs(x, y, cur);
                cmds.push(SvgPathCmd::CubicTo { c1, c2, to });
                cur = to;
                last_ctrl = Some(c2);
            }
            'S' | 's' => {
                let (Some(x2), Some(y2), Some(x), Some(y)) = (
                    next_num(&mut i),
                    next_num(&mut i),
                    next_num(&mut i),
                    next_num(&mut i),
                ) else {
                    break;
                };
                let c1 = match last_ctrl {
                    Some(prev) => Point2::new(2.0 * cur.x - prev.x, 2.0 * cur.y - prev.y),
                    None => cur,
                };
                let c2 = to_abs(x2, y2, cur);
                let to = to_abs(x, y, cur);
                cmds.push(SvgPathCmd::CubicTo { c1, c2, to });
                cur = to;
                last_ctrl = Some(c2);
            }
            'Q' | 'q' => {
                let (Some(cx), Some(cy), Some(x), Some(y)) = (
                    next_num(&mut i),
                    next_num(&mut i),
                    next_num(&mut i),
                    next_num(&mut i),
                ) else {
                    break;
                };
                let c = to_abs(cx, cy, cur);
                let to = to_abs(x, y, cur);
                cmds.push(SvgPathCmd::QuadTo { c, to });
                cur = to;
                last_ctrl = Some(c);
            }
            _ => {
                i += 1;
            }
        }
    }
    cmds
}

/// Computes control-point bounding box for a parsed SVG command list.
pub fn svg_cmds_bounds(cmds: &[SvgPathCmd]) -> Option<Rect2> {
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let mut touch = |p: Point2| {
        if p.is_finite() {
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
        }
    };
    for c in cmds {
        match *c {
            SvgPathCmd::MoveTo(p) | SvgPathCmd::LineTo(p) => touch(p),
            SvgPathCmd::QuadTo { c, to } => {
                touch(c);
                touch(to);
            }
            SvgPathCmd::CubicTo { c1, c2, to } => {
                touch(c1);
                touch(c2);
                touch(to);
            }
            SvgPathCmd::Close => {}
        }
    }
    if min_x.is_finite() && max_x.is_finite() {
        Some(Rect2 {
            min_x,
            min_y,
            max_x,
            max_y,
        })
    } else {
        None
    }
}

enum Token {
    Cmd(char),
    Num(f32),
}

fn tokenize_svg_d(input: &str) -> Vec<Token> {
    let bytes = input.as_bytes();
    let mut i = 0usize;
    let mut out = Vec::new();
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() || b == b',' {
            i += 1;
            continue;
        }
        if b.is_ascii_alphabetic() {
            out.push(Token::Cmd(b as char));
            i += 1;
            continue;
        }
        let start = i;
        if b == b'-' || b == b'+' {
            i += 1;
        }
        let mut seen_dot = false;
        while i < bytes.len() {
            let ch = bytes[i];
            if ch.is_ascii_digit() {
                i += 1;
            } else if ch == b'.' && !seen_dot {
                seen_dot = true;
                i += 1;
            } else if (ch == b'e' || ch == b'E') && i > start {
                i += 1;
                if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
                    i += 1;
                }
            } else {
                break;
            }
        }
        if i > start {
            if let Ok(s) = std::str::from_utf8(&bytes[start..i]) {
                if let Ok(n) = s.parse::<f32>() {
                    if n.is_finite() {
                        out.push(Token::Num(n));
                    }
                }
            }
        } else {
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_relative_and_cubic_commands() {
        let cmds = parse_svg_path("M 0 0 h 10 v 20 l -10 0 C 0 15 0 5 0 0 Z");
        assert!(cmds.len() >= 6);
        let b = svg_cmds_bounds(&cmds).unwrap();
        assert!((b.max_x - 10.0).abs() < 1e-3);
        assert!((b.max_y - 20.0).abs() < 1e-3);
    }
}
