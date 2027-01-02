//! Multi-touch pointer gesture recognizer (pan, pinch-zoom, two-finger rotate, tap/double-tap).

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointerPos {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GestureEvent {
    None,
    Tap {
        x: f32,
        y: f32,
    },
    DoubleTap {
        x: f32,
        y: f32,
    },
    Pan {
        dx: f32,
        dy: f32,
    },
    PinchRotate {
        scale: f32,
        delta_angle_rad: f32,
        cx: f32,
        cy: f32,
    },
}

pub struct GestureRecognizer {
    pointers: BTreeMap<u64, PointerPos>,
    down_pos: Option<PointerPos>,
    down_time_ms: u64,
    last_tap_ms: Option<u64>,
    last_tap_pos: Option<PointerPos>,
    moved_beyond_slop: bool,
    pub touch_slop_px: f32,
    pub double_tap_ms: u64,
}

impl Default for GestureRecognizer {
    fn default() -> Self {
        Self {
            pointers: BTreeMap::new(),
            down_pos: None,
            down_time_ms: 0,
            last_tap_ms: None,
            last_tap_pos: None,
            moved_beyond_slop: false,
            touch_slop_px: 8.0,
            double_tap_ms: 320,
        }
    }
}

impl GestureRecognizer {
    pub fn active_count(&self) -> usize {
        self.pointers.len()
    }

    pub fn pointer_down(&mut self, id: u64, x: f32, y: f32, time_ms: u64) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        self.pointers.insert(id, PointerPos { x, y });
        if self.pointers.len() == 1 {
            self.down_pos = Some(PointerPos { x, y });
            self.down_time_ms = time_ms;
            self.moved_beyond_slop = false;
        }
    }

    pub fn pointer_move(&mut self, id: u64, x: f32, y: f32) -> GestureEvent {
        if !x.is_finite() || !y.is_finite() {
            return GestureEvent::None;
        }
        let Some(&prev_one) = self.pointers.get(&id) else {
            return GestureEvent::None;
        };

        if self.pointers.len() == 1 {
            self.pointers.insert(id, PointerPos { x, y });
            if let Some(d0) = self.down_pos {
                let dist = ((x - d0.x).powi(2) + (y - d0.y).powi(2)).sqrt();
                if dist > self.touch_slop_px {
                    self.moved_beyond_slop = true;
                }
            }
            if self.moved_beyond_slop {
                return GestureEvent::Pan {
                    dx: x - prev_one.x,
                    dy: y - prev_one.y,
                };
            }
            return GestureEvent::None;
        }

        if self.pointers.len() == 2 {
            let keys: Vec<u64> = self.pointers.keys().copied().collect();
            let p0_old = self.pointers[&keys[0]];
            let p1_old = self.pointers[&keys[1]];
            let old_dx = p1_old.x - p0_old.x;
            let old_dy = p1_old.y - p0_old.y;
            let old_dist = (old_dx * old_dx + old_dy * old_dy).sqrt().max(1.0);
            let old_ang = old_dy.atan2(old_dx);

            self.pointers.insert(id, PointerPos { x, y });
            let p0_new = self.pointers[&keys[0]];
            let p1_new = self.pointers[&keys[1]];
            let new_dx = p1_new.x - p0_new.x;
            let new_dy = p1_new.y - p0_new.y;
            let new_dist = (new_dx * new_dx + new_dy * new_dy).sqrt().max(1.0);
            let new_ang = new_dy.atan2(new_dx);

            let mut delta_ang = new_ang - old_ang;
            while delta_ang > std::f32::consts::PI {
                delta_ang -= std::f32::consts::TAU;
            }
            while delta_ang < -std::f32::consts::PI {
                delta_ang += std::f32::consts::TAU;
            }
            self.moved_beyond_slop = true;
            return GestureEvent::PinchRotate {
                scale: (new_dist / old_dist).clamp(0.2, 5.0),
                delta_angle_rad: delta_ang,
                cx: (p0_new.x + p1_new.x) * 0.5,
                cy: (p0_new.y + p1_new.y) * 0.5,
            };
        }

        self.pointers.insert(id, PointerPos { x, y });
        GestureEvent::None
    }

    pub fn pointer_up(&mut self, id: u64, time_ms: u64) -> GestureEvent {
        let Some(pos) = self.pointers.remove(&id) else {
            return GestureEvent::None;
        };
        if self.pointers.is_empty()
            && !self.moved_beyond_slop
            && time_ms.saturating_sub(self.down_time_ms) < 500
        {
            if let (Some(prev_t), Some(prev_p)) = (self.last_tap_ms, self.last_tap_pos) {
                let d = ((pos.x - prev_p.x).powi(2) + (pos.y - prev_p.y).powi(2)).sqrt();
                if time_ms.saturating_sub(prev_t) <= self.double_tap_ms
                    && d <= self.touch_slop_px * 3.0
                {
                    self.last_tap_ms = None;
                    self.last_tap_pos = None;
                    return GestureEvent::DoubleTap { x: pos.x, y: pos.y };
                }
            }
            self.last_tap_ms = Some(time_ms);
            self.last_tap_pos = Some(pos);
            return GestureEvent::Tap { x: pos.x, y: pos.y };
        }
        GestureEvent::None
    }

    pub fn cancel_all(&mut self) {
        self.pointers.clear();
        self.down_pos = None;
        self.moved_beyond_slop = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_tap_and_double_tap() {
        let mut g = GestureRecognizer::default();
        g.pointer_down(1, 50.0, 50.0, 0);
        assert!(matches!(g.pointer_up(1, 60), GestureEvent::Tap { .. }));
        g.pointer_down(1, 52.0, 50.0, 200);
        assert!(matches!(
            g.pointer_up(1, 240),
            GestureEvent::DoubleTap { .. }
        ));
    }

    #[test]
    fn detects_pinch_scale() {
        let mut g = GestureRecognizer::default();
        g.pointer_down(1, 0.0, 0.0, 0);
        g.pointer_down(2, 100.0, 0.0, 0);
        let ev = g.pointer_move(2, 200.0, 0.0);
        match ev {
            GestureEvent::PinchRotate { scale, .. } => assert!((scale - 2.0).abs() < 1e-3),
            _ => panic!("expected pinch"),
        }
    }
}
