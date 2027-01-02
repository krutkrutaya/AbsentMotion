//! Drawing mode overlay model: brush strokes, point simplification, undo/redo, and bounds.
//!
//! Ported from `shared/kotlin/app/absentmotion/ui/editor/DrawingEditor.kt`.

/// Drawing tool kind active in the canvas overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawTool {
    #[default]
    Brush,
    Eraser,
    Line,
    Rect,
    Ellipse,
    Fill,
}

impl DrawTool {
    /// Parse a UI tool name.
    pub fn parse(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "eraser" => Self::Eraser,
            "line" => Self::Line,
            "rect" => Self::Rect,
            "ellipse" => Self::Ellipse,
            "fill" => Self::Fill,
            _ => Self::Brush,
        }
    }

    /// Lowercase identifier.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Brush => "brush",
            Self::Eraser => "eraser",
            Self::Line => "line",
            Self::Rect => "rect",
            Self::Ellipse => "ellipse",
            Self::Fill => "fill",
        }
    }
}

/// Single pointer sample inside a stroke.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrokePoint {
    pub x: f32,
    pub y: f32,
    pub pressure: f32,
    pub time_ms: u64,
}

impl StrokePoint {
    /// Construct a sanitized stroke point (rejects NaN/Inf, clamps pressure to `[0, 1]`).
    pub fn new(x: f32, y: f32, pressure: f32, time_ms: u64) -> Option<Self> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        let p = if pressure.is_finite() {
            pressure.clamp(0.0, 1.0)
        } else {
            1.0
        };
        Some(Self {
            x,
            y,
            pressure: p,
            time_ms,
        })
    }

    /// Euclidean distance to another point.
    pub fn distance(self, other: Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

/// Brush appearance parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrushStyle {
    pub size: f32,
    pub opacity: f32,
    pub hardness: f32,
    pub spacing: f32,
    pub color: u32,
}

impl Default for BrushStyle {
    fn default() -> Self {
        Self {
            size: 12.0,
            opacity: 1.0,
            hardness: 0.85,
            spacing: 0.25,
            color: 0xFFFF_FFFF,
        }
    }
}

impl BrushStyle {
    /// Clamp all numeric parameters into safe, non-degenerate ranges.
    #[must_use]
    pub fn sanitized(mut self) -> Self {
        self.size = if self.size.is_finite() {
            self.size.clamp(0.5, 512.0)
        } else {
            12.0
        };
        self.opacity = if self.opacity.is_finite() {
            self.opacity.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.hardness = if self.hardness.is_finite() {
            self.hardness.clamp(0.0, 1.0)
        } else {
            0.85
        };
        self.spacing = if self.spacing.is_finite() {
            self.spacing.clamp(0.05, 4.0)
        } else {
            0.25
        };
        self
    }
}

/// Axis-aligned bounding box in canvas coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrokeBounds {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
}

impl StrokeBounds {
    /// Width of the bounding box.
    pub fn width(self) -> f32 {
        (self.max_x - self.min_x).max(0.0)
    }

    /// Height of the bounding box.
    pub fn height(self) -> f32 {
        (self.max_y - self.min_y).max(0.0)
    }
}

/// Recorded freehand or primitive stroke.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    pub id: u64,
    pub tool: DrawTool,
    pub style: BrushStyle,
    pub points: Vec<StrokePoint>,
    pub closed: bool,
}

impl Stroke {
    /// Compute the bounding box expanded by half the brush size.
    pub fn bounds(&self) -> Option<StrokeBounds> {
        let first = self.points.first()?;
        let pad = self.style.size.max(0.0) * 0.5;
        let (mut min_x, mut max_x) = (first.x, first.x);
        let (mut min_y, mut max_y) = (first.y, first.y);
        for p in &self.points[1..] {
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
        }
        Some(StrokeBounds {
            min_x: min_x - pad,
            min_y: min_y - pad,
            max_x: max_x + pad,
            max_y: max_y + pad,
        })
    }

    /// Total polyline length in canvas pixels.
    pub fn length(&self) -> f32 {
        self.points.windows(2).map(|w| w[0].distance(w[1])).sum()
    }

    /// Return a simplified copy using Ramer-Douglas-Peucker with tolerance `epsilon`.
    pub fn simplified(&self, epsilon: f32) -> Vec<StrokePoint> {
        let eps = epsilon.max(0.0);
        if self.points.len() <= 2 || eps == 0.0 {
            return self.points.clone();
        }
        let mut keep = vec![false; self.points.len()];
        keep[0] = true;
        keep[self.points.len() - 1] = true;
        // Iterative stack avoids stack overflow on very long strokes.
        let mut stack = vec![(0usize, self.points.len() - 1)];
        while let Some((start, end)) = stack.pop() {
            if end <= start + 1 {
                continue;
            }
            let a = self.points[start];
            let b = self.points[end];
            let mut max_dist = -1.0f32;
            let mut max_idx = start;
            for (idx, pt) in self.points.iter().enumerate().take(end).skip(start + 1) {
                let d = point_to_segment_distance(*pt, a, b);
                if d > max_dist {
                    max_dist = d;
                    max_idx = idx;
                }
            }
            if max_dist > eps {
                keep[max_idx] = true;
                stack.push((start, max_idx));
                stack.push((max_idx, end));
            }
        }
        self.points
            .iter()
            .zip(keep)
            .filter_map(|(pt, k)| k.then_some(*pt))
            .collect()
    }

    /// Convert the stroke points into an SVG path `d` attribute string.
    pub fn to_svg_path(&self) -> String {
        let Some(first) = self.points.first() else {
            return String::new();
        };
        let mut out = format!("M{:.2},{:.2}", first.x, first.y);
        for pt in &self.points[1..] {
            out.push_str(&format!(" L{:.2},{:.2}", pt.x, pt.y));
        }
        if self.closed && self.points.len() > 2 {
            out.push_str(" Z");
        }
        out
    }
}

fn point_to_segment_distance(p: StrokePoint, a: StrokePoint, b: StrokePoint) -> f32 {
    let abx = b.x - a.x;
    let aby = b.y - a.y;
    let len_sq = abx * abx + aby * aby;
    if len_sq <= f32::EPSILON {
        return p.distance(a);
    }
    let t = (((p.x - a.x) * abx + (p.y - a.y) * aby) / len_sq).clamp(0.0, 1.0);
    let proj_x = a.x + t * abx;
    let proj_y = a.y + t * aby;
    let dx = p.x - proj_x;
    let dy = p.y - proj_y;
    (dx * dx + dy * dy).sqrt()
}

/// Stateful drawing session with bounded stroke history and undo/redo.
#[derive(Debug, Clone)]
pub struct DrawingSession {
    pub tool: DrawTool,
    pub style: BrushStyle,
    pub max_strokes: usize,
    pub max_points_per_stroke: usize,
    next_id: u64,
    active: Option<Stroke>,
    strokes: Vec<Stroke>,
    undone: Vec<Stroke>,
}

impl Default for DrawingSession {
    fn default() -> Self {
        Self::new(500, 10_000)
    }
}

impl DrawingSession {
    /// Create a bounded drawing session.
    pub fn new(max_strokes: usize, max_points_per_stroke: usize) -> Self {
        Self {
            tool: DrawTool::Brush,
            style: BrushStyle::default(),
            max_strokes: max_strokes.max(1),
            max_points_per_stroke: max_points_per_stroke.max(2),
            next_id: 1,
            active: None,
            strokes: Vec::new(),
            undone: Vec::new(),
        }
    }

    /// Begin a new stroke at `pt`. Ignores non-finite coordinates.
    pub fn begin_stroke(&mut self, pt: StrokePoint) {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.active = Some(Stroke {
            id,
            tool: self.tool,
            style: self.style.sanitized(),
            points: vec![pt],
            closed: false,
        });
    }

    /// Append a point to the active stroke if it passes minimum movement and point cap.
    pub fn push_point(&mut self, pt: StrokePoint, min_spacing_px: f32) -> bool {
        let Some(stroke) = self.active.as_mut() else {
            return false;
        };
        if stroke.points.len() >= self.max_points_per_stroke {
            return false;
        }
        if let Some(last) = stroke.points.last() {
            if last.distance(pt) < min_spacing_px.max(0.0) {
                return false;
            }
        }
        stroke.points.push(pt);
        true
    }

    /// Commit the active stroke, enforcing the maximum history cap.
    pub fn end_stroke(&mut self) -> Option<u64> {
        let mut stroke = self.active.take()?;
        if stroke.points.is_empty() {
            return None;
        }
        if stroke.tool == DrawTool::Brush && stroke.points.len() > 2 {
            stroke.points = stroke.simplified(0.5);
        }
        let id = stroke.id;
        if self.strokes.len() >= self.max_strokes {
            self.strokes.remove(0);
        }
        self.strokes.push(stroke);
        self.undone.clear();
        Some(id)
    }

    /// Cancel the in-progress stroke without modifying history.
    pub fn cancel_stroke(&mut self) {
        self.active = None;
    }

    /// Undo the last committed stroke.
    pub fn undo(&mut self) -> Option<Stroke> {
        let s = self.strokes.pop()?;
        self.undone.push(s.clone());
        Some(s)
    }

    /// Redo the last undone stroke.
    pub fn redo(&mut self) -> Option<Stroke> {
        let s = self.undone.pop()?;
        self.strokes.push(s.clone());
        Some(s)
    }

    /// Borrow all committed strokes in draw order.
    pub fn strokes(&self) -> &[Stroke] {
        &self.strokes
    }

    /// Clear all strokes and redo history.
    pub fn clear(&mut self) {
        self.active = None;
        self.strokes.clear();
        self.undone.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stroke_rejects_nan_and_simplifies() {
        assert!(StrokePoint::new(f32::NAN, 1.0, 0.5, 0).is_none());
        let mut session = DrawingSession::new(4, 100);
        session.begin_stroke(StrokePoint::new(0.0, 0.0, 1.0, 0).unwrap());
        for i in 1..=10 {
            let p = StrokePoint::new(i as f32 * 5.0, 0.0, 1.0, i).unwrap();
            session.push_point(p, 1.0);
        }
        let id = session.end_stroke().unwrap();
        assert_eq!(id, 1);
        // Collinear points simplify down to endpoints.
        assert_eq!(session.strokes()[0].points.len(), 2);
        assert!(session.strokes()[0].to_svg_path().starts_with("M0.00,0.00"));
        assert!(session.undo().is_some());
        assert!(session.strokes().is_empty());
        assert!(session.redo().is_some());
        assert_eq!(session.strokes().len(), 1);
    }

    #[test]
    fn session_respects_max_strokes_cap() {
        let mut session = DrawingSession::new(2, 10);
        for i in 0..5 {
            session.begin_stroke(StrokePoint::new(i as f32, 0.0, 1.0, i).unwrap());
            session.end_stroke();
        }
        assert_eq!(session.strokes().len(), 2);
    }
}
