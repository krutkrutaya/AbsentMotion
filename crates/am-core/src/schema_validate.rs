//! Scene schema validation and structural lint diagnostics for AbsentMotion XML projects.

use crate::scene::Scene;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue {
    pub severity: Severity,
    pub code: &'static str,
    pub layer_id: Option<i64>,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValidationReport {
    pub issues: Vec<ValidationIssue>,
}

impl ValidationReport {
    pub fn has_errors(&self) -> bool {
        self.issues.iter().any(|i| i.severity == Severity::Error)
    }

    pub fn error_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|i| i.severity == Severity::Error)
            .count()
    }

    pub fn warning_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|i| i.severity == Severity::Warning)
            .count()
    }

    fn push_error(
        &mut self,
        code: &'static str,
        layer_id: Option<i64>,
        message: impl Into<String>,
    ) {
        self.issues.push(ValidationIssue {
            severity: Severity::Error,
            code,
            layer_id,
            message: message.into(),
        });
    }

    fn push_warn(&mut self, code: &'static str, layer_id: Option<i64>, message: impl Into<String>) {
        self.issues.push(ValidationIssue {
            severity: Severity::Warning,
            code,
            layer_id,
            message: message.into(),
        });
    }
}

/// Runs comprehensive integrity checks over a parsed [`Scene`].
pub fn validate_scene(scene: &Scene) -> ValidationReport {
    let mut report = ValidationReport::default();

    let w = scene.width();
    let h = scene.height();
    let fps = scene.fps();
    let total_time = scene.total_time() as i32;

    if w == 0 || h == 0 {
        report.push_error(
            "SCENE_ZERO_DIM",
            None,
            format!("invalid scene dimensions {w}x{h}"),
        );
    } else if w > 16384 || h > 16384 {
        report.push_warn(
            "SCENE_HUGE_DIM",
            None,
            format!("very large scene dimensions {w}x{h}"),
        );
    }
    if fps == 0 || fps > 240 {
        report.push_error(
            "SCENE_INVALID_FPS",
            None,
            format!("invalid scene fps {fps}"),
        );
    }
    if total_time <= 0 {
        report.push_error(
            "SCENE_ZERO_DURATION",
            None,
            format!("non-positive totalTime {total_time}"),
        );
    }

    let layers = scene.layers_at(0);
    let mut seen_ids = HashSet::new();
    let mut parents: HashMap<i64, i64> = HashMap::new();

    for layer in &layers {
        let id = layer.id();
        if id <= 0 {
            report.push_error(
                "LAYER_BAD_ID",
                Some(id),
                format!("layer has non-positive id {id}"),
            );
        } else if !seen_ids.insert(id) {
            report.push_error("LAYER_DUP_ID", Some(id), format!("duplicate layer id {id}"));
        }
        let start = layer
            .node
            .get("startTime")
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or_else(|| layer.start_time());
        let end = layer
            .node
            .get("endTime")
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or_else(|| layer.end_time());
        if end < start {
            report.push_error(
                "LAYER_NEG_DURATION",
                Some(id),
                format!("layer endTime ({end}) < startTime ({start})"),
            );
        } else if end == start {
            report.push_warn(
                "LAYER_ZERO_DURATION",
                Some(id),
                format!("layer has zero duration at {start}ms"),
            );
        }
        if start > total_time && total_time > 0 {
            report.push_warn(
                "LAYER_OUT_OF_RANGE",
                Some(id),
                format!("layer starts after scene end ({start}ms > {total_time}ms)"),
            );
        }
        if let Some(parent_str) = layer.node.get("parent") {
            if let Ok(pid) = parent_str.parse::<i64>() {
                if pid == id {
                    report.push_error("PARENT_SELF", Some(id), "layer references itself as parent");
                } else if pid > 0 {
                    parents.insert(id, pid);
                }
            }
        }
        if let Some(img_path) = layer.node.get("fillImage") {
            if img_path.contains("..") {
                report.push_warn(
                    "PATH_TRAVERSAL",
                    Some(id),
                    format!("fillImage contains parent traversal segment: {img_path}"),
                );
            }
        }
    }

    // Check dangling parent references and cycles.
    for (&child_id, &parent_id) in &parents {
        if !seen_ids.contains(&parent_id) {
            report.push_warn(
                "PARENT_MISSING",
                Some(child_id),
                format!("parent layer {parent_id} does not exist"),
            );
            continue;
        }
        let mut cursor = Some(parent_id);
        let mut steps = 0usize;
        while let Some(cur) = cursor {
            if cur == child_id {
                report.push_error(
                    "PARENT_CYCLE",
                    Some(child_id),
                    "cyclic parent hierarchy detected",
                );
                break;
            }
            steps += 1;
            if steps > 128 {
                report.push_error(
                    "PARENT_TOO_DEEP",
                    Some(child_id),
                    "parent chain exceeds maximum depth 128",
                );
                break;
            }
            cursor = parents.get(&cur).copied();
        }
    }

    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_scene_has_no_issues() {
        let s = Scene::parse(
            r##"<scene title="OK" width="1920" height="1080" bgcolor="#ff000000" totalTime="3000" fps="60">
  <shape id="1" label="Box" startTime="0" endTime="3000" fillType="color" s=".rect" />
</scene>"##,
        )
        .unwrap();
        let rep = validate_scene(&s);
        assert!(!rep.has_errors());
        assert_eq!(rep.warning_count(), 0);
    }

    #[test]
    fn detects_duplicate_ids_and_parent_cycle() {
        let s = Scene::parse(
            r##"<scene title="Bad" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="A" startTime="0" endTime="1000" parent="2" />
  <shape id="2" label="B" startTime="0" endTime="1000" parent="1" />
  <shape id="1" label="Dup" startTime="500" endTime="200" />
</scene>"##,
        )
        .unwrap();
        let rep = validate_scene(&s);
        assert!(rep.issues.iter().any(|i| i.code == "LAYER_DUP_ID"));
        assert!(rep.issues.iter().any(|i| i.code == "PARENT_CYCLE"));
        assert!(rep.issues.iter().any(|i| i.code == "LAYER_NEG_DURATION"));
    }
}
