//! Structural scene diffing and project summary comparison helpers.

use crate::scene::Scene;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerChange {
    Added { id: i64, tag: String, label: String },
    Removed { id: i64, tag: String, label: String },
    Modified { id: i64, fields: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SceneDiff {
    pub title_changed: Option<(String, String)>,
    pub resolution_changed: Option<((u32, u32), (u32, u32))>,
    pub duration_changed: Option<(u32, u32)>,
    pub fps_changed: Option<(u32, u32)>,
    pub bg_changed: Option<(u32, u32)>,
    pub layer_changes: Vec<LayerChange>,
}

impl SceneDiff {
    pub fn is_empty(&self) -> bool {
        self.title_changed.is_none()
            && self.resolution_changed.is_none()
            && self.duration_changed.is_none()
            && self.fps_changed.is_none()
            && self.bg_changed.is_none()
            && self.layer_changes.is_empty()
    }

    pub fn summary(&self) -> String {
        if self.is_empty() {
            return "no changes".to_string();
        }
        let mut parts = Vec::new();
        if self.title_changed.is_some() {
            parts.push("title".to_string());
        }
        if self.resolution_changed.is_some() {
            parts.push("resolution".to_string());
        }
        if self.duration_changed.is_some() {
            parts.push("duration".to_string());
        }
        if self.fps_changed.is_some() {
            parts.push("fps".to_string());
        }
        if self.bg_changed.is_some() {
            parts.push("background".to_string());
        }
        let added = self
            .layer_changes
            .iter()
            .filter(|c| matches!(c, LayerChange::Added { .. }))
            .count();
        let removed = self
            .layer_changes
            .iter()
            .filter(|c| matches!(c, LayerChange::Removed { .. }))
            .count();
        let modified = self
            .layer_changes
            .iter()
            .filter(|c| matches!(c, LayerChange::Modified { .. }))
            .count();
        if added > 0 {
            parts.push(format!("+{added} layers"));
        }
        if removed > 0 {
            parts.push(format!("-{removed} layers"));
        }
        if modified > 0 {
            parts.push(format!("~{modified} layers"));
        }
        parts.join(", ")
    }
}

/// Computes a deterministic structural diff between two parsed scenes.
pub fn diff_scenes(before: &Scene, after: &Scene) -> SceneDiff {
    let mut diff = SceneDiff::default();

    if before.title() != after.title() {
        diff.title_changed = Some((before.title(), after.title()));
    }
    if (before.width(), before.height()) != (after.width(), after.height()) {
        diff.resolution_changed = Some((
            (before.width(), before.height()),
            (after.width(), after.height()),
        ));
    }
    if before.total_time() != after.total_time() {
        diff.duration_changed = Some((before.total_time(), after.total_time()));
    }
    if before.fps() != after.fps() {
        diff.fps_changed = Some((before.fps(), after.fps()));
    }
    if before.bg_color() != after.bg_color() {
        diff.bg_changed = Some((before.bg_color(), after.bg_color()));
    }

    let before_map: BTreeMap<i64, _> = before
        .layers_at(0)
        .into_iter()
        .map(|l| (l.id(), l))
        .collect();
    let after_map: BTreeMap<i64, _> = after
        .layers_at(0)
        .into_iter()
        .map(|l| (l.id(), l))
        .collect();
    let mut all_ids = BTreeSet::new();
    all_ids.extend(before_map.keys().copied());
    all_ids.extend(after_map.keys().copied());

    for id in all_ids {
        match (before_map.get(&id), after_map.get(&id)) {
            (None, Some(a)) => diff.layer_changes.push(LayerChange::Added {
                id,
                tag: a.node.name.clone(),
                label: a.label().to_string(),
            }),
            (Some(b), None) => diff.layer_changes.push(LayerChange::Removed {
                id,
                tag: b.node.name.clone(),
                label: b.label().to_string(),
            }),
            (Some(b), Some(a)) => {
                let mut fields = Vec::new();
                if b.node.name != a.node.name {
                    fields.push("tag".to_string());
                }
                if b.label() != a.label() {
                    fields.push("label".to_string());
                }
                if b.start_time() != a.start_time() || b.end_time() != a.end_time() {
                    fields.push("timing".to_string());
                }
                if b.hidden() != a.hidden() {
                    fields.push("hidden".to_string());
                }
                if b.node.to_xml() != a.node.to_xml() && fields.is_empty() {
                    fields.push("content".to_string());
                }
                if !fields.is_empty() {
                    diff.layer_changes
                        .push(LayerChange::Modified { id, fields });
                }
            }
            (None, None) => {}
        }
    }

    diff
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diff_detects_added_removed_and_modified_layers() {
        let a = Scene::parse(
            r##"<scene title="A" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Keep" startTime="0" endTime="1000" fillType="color" s=".rect" />
  <shape id="2" label="Drop" startTime="0" endTime="1000" fillType="color" s=".rect" />
</scene>"##,
        )
        .unwrap();
        let b = Scene::parse(
            r##"<scene title="B" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="60">
  <shape id="1" label="Renamed" startTime="0" endTime="1000" fillType="color" s=".rect" />
  <shape id="3" label="New" startTime="0" endTime="500" fillType="color" s=".circle" />
</scene>"##,
        )
        .unwrap();
        let d = diff_scenes(&a, &b);
        assert!(!d.is_empty());
        assert_eq!(d.title_changed, Some(("A".into(), "B".into())));
        assert_eq!(d.fps_changed, Some((30, 60)));
        assert_eq!(d.layer_changes.len(), 3);
        assert!(d.summary().contains("+1 layers"));
        assert!(d.summary().contains("-1 layers"));
        assert!(d.summary().contains("~1 layers"));
    }

    #[test]
    fn diff_identical_scene_is_empty() {
        let xml = r##"<scene title="Same" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30" />"##;
        let s = Scene::parse(xml).unwrap();
        assert!(diff_scenes(&s, &s).is_empty());
    }
}
