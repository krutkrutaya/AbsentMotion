//! Property inspector numeric scrubbing, clamping, and layer transform reset state.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrubModifiers {
    pub fine: bool,
    pub snap: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NumericFieldSpec {
    pub min: f32,
    pub max: f32,
    pub default_value: f32,
    pub sensitivity: f32,
    pub snap_step: f32,
}

impl NumericFieldSpec {
    pub fn apply_drag(&self, start_value: f32, drag_px: f32, mods: ScrubModifiers) -> f32 {
        if !start_value.is_finite() || !drag_px.is_finite() {
            return self.default_value;
        }
        let scale = if mods.fine { 0.1 } else { 1.0 };
        let mut next = start_value + drag_px * self.sensitivity * scale;
        if mods.snap && self.snap_step > 1e-4 {
            next = (next / self.snap_step).round() * self.snap_step;
        }
        next.clamp(self.min, self.max)
    }

    pub fn clamp(&self, v: f32) -> f32 {
        if v.is_finite() {
            v.clamp(self.min, self.max)
        } else {
            self.default_value
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct InspectorTransform {
    pub pos_x: f32,
    pub pos_y: f32,
    pub pos_z: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub rotation_deg: f32,
    pub opacity: f32,
    pub lock_uniform_scale: bool,
}

impl Default for InspectorTransform {
    fn default() -> Self {
        Self {
            pos_x: 0.0,
            pos_y: 0.0,
            pos_z: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation_deg: 0.0,
            opacity: 1.0,
            lock_uniform_scale: true,
        }
    }
}

impl InspectorTransform {
    pub fn set_scale_x(&mut self, next_x: f32) {
        let clamped = if next_x.is_finite() {
            next_x.clamp(0.01, 50.0)
        } else {
            1.0
        };
        if self.lock_uniform_scale && self.scale_x.abs() > 1e-4 {
            let ratio = clamped / self.scale_x;
            self.scale_y = (self.scale_y * ratio).clamp(0.01, 50.0);
        }
        self.scale_x = clamped;
    }

    pub fn reset_transform(&mut self) {
        *self = Self::default();
    }

    pub fn is_identity(&self) -> bool {
        self.pos_x.abs() < 1e-3
            && self.pos_y.abs() < 1e-3
            && self.pos_z.abs() < 1e-3
            && (self.scale_x - 1.0).abs() < 1e-3
            && (self.scale_y - 1.0).abs() < 1e-3
            && self.rotation_deg.abs() < 1e-3
            && (self.opacity - 1.0).abs() < 1e-3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_drag_respects_fine_and_snap() {
        let spec = NumericFieldSpec {
            min: -360.0,
            max: 360.0,
            default_value: 0.0,
            sensitivity: 1.0,
            snap_step: 15.0,
        };
        assert_eq!(
            spec.apply_drag(
                0.0,
                22.0,
                ScrubModifiers {
                    fine: false,
                    snap: true
                }
            ),
            15.0
        );
        assert!(
            (spec.apply_drag(
                0.0,
                20.0,
                ScrubModifiers {
                    fine: true,
                    snap: false
                }
            ) - 2.0)
                .abs()
                < 1e-4
        );
    }

    #[test]
    fn uniform_scale_lock_updates_both_axes() {
        let mut tr = InspectorTransform::default();
        tr.set_scale_x(2.0);
        assert!((tr.scale_x - 2.0).abs() < 1e-4);
        assert!((tr.scale_y - 2.0).abs() < 1e-4);
        tr.reset_transform();
        assert!(tr.is_identity());
    }
}
