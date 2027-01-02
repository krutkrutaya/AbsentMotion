//! Procedural tool parameter definitions, beat/beam generators, and tool specs.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// UI control kind exposed by a custom tool parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolParamKind {
    Float,
    Int,
    Bool,
    Color,
    Choice,
}

/// Declarative parameter definition for a custom tool.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolParamDef {
    pub id: String,
    pub label: String,
    pub kind: ToolParamKind,
    pub default_value: f64,
    pub min_value: f64,
    pub max_value: f64,
    pub step: f64,
}

impl ToolParamDef {
    /// Clamp a candidate float value safely inside this parameter's bounds.
    pub fn clamp(&self, value: f64) -> f64 {
        if !value.is_finite() {
            return self.default_value;
        }
        let lo = self.min_value.min(self.max_value);
        let hi = self.min_value.max(self.max_value);
        value.clamp(lo, hi)
    }
}

/// Parameters for generating rhythmic beam/flash segments aligned to beats.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeamConfig {
    pub start_ms: i32,
    pub end_ms: i32,
    pub count: usize,
    pub width_px: f32,
    pub angle_deg: f32,
    pub intensity: f32,
}

/// Generated beam event ready to be turned into scene layers or keyframes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeamEvent {
    pub time_ms: i32,
    pub duration_ms: i32,
    pub width_px: f32,
    pub angle_deg: f32,
    pub intensity: f32,
}

/// Generate evenly distributed beam events across `[start_ms, end_ms]`.
pub fn generate_beams(cfg: BeamConfig) -> Vec<BeamEvent> {
    let count = cfg.count.clamp(0, 512);
    if count == 0 || cfg.end_ms <= cfg.start_ms {
        return Vec::new();
    }
    let total = (cfg.end_ms - cfg.start_ms) as f64;
    let dur = (total / count as f64).round().max(16.0) as i32;
    let width = if cfg.width_px.is_finite() {
        cfg.width_px.clamp(1.0, 2000.0)
    } else {
        32.0
    };
    let intensity = if cfg.intensity.is_finite() {
        cfg.intensity.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let t = cfg.start_ms + ((total * i as f64) / count as f64).round() as i32;
        out.push(BeamEvent {
            time_ms: t,
            duration_ms: dur,
            width_px: width,
            angle_deg: cfg.angle_deg + (i as f32) * 15.0,
            intensity,
        });
    }
    out
}

/// Resolved runtime parameter map for executing a tool.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ToolParamValues {
    values: BTreeMap<String, f64>,
}

impl ToolParamValues {
    pub fn set(&mut self, def: &ToolParamDef, value: f64) {
        self.values.insert(def.id.clone(), def.clamp(value));
    }

    pub fn get(&self, def: &ToolParamDef) -> f64 {
        self.values
            .get(&def.id)
            .copied()
            .unwrap_or(def.default_value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn param_clamping_and_beam_generation() {
        let def = ToolParamDef {
            id: "power".into(),
            label: "Power".into(),
            kind: ToolParamKind::Float,
            default_value: 0.5,
            min_value: 0.0,
            max_value: 1.0,
            step: 0.05,
        };
        assert_eq!(def.clamp(9.0), 1.0);
        assert_eq!(def.clamp(f64::NAN), 0.5);

        let beams = generate_beams(BeamConfig {
            start_ms: 0,
            end_ms: 1000,
            count: 4,
            width_px: 40.0,
            angle_deg: 0.0,
            intensity: 0.8,
        });
        assert_eq!(beams.len(), 4);
        assert_eq!(beams[2].time_ms, 500);
    }
}
