//! 2D vector path representation, SVG `d` parser, flattening, arc-length sampling,
//! bounding boxes, hit-testing, and transforms.

use std::f32::consts::{PI, TAU};

/// A single 2D point in path space.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point2 {
    pub x: f32,
    pub y: f32,
}

impl Point2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    #[inline]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    #[inline]
    pub fn distance(self, other: Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    #[inline]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            x: self.x + (other.x - self.x) * t,
            y: self.y + (other.y - self.y) * t,
        }
    }

    #[inline]
    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y
    }

    #[inline]
    pub fn cross(self, other: Self) -> f32 {
        self.x * other.y - self.y * other.x
    }

    #[inline]
    pub fn normalized(self) -> Self {
        let len = (self.x * self.x + self.y * self.y).sqrt();
        if len <= 1e-6 || !len.is_finite() {
            Self::ZERO
        } else {
            Self {
                x: self.x / len,
                y: self.y / len,
            }
        }
    }

    #[inline]
    pub fn perp(self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }
}

/// Axis-aligned 2D bounding box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect2 {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
}

impl Rect2 {
    pub fn from_points(points: &[Point2]) -> Option<Self> {
        let first = points.iter().copied().find(|p| p.is_finite())?;
        let mut r = Self {
            min_x: first.x,
            min_y: first.y,
            max_x: first.x,
            max_y: first.y,
        };
        for &p in points {
            r.include(p);
        }
        Some(r)
    }

    pub fn include(&mut self, p: Point2) {
        if !p.is_finite() {
            return;
        }
        self.min_x = self.min_x.min(p.x);
        self.min_y = self.min_y.min(p.y);
        self.max_x = self.max_x.max(p.x);
        self.max_y = self.max_y.max(p.y);
    }

    pub fn union(self, other: Self) -> Self {
        Self {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }

    pub fn width(self) -> f32 {
        (self.max_x - self.min_x).max(0.0)
    }

    pub fn height(self) -> f32 {
        (self.max_y - self.min_y).max(0.0)
    }

    pub fn center(self) -> Point2 {
        Point2::new(
            (self.min_x + self.max_x) * 0.5,
            (self.min_y + self.max_y) * 0.5,
        )
    }

    pub fn contains(self, p: Point2) -> bool {
        p.x >= self.min_x && p.x <= self.max_x && p.y >= self.min_y && p.y <= self.max_y
    }

    pub fn expand(self, margin: f32) -> Self {
        let m = if margin.is_finite() { margin } else { 0.0 };
        Self {
            min_x: self.min_x - m,
            min_y: self.min_y - m,
            max_x: self.max_x + m,
            max_y: self.max_y + m,
        }
    }

    pub fn intersects(self, other: Self) -> bool {
        self.min_x <= other.max_x
            && self.max_x >= other.min_x
            && self.min_y <= other.max_y
            && self.max_y >= other.min_y
    }
}

/// Fill rule used during point-in-path hit testing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FillRule {
    #[default]
    NonZero,
    EvenOdd,
}

/// Individual vector path command.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathCmd {
    MoveTo(Point2),
    LineTo(Point2),
    QuadTo(Point2, Point2),
    CubicTo(Point2, Point2, Point2),
    Close,
}

/// Owned 2D vector path composed of [`PathCmd`] segments.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Path2D {
    cmds: Vec<PathCmd>,
}

impl Path2D {
    pub const MAX_COMMANDS: usize = 100_000;

    pub fn new() -> Self {
        Self::default()
    }

    pub fn commands(&self) -> &[PathCmd] {
        &self.cmds
    }

    pub fn is_empty(&self) -> bool {
        self.cmds.is_empty()
    }

    pub fn clear(&mut self) {
        self.cmds.clear();
    }

    pub fn move_to(&mut self, x: f32, y: f32) {
        if self.cmds.len() < Self::MAX_COMMANDS && x.is_finite() && y.is_finite() {
            self.cmds.push(PathCmd::MoveTo(Point2::new(x, y)));
        }
    }

    pub fn line_to(&mut self, x: f32, y: f32) {
        if self.cmds.len() < Self::MAX_COMMANDS && x.is_finite() && y.is_finite() {
            self.cmds.push(PathCmd::LineTo(Point2::new(x, y)));
        }
    }

    pub fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        if self.cmds.len() < Self::MAX_COMMANDS
            && cx.is_finite()
            && cy.is_finite()
            && x.is_finite()
            && y.is_finite()
        {
            self.cmds
                .push(PathCmd::QuadTo(Point2::new(cx, cy), Point2::new(x, y)));
        }
    }

    pub fn cubic_to(&mut self, c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32) {
        if self.cmds.len() < Self::MAX_COMMANDS
            && c1x.is_finite()
            && c1y.is_finite()
            && c2x.is_finite()
            && c2y.is_finite()
            && x.is_finite()
            && y.is_finite()
        {
            self.cmds.push(PathCmd::CubicTo(
                Point2::new(c1x, c1y),
                Point2::new(c2x, c2y),
                Point2::new(x, y),
            ));
        }
    }

    pub fn close(&mut self) {
        if self.cmds.len() < Self::MAX_COMMANDS {
            self.cmds.push(PathCmd::Close);
        }
    }

    /// Build a rectangle path.
    pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Self {
        let mut p = Self::new();
        p.move_to(x, y);
        p.line_to(x + w, y);
        p.line_to(x + w, y + h);
        p.line_to(x, y + h);
        p.close();
        p
    }

    /// Build a rounded rectangle using cubic Bezier quarter-circle approximations.
    pub fn rounded_rect(x: f32, y: f32, w: f32, h: f32, radius: f32) -> Self {
        let r = radius.clamp(0.0, w.abs().min(h.abs()) * 0.5);
        if r <= 1e-4 {
            return Self::rect(x, y, w, h);
        }
        let k = r * 0.552_284_8;
        let mut p = Self::new();
        p.move_to(x + r, y);
        p.line_to(x + w - r, y);
        p.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
        p.line_to(x + w, y + h - r);
        p.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
        p.line_to(x + r, y + h);
        p.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
        p.line_to(x, y + r);
        p.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
        p.close();
        p
    }

    /// Build an ellipse path using 4 cubic Bezier segments.
    pub fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32) -> Self {
        let rx = rx.abs();
        let ry = ry.abs();
        let kx = rx * 0.552_284_8;
        let ky = ry * 0.552_284_8;
        let mut p = Self::new();
        p.move_to(cx + rx, cy);
        p.cubic_to(cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry);
        p.cubic_to(cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy);
        p.cubic_to(cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry);
        p.cubic_to(cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy);
        p.close();
        p
    }

    /// Build a regular polygon or star path.
    pub fn star(cx: f32, cy: f32, outer_r: f32, inner_r: f32, points: usize) -> Self {
        let n = points.clamp(3, 64);
        let mut p = Self::new();
        let total = n * 2;
        for i in 0..total {
            let angle = (i as f32 / total as f32) * TAU - PI * 0.5;
            let r = if i % 2 == 0 { outer_r } else { inner_r };
            let x = cx + angle.cos() * r;
            let y = cy + angle.sin() * r;
            if i == 0 {
                p.move_to(x, y);
            } else {
                p.line_to(x, y);
            }
        }
        p.close();
        p
    }

    /// Build a regular polygon with `sides` vertices.
    pub fn regular_polygon(cx: f32, cy: f32, radius: f32, sides: usize) -> Self {
        let n = sides.clamp(3, 128);
        let mut p = Self::new();
        for i in 0..n {
            let angle = (i as f32 / n as f32) * TAU - PI * 0.5;
            let x = cx + angle.cos() * radius;
            let y = cy + angle.sin() * radius;
            if i == 0 {
                p.move_to(x, y);
            } else {
                p.line_to(x, y);
            }
        }
        p.close();
        p
    }

    /// Apply a 2D affine transform `[a, b, c, d, tx, ty]` in place.
    pub fn transform(&mut self, m: [f32; 6]) {
        let map = |pt: Point2| {
            Point2::new(
                m[0] * pt.x + m[2] * pt.y + m[4],
                m[1] * pt.x + m[3] * pt.y + m[5],
            )
        };
        for cmd in &mut self.cmds {
            match cmd {
                PathCmd::MoveTo(p) => *p = map(*p),
                PathCmd::LineTo(p) => *p = map(*p),
                PathCmd::QuadTo(c, p) => {
                    *c = map(*c);
                    *p = map(*p);
                }
                PathCmd::CubicTo(c1, c2, p) => {
                    *c1 = map(*c1);
                    *c2 = map(*c2);
                    *p = map(*p);
                }
                PathCmd::Close => {}
            }
        }
    }

    /// Return a translated copy of this path.
    pub fn translated(&self, dx: f32, dy: f32) -> Self {
        let mut copy = self.clone();
        copy.transform([1.0, 0.0, 0.0, 1.0, dx, dy]);
        copy
    }

    /// Flatten all curves into subpaths of straight line segments.
    pub fn flatten(&self, tolerance: f32) -> Vec<(Vec<Point2>, bool)> {
        let tol = if tolerance.is_finite() {
            tolerance.clamp(0.05, 100.0)
        } else {
            0.5
        };
        let mut subpaths: Vec<(Vec<Point2>, bool)> = Vec::new();
        let mut current: Vec<Point2> = Vec::new();
        let mut cursor = Point2::ZERO;
        let mut start = Point2::ZERO;

        for &cmd in &self.cmds {
            match cmd {
                PathCmd::MoveTo(p) => {
                    if !current.is_empty() {
                        subpaths.push((std::mem::take(&mut current), false));
                    }
                    cursor = p;
                    start = p;
                    current.push(p);
                }
                PathCmd::LineTo(p) => {
                    if current.is_empty() {
                        current.push(cursor);
                    }
                    current.push(p);
                    cursor = p;
                }
                PathCmd::QuadTo(c, p) => {
                    if current.is_empty() {
                        current.push(cursor);
                    }
                    let steps = estimate_quad_steps(cursor, c, p, tol);
                    for i in 1..=steps {
                        let t = i as f32 / steps as f32;
                        current.push(eval_quad(cursor, c, p, t));
                    }
                    cursor = p;
                }
                PathCmd::CubicTo(c1, c2, p) => {
                    if current.is_empty() {
                        current.push(cursor);
                    }
                    let steps = estimate_cubic_steps(cursor, c1, c2, p, tol);
                    for i in 1..=steps {
                        let t = i as f32 / steps as f32;
                        current.push(eval_cubic(cursor, c1, c2, p, t));
                    }
                    cursor = p;
                }
                PathCmd::Close => {
                    if !current.is_empty() {
                        subpaths.push((std::mem::take(&mut current), true));
                    }
                    cursor = start;
                }
            }
        }
        if !current.is_empty() {
            subpaths.push((current, false));
        }
        subpaths
    }

    /// Compute the flattened bounding box.
    pub fn bounds(&self, tolerance: f32) -> Option<Rect2> {
        let subpaths = self.flatten(tolerance);
        let mut result: Option<Rect2> = None;
        for (pts, _) in &subpaths {
            if let Some(r) = Rect2::from_points(pts) {
                result = Some(match result {
                    Some(prev) => prev.union(r),
                    None => r,
                });
            }
        }
        result
    }

    /// Compute total arc length across all subpaths.
    pub fn length(&self, tolerance: f32) -> f32 {
        let mut total = 0.0f32;
        for (pts, closed) in self.flatten(tolerance) {
            for w in pts.windows(2) {
                total += w[0].distance(w[1]);
            }
            if closed && pts.len() > 2 {
                total += pts[pts.len() - 1].distance(pts[0]);
            }
        }
        total
    }

    /// Sample a point and unit tangent along the flattened path at normalized fraction `t` in `[0, 1]`.
    pub fn sample_at(&self, t: f32, tolerance: f32) -> Option<(Point2, Point2)> {
        let total = self.length(tolerance);
        if total <= 1e-6 {
            return None;
        }
        let target = t.clamp(0.0, 1.0) * total;
        let mut accum = 0.0f32;
        for (pts, closed) in self.flatten(tolerance) {
            let count = if closed && pts.len() > 2 {
                pts.len()
            } else {
                pts.len().saturating_sub(1)
            };
            for i in 0..count {
                let a = pts[i];
                let b = pts[(i + 1) % pts.len()];
                let seg = a.distance(b);
                if accum + seg >= target && seg > 1e-6 {
                    let local = (target - accum) / seg;
                    let dir = Point2::new(b.x - a.x, b.y - a.y).normalized();
                    return Some((a.lerp(b, local), dir));
                }
                accum += seg;
            }
        }
        None
    }

    /// Test whether `point` lies inside this path under `rule`.
    pub fn contains(&self, point: Point2, rule: FillRule, tolerance: f32) -> bool {
        if !point.is_finite() {
            return false;
        }
        let subpaths = self.flatten(tolerance);
        let mut winding = 0i32;
        let mut crossings = 0u32;

        for (pts, _) in &subpaths {
            if pts.len() < 3 {
                continue;
            }
            for i in 0..pts.len() {
                let a = pts[i];
                let b = pts[(i + 1) % pts.len()];
                match rule {
                    FillRule::EvenOdd => {
                        let above_a = a.y > point.y;
                        let above_b = b.y > point.y;
                        if above_a != above_b {
                            let denom = b.y - a.y;
                            if denom.abs() > 1e-6 {
                                let x_cross = a.x + (point.y - a.y) * (b.x - a.x) / denom;
                                if point.x < x_cross {
                                    crossings = crossings.wrapping_add(1);
                                }
                            }
                        }
                    }
                    FillRule::NonZero => {
                        if a.y <= point.y {
                            if b.y > point.y && is_left(a, b, point) > 0.0 {
                                winding += 1;
                            }
                        } else if b.y <= point.y && is_left(a, b, point) < 0.0 {
                            winding -= 1;
                        }
                    }
                }
            }
        }

        match rule {
            FillRule::EvenOdd => crossings % 2 == 1,
            FillRule::NonZero => winding != 0,
        }
    }

    /// Serialize this path as an SVG `d` attribute string.
    pub fn to_svg_d(&self) -> String {
        let mut out = String::new();
        for cmd in &self.cmds {
            if !out.is_empty() {
                out.push(' ');
            }
            match cmd {
                PathCmd::MoveTo(p) => out.push_str(&format!("M{:.3},{:.3}", p.x, p.y)),
                PathCmd::LineTo(p) => out.push_str(&format!("L{:.3},{:.3}", p.x, p.y)),
                PathCmd::QuadTo(c, p) => {
                    out.push_str(&format!("Q{:.3},{:.3} {:.3},{:.3}", c.x, c.y, p.x, p.y))
                }
                PathCmd::CubicTo(c1, c2, p) => out.push_str(&format!(
                    "C{:.3},{:.3} {:.3},{:.3} {:.3},{:.3}",
                    c1.x, c1.y, c2.x, c2.y, p.x, p.y
                )),
                PathCmd::Close => out.push('Z'),
            }
        }
        out
    }

    /// Parse a subset of SVG path `d` commands (`M/m/L/l/H/h/V/v/Q/q/C/c/Z/z`).
    pub fn parse_svg_d(input: &str) -> Result<Self, String> {
        let tokens = tokenize_svg_path(input);
        let mut path = Self::new();
        let mut idx = 0usize;
        let mut cmd = None;
        let mut cur = Point2::ZERO;
        let mut start = Point2::ZERO;

        while idx < tokens.len() {
            if let SvgToken::Cmd(ch) = tokens[idx] {
                cmd = Some(ch);
                idx += 1;
            }
            let Some(active) = cmd else {
                return Err("expected SVG path command".to_string());
            };
            match active {
                'M' | 'm' => {
                    let (x, y) = next_pair(&tokens, &mut idx)?;
                    let p = if active == 'm' {
                        Point2::new(cur.x + x, cur.y + y)
                    } else {
                        Point2::new(x, y)
                    };
                    path.move_to(p.x, p.y);
                    cur = p;
                    start = p;
                    // Subsequent implicit pairs behave as LineTo.
                    cmd = Some(if active == 'm' { 'l' } else { 'L' });
                }
                'L' | 'l' => {
                    let (x, y) = next_pair(&tokens, &mut idx)?;
                    let p = if active == 'l' {
                        Point2::new(cur.x + x, cur.y + y)
                    } else {
                        Point2::new(x, y)
                    };
                    path.line_to(p.x, p.y);
                    cur = p;
                }
                'H' | 'h' => {
                    let x = next_num(&tokens, &mut idx)?;
                    let nx = if active == 'h' { cur.x + x } else { x };
                    path.line_to(nx, cur.y);
                    cur.x = nx;
                }
                'V' | 'v' => {
                    let y = next_num(&tokens, &mut idx)?;
                    let ny = if active == 'v' { cur.y + y } else { y };
                    path.line_to(cur.x, ny);
                    cur.y = ny;
                }
                'Q' | 'q' => {
                    let (cx, cy) = next_pair(&tokens, &mut idx)?;
                    let (x, y) = next_pair(&tokens, &mut idx)?;
                    let (c, p) = if active == 'q' {
                        (
                            Point2::new(cur.x + cx, cur.y + cy),
                            Point2::new(cur.x + x, cur.y + y),
                        )
                    } else {
                        (Point2::new(cx, cy), Point2::new(x, y))
                    };
                    path.quad_to(c.x, c.y, p.x, p.y);
                    cur = p;
                }
                'C' | 'c' => {
                    let (c1x, c1y) = next_pair(&tokens, &mut idx)?;
                    let (c2x, c2y) = next_pair(&tokens, &mut idx)?;
                    let (x, y) = next_pair(&tokens, &mut idx)?;
                    let (c1, c2, p) = if active == 'c' {
                        (
                            Point2::new(cur.x + c1x, cur.y + c1y),
                            Point2::new(cur.x + c2x, cur.y + c2y),
                            Point2::new(cur.x + x, cur.y + y),
                        )
                    } else {
                        (
                            Point2::new(c1x, c1y),
                            Point2::new(c2x, c2y),
                            Point2::new(x, y),
                        )
                    };
                    path.cubic_to(c1.x, c1.y, c2.x, c2.y, p.x, p.y);
                    cur = p;
                }
                'Z' | 'z' => {
                    path.close();
                    cur = start;
                    cmd = None;
                }
                other => return Err(format!("unsupported SVG path command '{other}'")),
            }
        }
        Ok(path)
    }
}

#[derive(Debug, Clone, Copy)]
enum SvgToken {
    Cmd(char),
    Num(f32),
}

fn tokenize_svg_path(input: &str) -> Vec<SvgToken> {
    let mut tokens = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch.is_ascii_whitespace() || ch == ',' {
            i += 1;
            continue;
        }
        if ch.is_ascii_alphabetic() {
            tokens.push(SvgToken::Cmd(ch));
            i += 1;
            continue;
        }
        let start = i;
        if ch == '-' || ch == '+' {
            i += 1;
        }
        let mut seen_dot = false;
        while i < bytes.len() {
            let c = bytes[i] as char;
            if c.is_ascii_digit() {
                i += 1;
            } else if c == '.' && !seen_dot {
                seen_dot = true;
                i += 1;
            } else if (c == 'e' || c == 'E') && i > start {
                i += 1;
                if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
                    i += 1;
                }
            } else {
                break;
            }
        }
        if i > start {
            if let Ok(val) = input[start..i].parse::<f32>() {
                if val.is_finite() {
                    tokens.push(SvgToken::Num(val));
                }
            }
        } else {
            i += 1;
        }
    }
    tokens
}

fn next_num(tokens: &[SvgToken], idx: &mut usize) -> Result<f32, String> {
    match tokens.get(*idx) {
        Some(SvgToken::Num(v)) => {
            *idx += 1;
            Ok(*v)
        }
        _ => Err("expected numeric coordinate in SVG path".to_string()),
    }
}

fn next_pair(tokens: &[SvgToken], idx: &mut usize) -> Result<(f32, f32), String> {
    let x = next_num(tokens, idx)?;
    let y = next_num(tokens, idx)?;
    Ok((x, y))
}

#[inline]
fn is_left(a: Point2, b: Point2, p: Point2) -> f32 {
    (b.x - a.x) * (p.y - a.y) - (p.x - a.x) * (b.y - a.y)
}

#[inline]
fn eval_quad(p0: Point2, p1: Point2, p2: Point2, t: f32) -> Point2 {
    let inv = 1.0 - t;
    Point2::new(
        inv * inv * p0.x + 2.0 * inv * t * p1.x + t * t * p2.x,
        inv * inv * p0.y + 2.0 * inv * t * p1.y + t * t * p2.y,
    )
}

#[inline]
fn eval_cubic(p0: Point2, p1: Point2, p2: Point2, p3: Point2, t: f32) -> Point2 {
    let inv = 1.0 - t;
    let inv2 = inv * inv;
    let t2 = t * t;
    Point2::new(
        inv2 * inv * p0.x + 3.0 * inv2 * t * p1.x + 3.0 * inv * t2 * p2.x + t2 * t * p3.x,
        inv2 * inv * p0.y + 3.0 * inv2 * t * p1.y + 3.0 * inv * t2 * p2.y + t2 * t * p3.y,
    )
}

fn estimate_quad_steps(p0: Point2, p1: Point2, p2: Point2, tol: f32) -> usize {
    let err = (p0.x - 2.0 * p1.x + p2.x)
        .hypot(p0.y - 2.0 * p1.y + p2.y)
        .max(0.0);
    ((err / tol).sqrt().ceil() as usize).clamp(4, 128)
}

fn estimate_cubic_steps(p0: Point2, p1: Point2, p2: Point2, p3: Point2, tol: f32) -> usize {
    let d1 = (p0.x - 2.0 * p1.x + p2.x).hypot(p0.y - 2.0 * p1.y + p2.y);
    let d2 = (p1.x - 2.0 * p2.x + p3.x).hypot(p1.y - 2.0 * p2.y + p3.y);
    let err = d1.max(d2).max(0.0);
    ((err / tol).sqrt().ceil() as usize).clamp(4, 192)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_bounds_hit_test_and_arc_length() {
        let r = Path2D::rect(10.0, 20.0, 100.0, 50.0);
        let b = r.bounds(0.5).unwrap();
        assert_eq!(
            (b.min_x, b.min_y, b.width(), b.height()),
            (10.0, 20.0, 100.0, 50.0)
        );
        assert!((r.length(0.5) - 300.0).abs() < 0.1);
        assert!(r.contains(Point2::new(50.0, 40.0), FillRule::NonZero, 0.5));
        assert!(!r.contains(Point2::new(0.0, 0.0), FillRule::EvenOdd, 0.5));
    }

    #[test]
    fn parse_svg_d_roundtrip() {
        let path = Path2D::parse_svg_d("M0,0 L100,0 v50 h-100 Z").unwrap();
        assert!((path.length(0.5) - 300.0).abs() < 0.1);
        assert!(path.to_svg_d().starts_with("M0.000,0.000"));
        assert!(Path2D::parse_svg_d("10 20").is_err());
    }

    #[test]
    fn star_and_sample_tangent() {
        let star = Path2D::star(50.0, 50.0, 40.0, 18.0, 5);
        assert!(star.contains(Point2::new(50.0, 50.0), FillRule::NonZero, 0.5));
        let (pt, dir) = star.sample_at(0.25, 0.5).unwrap();
        assert!(pt.is_finite());
        assert!((dir.x.hypot(dir.y) - 1.0).abs() < 1e-3);
    }
}
