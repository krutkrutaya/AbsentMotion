//! Typed effect parameter schema, bounds validation, default instantiation, and keyframe evaluation.

use crate::easing::Easing;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum ParamValue {
    Float(f32),
    Vec2([f32; 2]),
    Color(u32),
    Bool(bool),
    Choice(usize),
}

impl ParamValue {
    pub fn as_float(&self) -> Option<f32> {
        match self {
            Self::Float(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_vec2(&self) -> Option<[f32; 2]> {
        match self {
            Self::Vec2(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_color(&self) -> Option<u32> {
        match self {
            Self::Color(c) => Some(*c),
            _ => None,
        }
    }

    pub fn lerp(&self, other: &Self, t: f32) -> Self {
        let u = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else {
            0.0
        };
        match (self, other) {
            (Self::Float(a), Self::Float(b)) => Self::Float(a + (b - a) * u),
            (Self::Vec2(a), Self::Vec2(b)) => {
                Self::Vec2([a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u])
            }
            (Self::Color(a), Self::Color(b)) => Self::Color(crate::color::lerp_color(*a, *b, u)),
            _ => {
                if u < 0.5 {
                    self.clone()
                } else {
                    other.clone()
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParamConstraint {
    pub name: String,
    pub label: String,
    pub default_value: ParamValue,
    pub min: Option<f32>,
    pub max: Option<f32>,
    pub choices: Vec<String>,
}

impl ParamConstraint {
    pub fn float(
        name: impl Into<String>,
        label: impl Into<String>,
        default: f32,
        min: f32,
        max: f32,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            default_value: ParamValue::Float(default),
            min: Some(min),
            max: Some(max),
            choices: Vec::new(),
        }
    }

    pub fn vec2(name: impl Into<String>, label: impl Into<String>, default: [f32; 2]) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            default_value: ParamValue::Vec2(default),
            min: None,
            max: None,
            choices: Vec::new(),
        }
    }

    pub fn color(name: impl Into<String>, label: impl Into<String>, argb: u32) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            default_value: ParamValue::Color(argb),
            min: None,
            max: None,
            choices: Vec::new(),
        }
    }

    pub fn toggle(name: impl Into<String>, label: impl Into<String>, default: bool) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            default_value: ParamValue::Bool(default),
            min: None,
            max: None,
            choices: Vec::new(),
        }
    }

    pub fn choice(
        name: impl Into<String>,
        label: impl Into<String>,
        options: Vec<String>,
        default: usize,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            default_value: ParamValue::Choice(default),
            min: None,
            max: None,
            choices: options,
        }
    }

    /// Clamps or sanitizes a candidate value according to this constraint.
    pub fn sanitize(&self, value: &ParamValue) -> ParamValue {
        match (&self.default_value, value) {
            (ParamValue::Float(def), ParamValue::Float(v)) => {
                if !v.is_finite() {
                    return ParamValue::Float(*def);
                }
                let mut out = *v;
                if let Some(lo) = self.min {
                    out = out.max(lo);
                }
                if let Some(hi) = self.max {
                    out = out.min(hi);
                }
                ParamValue::Float(out)
            }
            (ParamValue::Vec2(def), ParamValue::Vec2(v)) => {
                let x = if v[0].is_finite() { v[0] } else { def[0] };
                let y = if v[1].is_finite() { v[1] } else { def[1] };
                ParamValue::Vec2([x, y])
            }
            (ParamValue::Color(_), ParamValue::Color(c)) => ParamValue::Color(*c),
            (ParamValue::Bool(_), ParamValue::Bool(b)) => ParamValue::Bool(*b),
            (ParamValue::Choice(_), ParamValue::Choice(idx)) => {
                let max_idx = self.choices.len().saturating_sub(1);
                ParamValue::Choice((*idx).min(max_idx))
            }
            (def, _) => def.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParamKeyframe {
    pub t_norm: f32,
    pub value: ParamValue,
    pub easing: Easing,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnimatedParam {
    pub value: ParamValue,
    pub keyframes: Vec<ParamKeyframe>,
}

impl AnimatedParam {
    pub fn constant(value: ParamValue) -> Self {
        Self {
            value,
            keyframes: Vec::new(),
        }
    }

    pub fn set_keyframe(&mut self, t_norm: f32, value: ParamValue, easing: Easing) {
        let t = if t_norm.is_finite() {
            t_norm.clamp(0.0, 1.0)
        } else {
            return;
        };
        if let Some(existing) = self
            .keyframes
            .iter_mut()
            .find(|kf| (kf.t_norm - t).abs() < 1e-4)
        {
            existing.value = value;
            existing.easing = easing;
            return;
        }
        self.keyframes.push(ParamKeyframe {
            t_norm: t,
            value,
            easing,
        });
        self.keyframes.sort_by(|a, b| {
            a.t_norm
                .partial_cmp(&b.t_norm)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }

    pub fn evaluate(&self, t_norm: f32) -> ParamValue {
        if self.keyframes.is_empty() {
            return self.value.clone();
        }
        let t = if t_norm.is_finite() {
            t_norm.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if t <= self.keyframes[0].t_norm {
            return self.keyframes[0].value.clone();
        }
        let last = &self.keyframes[self.keyframes.len() - 1];
        if t >= last.t_norm {
            return last.value.clone();
        }
        for pair in self.keyframes.windows(2) {
            let a = &pair[0];
            let b = &pair[1];
            if t >= a.t_norm && t <= b.t_norm {
                let span = (b.t_norm - a.t_norm).max(1e-6);
                let local_u = ((t - a.t_norm) / span).clamp(0.0, 1.0);
                let eased = b.easing.at(local_u);
                return a.value.lerp(&b.value, eased);
            }
        }
        self.value.clone()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EffectInstance {
    pub effect_id: String,
    pub enabled: bool,
    pub params: BTreeMap<String, AnimatedParam>,
}

impl EffectInstance {
    pub fn from_schema(effect_id: impl Into<String>, schema: &[ParamConstraint]) -> Self {
        let mut params = BTreeMap::new();
        for c in schema {
            params.insert(
                c.name.clone(),
                AnimatedParam::constant(c.default_value.clone()),
            );
        }
        Self {
            effect_id: effect_id.into(),
            enabled: true,
            params,
        }
    }

    pub fn validate_against(&mut self, schema: &[ParamConstraint]) {
        for c in schema {
            match self.params.get_mut(&c.name) {
                Some(ap) => {
                    ap.value = c.sanitize(&ap.value);
                    for kf in &mut ap.keyframes {
                        kf.value = c.sanitize(&kf.value);
                    }
                }
                None => {
                    self.params.insert(
                        c.name.clone(),
                        AnimatedParam::constant(c.default_value.clone()),
                    );
                }
            }
        }
    }

    pub fn eval_float(&self, name: &str, t_norm: f32, fallback: f32) -> f32 {
        self.params
            .get(name)
            .and_then(|p| p.evaluate(t_norm).as_float())
            .filter(|v| v.is_finite())
            .unwrap_or(fallback)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_clamps_and_replaces_nan() {
        let c = ParamConstraint::float("strength", "Strength", 0.5, 0.0, 2.0);
        assert_eq!(c.sanitize(&ParamValue::Float(9.0)), ParamValue::Float(2.0));
        assert_eq!(c.sanitize(&ParamValue::Float(-1.0)), ParamValue::Float(0.0));
        assert_eq!(
            c.sanitize(&ParamValue::Float(f32::NAN)),
            ParamValue::Float(0.5)
        );
    }

    #[test]
    fn animated_param_interpolates_linearly() {
        let mut ap = AnimatedParam::constant(ParamValue::Float(0.0));
        ap.set_keyframe(0.0, ParamValue::Float(0.0), Easing::Linear);
        ap.set_keyframe(1.0, ParamValue::Float(100.0), Easing::Linear);
        let mid = ap.evaluate(0.5).as_float().unwrap();
        assert!((mid - 50.0).abs() < 1e-3);
    }

    #[test]
    fn instance_validates_missing_params() {
        let schema = vec![
            ParamConstraint::float("radius", "Radius", 10.0, 0.0, 200.0),
            ParamConstraint::toggle("invert", "Invert", false),
        ];
        let mut inst = EffectInstance {
            effect_id: "gaussian_blur".into(),
            enabled: true,
            params: BTreeMap::new(),
        };
        inst.validate_against(&schema);
        assert_eq!(inst.eval_float("radius", 0.0, 0.0), 10.0);
        assert!(inst.params.contains_key("invert"));
    }
}
