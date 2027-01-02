//! Polyline geometry utilities: arc length, trim paths, dash slicing, stroke offset,
//! miter/bevel/round joins, cap geometry, bounding boxes, and hit-testing.

use crate::path2d::{Point2, Rect2};

pub const MAX_DASH_SEGMENTS: usize = 16_384;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineCap {
    #[default]
    Butt,
    Round,
    Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineJoin {
    #[default]
    Miter,
    Round,
    Bevel,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StrokeStyle {
    pub width: f32,
    pub cap: LineCap,
    pub join: LineJoin,
    pub miter_limit: f32,
    pub dash_pattern: Vec<f32>,
    pub dash_offset: f32,
}

impl Default for StrokeStyle {
    fn default() -> Self {
        Self {
            width: 2.0,
            cap: LineCap::Butt,
            join: LineJoin::Miter,
            miter_limit: 4.0,
            dash_pattern: Vec::new(),
            dash_offset: 0.0,
        }
    }
}

/// Computes cumulative arc lengths for a polyline. Always returns `points.len()` items
/// when non-empty.
pub fn cumulative_lengths(points: &[Point2]) -> Vec<f32> {
    if points.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(points.len());
    let mut acc = 0.0f32;
    out.push(0.0);
    for pair in points.windows(2) {
        let d = dist(pair[0], pair[1]);
        if d.is_finite() {
            acc += d;
        }
        out.push(acc);
    }
    out
}

pub fn polyline_length(points: &[Point2]) -> f32 {
    cumulative_lengths(points).last().copied().unwrap_or(0.0)
}

pub fn polyline_bounds(points: &[Point2]) -> Option<Rect2> {
    let first = points.first()?;
    let mut min_x = first.x;
    let mut max_x = first.x;
    let mut min_y = first.y;
    let mut max_y = first.y;
    for p in points.iter().skip(1) {
        if !p.x.is_finite() || !p.y.is_finite() {
            continue;
        }
        min_x = min_x.min(p.x);
        max_x = max_x.max(p.x);
        min_y = min_y.min(p.y);
        max_y = max_y.max(p.y);
    }
    Some(Rect2 {
        min_x,
        min_y,
        max_x,
        max_y,
    })
}

/// Samples a point and unit tangent along the polyline at arc-length distance `s`.
pub fn sample_at_length(points: &[Point2], s: f32) -> Option<(Point2, Point2)> {
    if points.is_empty() || !s.is_finite() {
        return None;
    }
    if points.len() == 1 {
        return Some((points[0], Point2 { x: 1.0, y: 0.0 }));
    }
    let cum = cumulative_lengths(points);
    let total = *cum.last()?;
    if total <= 1e-6 {
        return Some((points[0], Point2 { x: 1.0, y: 0.0 }));
    }
    let target = s.clamp(0.0, total);
    for i in 0..points.len() - 1 {
        let l0 = cum[i];
        let l1 = cum[i + 1];
        if target <= l1 || i + 2 == points.len() {
            let seg = (l1 - l0).max(1e-6);
            let t = ((target - l0) / seg).clamp(0.0, 1.0);
            let a = points[i];
            let b = points[i + 1];
            let p = Point2 {
                x: a.x + (b.x - a.x) * t,
                y: a.y + (b.y - a.y) * t,
            };
            let dx = b.x - a.x;
            let dy = b.y - a.y;
            let d = (dx * dx + dy * dy).sqrt().max(1e-6);
            return Some((
                p,
                Point2 {
                    x: dx / d,
                    y: dy / d,
                },
            ));
        }
    }
    None
}

/// Extracts a contiguous sub-polyline between arc-length distances `[start_s, end_s]`.
pub fn slice_polyline(points: &[Point2], start_s: f32, end_s: f32) -> Vec<Point2> {
    if points.len() < 2 || !start_s.is_finite() || !end_s.is_finite() {
        return Vec::new();
    }
    let cum = cumulative_lengths(points);
    let total = match cum.last() {
        Some(&t) if t > 1e-6 => t,
        _ => return Vec::new(),
    };
    let s0 = start_s.clamp(0.0, total);
    let s1 = end_s.clamp(0.0, total);
    if s1 <= s0 + 1e-5 {
        return Vec::new();
    }
    let mut out = Vec::new();
    if let Some((p0, _)) = sample_at_length(points, s0) {
        out.push(p0);
    }
    for (i, &d) in cum.iter().enumerate() {
        if d > s0 + 1e-5 && d < s1 - 1e-5 {
            out.push(points[i]);
        }
    }
    if let Some((p1, _)) = sample_at_length(points, s1) {
        out.push(p1);
    }
    out
}

/// After-Effects-style Trim Paths (`start`, `end`, `offset` in normalized `[0, 1]` fractions).
/// Wraps around seamlessly when `offset` pushes the range past `1.0`.
pub fn trim_paths(points: &[Point2], start: f32, end: f32, offset: f32) -> Vec<Vec<Point2>> {
    let total = polyline_length(points);
    if total <= 1e-6 {
        return Vec::new();
    }
    let a = start.clamp(0.0, 1.0);
    let b = end.clamp(0.0, 1.0);
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    if (hi - lo) <= 1e-5 {
        return Vec::new();
    }
    let off = offset.rem_euclid(1.0);
    let s0 = (lo + off).rem_euclid(1.0);
    let s1 = (hi + off).rem_euclid(1.0);
    if hi - lo >= 1.0 - 1e-5 {
        return vec![points.to_vec()];
    }
    if s0 < s1 {
        let seg = slice_polyline(points, s0 * total, s1 * total);
        if seg.len() >= 2 {
            vec![seg]
        } else {
            Vec::new()
        }
    } else {
        let mut res = Vec::new();
        let seg1 = slice_polyline(points, s0 * total, total);
        if seg1.len() >= 2 {
            res.push(seg1);
        }
        let seg2 = slice_polyline(points, 0.0, s1 * total);
        if seg2.len() >= 2 {
            res.push(seg2);
        }
        res
    }
}

/// Splits a polyline into dashed sub-polylines using `dash_pattern` (alternating dash/gap lengths).
pub fn dash_polyline(points: &[Point2], pattern: &[f32], offset: f32) -> Vec<Vec<Point2>> {
    if points.len() < 2 || pattern.is_empty() {
        return if points.len() >= 2 {
            vec![points.to_vec()]
        } else {
            Vec::new()
        };
    }
    let cleaned: Vec<f32> = pattern
        .iter()
        .copied()
        .filter(|v| v.is_finite() && *v > 0.0)
        .collect();
    if cleaned.is_empty() {
        return vec![points.to_vec()];
    }
    // Odd-length patterns duplicate themselves per SVG/Canvas convention.
    let pat: Vec<f32> = if cleaned.len() % 2 == 1 {
        cleaned.iter().chain(cleaned.iter()).copied().collect()
    } else {
        cleaned
    };
    let cycle: f32 = pat.iter().sum();
    if !cycle.is_finite() || cycle <= 1e-5 {
        return vec![points.to_vec()];
    }
    let total = polyline_length(points);
    if total <= 1e-6 {
        return Vec::new();
    }

    let mut phase = if offset.is_finite() {
        offset.rem_euclid(cycle)
    } else {
        0.0
    };
    let mut pat_idx = 0usize;
    while phase >= pat[pat_idx] {
        phase -= pat[pat_idx];
        pat_idx = (pat_idx + 1) % pat.len();
    }

    let mut cursor = 0.0f32;
    let mut out = Vec::new();
    while cursor < total && out.len() < MAX_DASH_SEGMENTS {
        let len = (pat[pat_idx] - phase).max(0.0);
        phase = 0.0;
        let next = (cursor + len).min(total);
        if pat_idx % 2 == 0 && next > cursor + 1e-5 {
            let seg = slice_polyline(points, cursor, next);
            if seg.len() >= 2 {
                out.push(seg);
            }
        }
        cursor = next;
        pat_idx = (pat_idx + 1) % pat.len();
        if len <= 1e-6 {
            break;
        }
    }
    out
}

/// Resamples a polyline to evenly spaced points of step `spacing` (bounded to `MAX_DASH_SEGMENTS`).
pub fn resample_polyline(points: &[Point2], spacing: f32) -> Vec<Point2> {
    if points.len() < 2 || !spacing.is_finite() || spacing <= 1e-4 {
        return points.to_vec();
    }
    let total = polyline_length(points);
    if total <= 1e-6 {
        return vec![points[0]];
    }
    let steps = ((total / spacing).ceil() as usize).clamp(1, MAX_DASH_SEGMENTS);
    let mut out = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let s = (total * i as f32) / steps as f32;
        if let Some((p, _)) = sample_at_length(points, s) {
            out.push(p);
        }
    }
    out
}

/// Minimum Euclidean distance from point `p` to a polyline.
pub fn distance_to_polyline(p: Point2, points: &[Point2]) -> f32 {
    if points.is_empty() {
        return f32::INFINITY;
    }
    if points.len() == 1 {
        return dist(p, points[0]);
    }
    let mut best = f32::INFINITY;
    for pair in points.windows(2) {
        let d = distance_to_segment(p, pair[0], pair[1]);
        if d < best {
            best = d;
        }
    }
    best
}

pub fn distance_to_segment(p: Point2, a: Point2, b: Point2) -> f32 {
    let abx = b.x - a.x;
    let aby = b.y - a.y;
    let len_sq = abx * abx + aby * aby;
    if len_sq <= 1e-9 {
        return dist(p, a);
    }
    let t = (((p.x - a.x) * abx + (p.y - a.y) * aby) / len_sq).clamp(0.0, 1.0);
    let proj = Point2 {
        x: a.x + abx * t,
        y: a.y + aby * t,
    };
    dist(p, proj)
}

/// Builds a closed outline polygon (left side forward, right side reversed) for a stroked polyline.
pub fn expand_stroke_outline(points: &[Point2], style: &StrokeStyle) -> Vec<Point2> {
    if points.len() < 2 || !style.width.is_finite() || style.width <= 0.0 {
        return Vec::new();
    }
    let half = style.width * 0.5;
    let miter_limit = if style.miter_limit.is_finite() && style.miter_limit >= 1.0 {
        style.miter_limit
    } else {
        4.0
    };
    let mut left = Vec::with_capacity(points.len() * 2);
    let mut right = Vec::with_capacity(points.len() * 2);

    // Start cap adjustment for square cap.
    let start_dir = unit_dir(points[0], points[1]);
    let start_pt = match style.cap {
        LineCap::Square => Point2 {
            x: points[0].x - start_dir.x * half,
            y: points[0].y - start_dir.y * half,
        },
        _ => points[0],
    };
    let n0 = left_normal(start_dir);
    left.push(offset_pt(start_pt, n0, half));
    right.push(offset_pt(start_pt, n0, -half));

    for i in 1..points.len() - 1 {
        let d1 = unit_dir(points[i - 1], points[i]);
        let d2 = unit_dir(points[i], points[i + 1]);
        let n1 = left_normal(d1);
        let n2 = left_normal(d2);
        let avg = Point2 {
            x: n1.x + n2.x,
            y: n1.y + n2.y,
        };
        let avg_len = (avg.x * avg.x + avg.y * avg.y).sqrt();
        if avg_len < 1e-4 {
            left.push(offset_pt(points[i], n1, half));
            right.push(offset_pt(points[i], n1, -half));
            continue;
        }
        let bisector = Point2 {
            x: avg.x / avg_len,
            y: avg.y / avg_len,
        };
        let cos_half = (bisector.x * n1.x + bisector.y * n1.y).abs().max(1e-4);
        let miter_len = (half / cos_half).min(half * miter_limit);

        match style.join {
            LineJoin::Miter if (1.0 / cos_half) <= miter_limit => {
                left.push(offset_pt(points[i], bisector, miter_len));
                right.push(offset_pt(points[i], bisector, -miter_len));
            }
            LineJoin::Round => {
                left.push(offset_pt(points[i], n1, half));
                left.push(offset_pt(points[i], bisector, half));
                left.push(offset_pt(points[i], n2, half));
                right.push(offset_pt(points[i], n1, -half));
                right.push(offset_pt(points[i], bisector, -half));
                right.push(offset_pt(points[i], n2, -half));
            }
            _ => {
                // Bevel fallback (also used when miter exceeds miter_limit).
                left.push(offset_pt(points[i], n1, half));
                left.push(offset_pt(points[i], n2, half));
                right.push(offset_pt(points[i], n1, -half));
                right.push(offset_pt(points[i], n2, -half));
            }
        }
    }

    let last = points.len() - 1;
    let end_dir = unit_dir(points[last - 1], points[last]);
    let end_pt = match style.cap {
        LineCap::Square => Point2 {
            x: points[last].x + end_dir.x * half,
            y: points[last].y + end_dir.y * half,
        },
        _ => points[last],
    };
    let n_end = left_normal(end_dir);
    left.push(offset_pt(end_pt, n_end, half));
    right.push(offset_pt(end_pt, n_end, -half));

    right.reverse();
    left.extend(right);
    left
}

fn dist(a: Point2, b: Point2) -> f32 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    (dx * dx + dy * dy).sqrt()
}

fn unit_dir(a: Point2, b: Point2) -> Point2 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let d = (dx * dx + dy * dy).sqrt();
    if d <= 1e-6 || !d.is_finite() {
        Point2 { x: 1.0, y: 0.0 }
    } else {
        Point2 {
            x: dx / d,
            y: dy / d,
        }
    }
}

fn left_normal(dir: Point2) -> Point2 {
    Point2 {
        x: -dir.y,
        y: dir.x,
    }
}

fn offset_pt(p: Point2, n: Point2, d: f32) -> Point2 {
    Point2 {
        x: p.x + n.x * d,
        y: p.y + n.y * d,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line() -> Vec<Point2> {
        vec![Point2 { x: 0.0, y: 0.0 }, Point2 { x: 100.0, y: 0.0 }]
    }

    #[test]
    fn length_and_slice() {
        let pts = line();
        assert!((polyline_length(&pts) - 100.0).abs() < 1e-4);
        let seg = slice_polyline(&pts, 25.0, 75.0);
        assert!((seg[0].x - 25.0).abs() < 1e-4);
        assert!((seg.last().unwrap().x - 75.0).abs() < 1e-4);
    }

    #[test]
    fn trim_paths_wraps_around() {
        let segs = trim_paths(&line(), 0.0, 0.4, 0.8);
        assert_eq!(segs.len(), 2);
        assert!((segs[0][0].x - 80.0).abs() < 1e-3);
        assert!((segs[1].last().unwrap().x - 20.0).abs() < 1e-3);
    }

    #[test]
    fn dash_splits_line() {
        let dashes = dash_polyline(&line(), &[20.0, 10.0], 0.0);
        assert!(dashes.len() >= 3);
    }

    #[test]
    fn hit_testing_distance_to_segment() {
        let d = distance_to_polyline(Point2 { x: 50.0, y: 12.0 }, &line());
        assert!((d - 12.0).abs() < 1e-4);
    }

    #[test]
    fn expand_stroke_creates_closed_outline() {
        let pts = vec![
            Point2 { x: 0.0, y: 0.0 },
            Point2 { x: 50.0, y: 0.0 },
            Point2 { x: 50.0, y: 50.0 },
        ];
        let outline = expand_stroke_outline(&pts, &StrokeStyle::default());
        assert!(outline.len() >= 6);
    }
}
