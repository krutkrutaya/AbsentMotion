//! Nested `<embedScene>` time remapping, cycle detection, and composition flattening.

use crate::scene::{Layer, Scene};
use crate::xml::XmlNode;
use std::collections::HashSet;

pub const MAX_NEST_DEPTH: usize = 16;
pub const MAX_FLATTENED_LAYERS: usize = 4_096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RetimeMode {
    #[default]
    Normal,
    Loop,
    PingPong,
    Freeze,
    Reverse,
}

impl RetimeMode {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "loop" | "repeat" => Self::Loop,
            "pingpong" | "ping-pong" | "bounce" => Self::PingPong,
            "freeze" | "hold" | "still" => Self::Freeze,
            "reverse" | "rev" => Self::Reverse,
            _ => Self::Normal,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeRemap {
    pub mode: RetimeMode,
    pub speed: f32,
    pub retime_in_ms: i32,
    pub retime_out_ms: i32,
    pub offset_ms: i32,
}

impl Default for TimeRemap {
    fn default() -> Self {
        Self {
            mode: RetimeMode::Normal,
            speed: 1.0,
            retime_in_ms: 0,
            retime_out_ms: 0,
            offset_ms: 0,
        }
    }
}

impl TimeRemap {
    pub fn from_scene_attrs(scene: &Scene) -> Self {
        let mode = scene
            .node
            .get("retime")
            .map(RetimeMode::parse)
            .unwrap_or(RetimeMode::Normal);
        let speed = scene
            .node
            .get("speed")
            .and_then(|s| s.parse::<f32>().ok())
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(1.0);
        let retime_in_ms = scene
            .node
            .get("retimeIn")
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0)
            .max(0);
        let retime_out_ms = scene
            .node
            .get("retimeOut")
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(scene.total_time() as i32)
            .max(retime_in_ms);
        let offset_ms = scene
            .node
            .get("retimeOffset")
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);
        Self {
            mode,
            speed,
            retime_in_ms,
            retime_out_ms,
            offset_ms,
        }
    }

    /// Maps an outer local time (relative to the embedScene layer's `startTime`) to inner time.
    pub fn map_time(&self, outer_local_ms: i32) -> i32 {
        let span = self.retime_out_ms.saturating_sub(self.retime_in_ms);
        if span <= 0 {
            return self.retime_in_ms;
        }
        let speed = if self.speed.is_finite() && self.speed > 0.0 {
            self.speed.clamp(0.01, 100.0)
        } else {
            1.0
        };
        let scaled =
            ((outer_local_ms.saturating_add(self.offset_ms)) as f64 * speed as f64).round() as i64;
        let span64 = span as i64;
        let in64 = self.retime_in_ms as i64;

        let inner = match self.mode {
            RetimeMode::Normal => in64 + scaled.clamp(0, span64),
            RetimeMode::Freeze => in64,
            RetimeMode::Reverse => self.retime_out_ms as i64 - scaled.clamp(0, span64),
            RetimeMode::Loop => in64 + scaled.rem_euclid(span64),
            RetimeMode::PingPong => {
                let cycle = span64.saturating_mul(2);
                if cycle <= 0 {
                    in64
                } else {
                    let m = scaled.rem_euclid(cycle);
                    if m <= span64 {
                        in64 + m
                    } else {
                        self.retime_out_ms as i64 - (m - span64)
                    }
                }
            }
        };
        inner.clamp(i32::MIN as i64, i32::MAX as i64) as i32
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FlattenedLayerRef {
    pub layer_id: i64,
    pub tag: String,
    pub label: String,
    pub depth: usize,
    pub local_time_ms: i32,
    pub parent_chain: Vec<i64>,
}

/// Evaluates active layers recursively across `<embedScene>` children at `time_ms`.
pub fn flatten_active_layers(scene: &Scene, time_ms: i32) -> Vec<FlattenedLayerRef> {
    let mut out = Vec::new();
    let mut visited = HashSet::new();
    let mut parent_chain = Vec::new();
    flatten_recursive(scene, time_ms, 0, &mut visited, &mut parent_chain, &mut out);
    out
}

fn flatten_recursive(
    scene: &Scene,
    time_ms: i32,
    depth: usize,
    visited: &mut HashSet<i64>,
    parent_chain: &mut Vec<i64>,
    out: &mut Vec<FlattenedLayerRef>,
) {
    if depth > MAX_NEST_DEPTH || out.len() >= MAX_FLATTENED_LAYERS {
        return;
    }
    for layer in scene.layers_at(time_ms) {
        if out.len() >= MAX_FLATTENED_LAYERS {
            return;
        }
        if !layer.active_at(time_ms) || layer.hidden() {
            continue;
        }
        if layer.node.name == "embedScene" {
            let id = layer.id();
            if !visited.insert(id) {
                continue;
            }
            if let Some(sub_node) = layer.node.child("scene") {
                if let Ok(sub_scene) = Scene::parse(&sub_node.to_xml()) {
                    let remap = TimeRemap::from_scene_attrs(&sub_scene);
                    let outer_local = time_ms.saturating_sub(layer.start_time());
                    let inner_time = remap.map_time(outer_local);
                    parent_chain.push(id);
                    flatten_recursive(
                        &sub_scene,
                        inner_time,
                        depth + 1,
                        visited,
                        parent_chain,
                        out,
                    );
                    parent_chain.pop();
                }
            }
            visited.remove(&id);
        } else {
            out.push(FlattenedLayerRef {
                layer_id: layer.id(),
                tag: layer.node.name.clone(),
                label: layer.label().to_string(),
                depth,
                local_time_ms: time_ms.saturating_sub(layer.start_time()),
                parent_chain: parent_chain.clone(),
            });
        }
    }
}

/// Computes maximum nesting depth of `<embedScene>` nodes in a scene.
pub fn max_nesting_depth(scene: &Scene) -> usize {
    let mut best = 0usize;
    for layer in scene.layers_at(0) {
        let d = layer_depth(&layer, 0);
        if d > best {
            best = d;
        }
    }
    best
}

fn layer_depth(layer: &Layer, current: usize) -> usize {
    if current >= MAX_NEST_DEPTH || layer.node.name != "embedScene" {
        return current;
    }
    child_depth(&layer.node, current)
}

fn child_depth(node: &XmlNode, current: usize) -> usize {
    if current >= MAX_NEST_DEPTH {
        return current;
    }
    let Some(sub_node) = node.child("scene") else {
        return current + 1;
    };
    let mut best = current + 1;
    for child in &sub_node.children {
        if child.name == "embedScene" {
            let d = child_depth(child, current + 1);
            if d > best {
                best = d;
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retime_modes_map_correctly() {
        let loop_r = TimeRemap {
            mode: RetimeMode::Loop,
            speed: 1.0,
            retime_in_ms: 0,
            retime_out_ms: 1000,
            offset_ms: 0,
        };
        assert_eq!(loop_r.map_time(1250), 250);
        assert_eq!(loop_r.map_time(1000), 0);

        let pp = TimeRemap {
            mode: RetimeMode::PingPong,
            ..loop_r
        };
        assert_eq!(pp.map_time(1200), 800);
        assert_eq!(pp.map_time(2100), 100);

        let rev = TimeRemap {
            mode: RetimeMode::Reverse,
            ..loop_r
        };
        assert_eq!(rev.map_time(250), 750);
    }

    #[test]
    fn flatten_descends_into_embed_scene() {
        let xml = r##"<scene title="Main" width="100" height="100" bgcolor="#ff000000" totalTime="2000" fps="30">
  <embedScene id="1" label="Group" startTime="0" endTime="2000">
    <scene title="" width="100" height="100" bgcolor="#00000000" totalTime="1000" fps="30" retime="loop" retimeIn="0" retimeOut="1000">
      <shape id="2" label="Inner" startTime="0" endTime="1000" fillType="color" s=".rect" />
    </scene>
  </embedScene>
</scene>"##;
        let scene = Scene::parse(xml).unwrap();
        let flat = flatten_active_layers(&scene, 1300);
        assert_eq!(flat.len(), 1);
        assert_eq!(flat[0].layer_id, 2);
        assert_eq!(flat[0].depth, 1);
        assert_eq!(flat[0].local_time_ms, 300);
        assert_eq!(flat[0].parent_chain, vec![1]);
        assert_eq!(max_nesting_depth(&scene), 1);
    }
}
