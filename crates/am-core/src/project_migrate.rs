//! Legacy project XML migration helpers normalizing effect IDs, blend modes, and attributes.

use crate::scene::Scene;
use crate::xml::XmlNode;

pub const CURRENT_SCHEMA_VERSION: u32 = 6;

const LEGACY_EFFECT_MAP: &[(&str, &str)] = &[
    (
        "com.alightcreative.effects.gaussianblur",
        "app.absentmotion.effects.gaussianblur",
    ),
    (
        "com.alightcreative.effects.glow",
        "app.absentmotion.effects.glow",
    ),
    (
        "com.alightcreative.effects.motionblur2",
        "app.absentmotion.effects.motionblur2",
    ),
    (
        "com.alightcreative.effects.tiles",
        "app.absentmotion.effects.tiles",
    ),
    (
        "com.alightcreative.effects.oscillate",
        "app.absentmotion.effects.oscillate",
    ),
    (
        "com.alightcreative.effects.rgb",
        "app.absentmotion.effects.rgbsplit",
    ),
    (
        "com.alightcreative.effects.vignette",
        "app.absentmotion.effects.vignette",
    ),
    (
        "com.alightcreative.effects.sharpen",
        "app.absentmotion.effects.sharpen",
    ),
];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MigrationReport {
    pub remapped_effects: usize,
    pub normalized_blends: usize,
    pub fixed_dimensions: bool,
    pub warnings: Vec<String>,
}

fn set_attr(node: &mut XmlNode, key: &str, value: &str) {
    node.attrs.retain(|(k, _)| k != key);
    node.attrs.push((key.to_string(), value.to_string()));
}

/// Normalizes legacy Alight/older-AM attributes in-place on a parsed [`Scene`].
pub fn migrate_scene(scene: &mut Scene) -> MigrationReport {
    let mut report = MigrationReport::default();

    if scene.node.get("width").is_none() || scene.width() == 0 {
        set_attr(&mut scene.node, "width", "1080");
        report.fixed_dimensions = true;
    }
    if scene.node.get("height").is_none() || scene.height() == 0 {
        set_attr(&mut scene.node, "height", "1920");
        report.fixed_dimensions = true;
    }
    if scene.node.get("fps").is_none() || scene.fps() == 0 {
        set_attr(&mut scene.node, "fps", "30");
    }
    if scene.node.get("am").is_none() {
        set_attr(&mut scene.node, "am", "app.absentmotion");
    }
    set_attr(
        &mut scene.node,
        "schemaVersion",
        &CURRENT_SCHEMA_VERSION.to_string(),
    );

    migrate_node_recursive(&mut scene.node, &mut report);
    report
}

fn migrate_node_recursive(node: &mut XmlNode, report: &mut MigrationReport) {
    if node.name == "effect" {
        if let Some(id) = node.get("id") {
            let owned = id.to_string();
            for &(legacy, modern) in LEGACY_EFFECT_MAP {
                if owned == legacy {
                    set_attr(node, "id", modern);
                    report.remapped_effects += 1;
                    break;
                }
            }
        }
    }
    if let Some(blend) = node.get("blending") {
        let lower = blend.trim().to_ascii_lowercase();
        let canonical = match lower.as_str() {
            "linear_dodge" | "lineardodge" => Some("linearDodge"),
            "color_dodge" | "colordodge" => Some("colorDodge"),
            "color_burn" | "colorburn" => Some("colorBurn"),
            "hard_light" | "hardlight" => Some("hardLight"),
            "soft_light" | "softlight" => Some("softLight"),
            _ => None,
        };
        if let Some(canon) = canonical {
            if blend != canon {
                set_attr(node, "blending", canon);
                report.normalized_blends += 1;
            }
        }
    }
    for child in &mut node.children {
        migrate_node_recursive(child, report);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_legacy_effect_ids_and_blend_names() {
        let xml = r##"<scene title="Old" width="1080" height="1920" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="S" startTime="0" endTime="1000" blending="hard_light">
    <effect id="com.alightcreative.effects.gaussianblur" />
  </shape>
</scene>"##;
        let mut scene = Scene::parse(xml).unwrap();
        let rep = migrate_scene(&mut scene);
        assert_eq!(rep.remapped_effects, 1);
        assert_eq!(rep.normalized_blends, 1);
        assert_eq!(scene.node.get("schemaVersion"), Some("6"));
    }
}
