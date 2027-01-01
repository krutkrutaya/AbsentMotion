//! Adobe Animate / Flash `.fla` (ZIP + `DOMDocument.xml`) importer.

use am_core::Scene;
use std::io::Read;
use std::path::Path;
use zip::ZipArchive;

/// Minimal layer descriptor parsed from `DOMDocument.xml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlaLayer {
    pub name: String,
    pub frame_count: u32,
}

/// Parsed subset of a `.fla` document ready for conversion into [`Scene`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlaDocument {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub bg_color: u32,
    pub layers: Vec<FlaLayer>,
}

impl FlaDocument {
    /// Convert this document into an [`am_core::Scene`].
    pub fn into_scene(self) -> Scene {
        let max_frames = self
            .layers
            .iter()
            .map(|l| l.frame_count)
            .max()
            .unwrap_or(self.fps)
            .max(1);
        let duration_ms = ((max_frames as u64 * 1000) / self.fps.max(1) as u64) as u32;
        let mut scene = Scene::new(
            &self.title,
            self.width.max(1),
            self.height.max(1),
            self.fps.max(1),
            duration_ms.max(1),
            self.bg_color,
        );
        for (idx, layer) in self.layers.iter().enumerate() {
            let offset = (idx as f32) * 20.0;
            scene.add_shape(
                &layer.name,
                [self.width as f32 * 0.25, self.height as f32 * 0.25],
                [
                    self.width as f32 * 0.5 + offset,
                    self.height as f32 * 0.5 + offset,
                    0.0,
                ],
                0xff4e8cff,
            );
        }
        scene
    }
}

/// Parse a `DOMDocument.xml` string into a [`FlaDocument`].
pub fn parse_dom_document(title: &str, xml: &str) -> Result<FlaDocument, String> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| format!("DOMDocument XML: {e}"))?;
    let root = doc.root_element();
    let width = root
        .attribute("width")
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(1280);
    let height = root
        .attribute("height")
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(720);
    let fps = root
        .attribute("frameRate")
        .and_then(|v| v.parse::<f32>().ok())
        .map(|v| v.round().max(1.0) as u32)
        .unwrap_or(24);
    let bg_color = root
        .attribute("backgroundColor")
        .and_then(parse_hex_rgb)
        .unwrap_or(0xff000000);

    let mut layers = Vec::new();
    for node in doc.descendants().filter(|n| n.has_tag_name("DOMLayer")) {
        let name = node.attribute("name").unwrap_or("Layer").to_string();
        let frame_count = node
            .descendants()
            .filter(|n| n.has_tag_name("DOMFrame"))
            .map(|f| {
                let start = f
                    .attribute("index")
                    .and_then(|v| v.parse::<u32>().ok())
                    .unwrap_or(0);
                let dur = f
                    .attribute("duration")
                    .and_then(|v| v.parse::<u32>().ok())
                    .unwrap_or(1);
                start.saturating_add(dur)
            })
            .max()
            .unwrap_or(1);
        layers.push(FlaLayer { name, frame_count });
    }

    Ok(FlaDocument {
        title: title.to_string(),
        width,
        height,
        fps,
        bg_color,
        layers,
    })
}

/// Open a `.fla` archive from disk and parse its `DOMDocument.xml`.
pub fn parse_fla_archive(path: &Path) -> Result<FlaDocument, String> {
    let file =
        std::fs::File::open(path).map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    let mut zip = ZipArchive::new(file).map_err(|e| format!("invalid FLA zip: {e}"))?;
    let mut entry = zip
        .by_name("DOMDocument.xml")
        .map_err(|_| "FLA archive missing DOMDocument.xml".to_string())?;
    let mut xml = String::new();
    entry
        .read_to_string(&mut xml)
        .map_err(|e| format!("cannot read DOMDocument.xml: {e}"))?;
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imported FLA");
    parse_dom_document(title, &xml)
}

fn parse_hex_rgb(input: &str) -> Option<u32> {
    let hex = input.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let rgb = u32::from_str_radix(hex, 16).ok()?;
    Some(0xff00_0000 | rgb)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn parse_fla_zip_and_convert_scene() {
        let dir = tempfile::tempdir().unwrap();
        let fla_path = dir.path().join("intro.fla");
        let file = std::fs::File::create(&fla_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        zip.start_file("DOMDocument.xml", zip::write::FileOptions::default())
            .unwrap();
        zip.write_all(
            br##"<DOMDocument width="1920" height="1080" frameRate="30" backgroundColor="#112233">
              <timelines>
                <DOMTimeline name="Main">
                  <layers>
                    <DOMLayer name="Title">
                      <frames><DOMFrame index="0" duration="60"/></frames>
                    </DOMLayer>
                  </layers>
                </DOMTimeline>
              </timelines>
            </DOMDocument>"##,
        )
        .unwrap();
        zip.finish().unwrap();

        let doc = parse_fla_archive(&fla_path).unwrap();
        assert_eq!(doc.width, 1920);
        assert_eq!(doc.fps, 30);
        assert_eq!(doc.layers.len(), 1);

        let scene = doc.into_scene();
        assert_eq!(scene.total_time(), 2000);
        assert_eq!(scene.layer_nodes().len(), 1);
    }
}
