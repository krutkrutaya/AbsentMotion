//! Scene complexity metrics and `foss` / `compat` device footprint estimator.

use crate::scene::Scene;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SceneStats {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub total_time_ms: u32,
    pub layer_count: usize,
    pub layers_by_tag: BTreeMap<String, usize>,
    pub keyframe_count: usize,
    pub effect_count: usize,
    pub embedded_scene_count: usize,
    pub estimated_frame_bytes: u64,
    pub estimated_ram_mb: u64,
}

impl SceneStats {
    pub fn total_frames(&self) -> u64 {
        if self.fps == 0 {
            return 0;
        }
        ((self.total_time_ms as u64).saturating_mul(self.fps as u64) + 500) / 1000
    }

    /// Returns true if the scene fits comfortably on Android `compat` (API 26+) devices.
    pub fn fits_compat_budget(&self) -> bool {
        self.width <= 2048
            && self.height <= 2048
            && self.effect_count <= 24
            && self.estimated_ram_mb <= 256
    }

    pub fn summary_line(&self) -> String {
        format!(
            "{}x{} @{}fps, {}ms, {} layers, {} fx, {} kf, ~{} MiB",
            self.width,
            self.height,
            self.fps,
            self.total_time_ms,
            self.layer_count,
            self.effect_count,
            self.keyframe_count,
            self.estimated_ram_mb
        )
    }
}

pub fn collect_scene_stats(scene: &Scene) -> SceneStats {
    let w = scene.width();
    let h = scene.height();
    let fps = scene.fps();
    let total_time_ms = scene.total_time();
    let layers = scene.layers_at(0);
    let mut by_tag: BTreeMap<String, usize> = BTreeMap::new();
    let mut keyframe_count = 0usize;
    let mut effect_count = 0usize;
    let mut embedded_scene_count = 0usize;

    for layer in &layers {
        *by_tag.entry(layer.node.name.clone()).or_insert(0) += 1;
        if layer.node.name == "embedScene" {
            embedded_scene_count += 1;
        }
        effect_count = effect_count.saturating_add(count_tag_recursive(&layer.node, "effect"));
        keyframe_count = keyframe_count.saturating_add(count_tag_recursive(&layer.node, "kf"));
    }

    let frame_bytes = (w as u64).saturating_mul(h as u64).saturating_mul(4);
    // Rough estimate: base + double-buffered + effect scratch + layer caches.
    let mult = 3u64
        .saturating_add(effect_count.min(16) as u64)
        .saturating_add(embedded_scene_count.min(8) as u64);
    let est_bytes = frame_bytes.saturating_mul(mult);
    let est_mb = (est_bytes + (1024 * 1024 - 1)) / (1024 * 1024);

    SceneStats {
        width: w,
        height: h,
        fps,
        total_time_ms,
        layer_count: layers.len(),
        layers_by_tag: by_tag,
        keyframe_count,
        effect_count,
        embedded_scene_count,
        estimated_frame_bytes: frame_bytes,
        estimated_ram_mb: est_mb,
    }
}

fn count_tag_recursive(node: &crate::xml::XmlNode, tag: &str) -> usize {
    let mut total: usize = if node.name == tag { 1 } else { 0 };
    for child in &node.children {
        total = total.saturating_add(count_tag_recursive(child, tag));
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_layers_effects_and_keyframes() {
        let xml = r##"<scene title="Stats" width="1280" height="720" bgcolor="#ff000000" totalTime="2000" fps="30">
  <shape id="1" label="A" startTime="0" endTime="2000" fillType="color" s=".rect">
    <transform>
      <opacity><kf t="0" v="0" /><kf t="1" v="1" /></opacity>
    </transform>
    <effect id="app.absentmotion.effects.gaussianblur" />
  </shape>
  <text id="2" label="T" startTime="0" endTime="1000"><content>Hi</content></text>
</scene>"##;
        let scene = Scene::parse(xml).unwrap();
        let st = collect_scene_stats(&scene);
        assert_eq!(st.layer_count, 2);
        assert_eq!(st.effect_count, 1);
        assert_eq!(st.keyframe_count, 2);
        assert_eq!(st.total_frames(), 60);
        assert!(st.fits_compat_budget());
    }
}
