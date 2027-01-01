//! After Effects JSON export importer.

use am_core::Scene;
use serde::{Deserialize, Serialize};

/// Minimal layer exported from After Effects via JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AeLayer {
    pub name: String,
    pub width: f32,
    pub height: f32,
    pub x: f32,
    pub y: f32,
}

/// Minimal After Effects composition export.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AeProjectJson {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub duration_ms: u32,
    pub layers: Vec<AeLayer>,
}

/// Parse an After Effects JSON export and convert it to an [`am_core::Scene`].
pub fn import_ae_json(json: &str) -> Result<Scene, String> {
    let proj: AeProjectJson = serde_json::from_str(json).map_err(|e| format!("AE JSON: {e}"))?;
    let mut scene = Scene::new(
        &proj.name,
        proj.width.max(1),
        proj.height.max(1),
        proj.fps.max(1),
        proj.duration_ms.max(1),
        0xff00_0000,
    );
    for layer in &proj.layers {
        scene.add_shape(
            &layer.name,
            [layer.width.max(1.0), layer.height.max(1.0)],
            [layer.x, layer.y, 0.0],
            0xff3ddc97,
        );
    }
    Ok(scene)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ae_json_imports_into_scene() {
        let json = r#"{
            "name": "Comp1",
            "width": 1280,
            "height": 720,
            "fps": 60,
            "duration_ms": 3000,
            "layers": [{"name": "BG", "width": 1280, "height": 720, "x": 640, "y": 360}]
        }"#;
        let scene = import_ae_json(json).unwrap();
        assert_eq!(scene.title(), "Comp1");
        assert_eq!(scene.width(), 1280);
        assert_eq!(scene.layer_nodes().len(), 1);
    }
}
