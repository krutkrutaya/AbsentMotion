use crate::effects::EffectCatalog;
use crate::scene::{Scene, LAYER_TAGS};
use crate::xml::XmlNode;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

pub const NATIVE_AMVER: &str = "1002592";

#[derive(Clone, Debug)]
pub struct AlightImport {
    pub scene: Scene,
    pub mapped_effects: usize,
    pub unknown_effects: Vec<String>,
    pub added_media: usize,
    pub missing_media: Vec<String>,
}

impl AlightImport {
    pub fn summary(&self) -> Value {
        json!({
            "title": self.scene.title(),
            "width": self.scene.width(),
            "height": self.scene.height(),
            "fps": self.scene.fps(),
            "totalTime": self.scene.total_time(),
            "layers": self.scene.layer_nodes().len(),
            "mappedEffects": self.mapped_effects,
            "unknownEffects": self.unknown_effects,
            "addedMedia": self.added_media,
            "missingMedia": self.missing_media,
        })
    }
}

fn canonical_effect_id(id: &str, catalog: Option<&EffectCatalog>) -> (String, bool) {
    let stripped = id.strip_prefix("absent.").unwrap_or(id);
    let alias = match stripped {
        "brightness" => "brightnesscontrast",
        "contrast" => "brightnesscontrast",
        "saturation" => "saturationvibrance",
        "smoothglow" => "glow",
        other => other,
    };
    let unknown = match catalog {
        Some(catalog) => catalog.find(alias).is_none(),
        None => false,
    };
    (format!("absent.{alias}"), !unknown)
}

fn normalize_effects(
    node: &mut XmlNode,
    catalog: Option<&EffectCatalog>,
    mapped: &mut usize,
    unknown: &mut Vec<String>,
) {
    if node.name == "effect" {
        if let Some(id) = node.get("id").map(str::to_string) {
            let (canonical, known) = canonical_effect_id(&id, catalog);
            if known {
                *mapped += 1;
                let updated = node.with("id", Some(&canonical));
                *node = updated;
            } else if !unknown.contains(&id) {
                unknown.push(id);
            }
        }
    }
    for child in &mut node.children {
        normalize_effects(child, catalog, mapped, unknown);
    }
}

fn media_exists(base_dir: Option<&Path>, uri: &str) -> bool {
    let Some(base) = base_dir else { return true };
    let clean = uri.strip_prefix("file://").unwrap_or(uri);
    let path = PathBuf::from(clean);
    let full = if path.is_absolute() {
        path
    } else {
        base.join(path)
    };
    full.is_file()
}

fn normalize_layout(
    root: &mut XmlNode,
    base_dir: Option<&Path>,
    added_media: &mut usize,
    missing_media: &mut Vec<String>,
) {
    let width = root
        .get("width")
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(1080);
    let height = root
        .get("height")
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(1920);
    let mut attrs: Vec<(String, String)> = root
        .attrs
        .iter()
        .filter(|(k, _)| k != "am" && k != "amplatform" && k != "amver")
        .cloned()
        .collect();
    attrs.push(("am".to_string(), "app.absentmotion".to_string()));
    attrs.push(("amplatform".to_string(), "rust".to_string()));
    attrs.push(("amver".to_string(), NATIVE_AMVER.to_string()));
    if !root.attrs.iter().any(|(k, _)| k == "exportWidth") {
        attrs.push(("exportWidth".to_string(), width.to_string()));
    }
    if !root.attrs.iter().any(|(k, _)| k == "exportHeight") {
        attrs.push(("exportHeight".to_string(), height.to_string()));
    }
    if !root.attrs.iter().any(|(k, _)| k == "bgcolor") {
        attrs.push(("bgcolor".to_string(), "#ff000000".to_string()));
    }
    root.attrs = attrs;

    let mut existing_media: HashSet<String> = root
        .children
        .iter()
        .filter(|c| c.name == "media")
        .filter_map(|c| c.get("uri").map(str::to_string))
        .collect();
    let mut used_ids: HashSet<i64> = HashSet::new();
    let mut next_id = root
        .children
        .iter()
        .filter_map(|c| c.get("id").and_then(|v| v.parse::<i64>().ok()))
        .max()
        .unwrap_or(1000)
        + 1;

    let mut new_media: Vec<XmlNode> = Vec::new();
    let mut layer_uris: Vec<String> = Vec::new();
    for child in &mut root.children {
        if !LAYER_TAGS.contains(&child.name.as_str()) {
            continue;
        }
        let id = child.get("id").and_then(|v| v.parse::<i64>().ok());
        let unique = match id {
            Some(id) if id > 0 && !used_ids.contains(&id) => id,
            _ => {
                let id = next_id;
                next_id += 1;
                id
            }
        };
        used_ids.insert(unique);
        if child.get("id").and_then(|v| v.parse::<i64>().ok()) != Some(unique) {
            let updated = child.with("id", Some(&unique.to_string()));
            *child = updated;
        }
        for attr in ["fillImage", "fillVideo", "src"] {
            if let Some(uri) = child.get(attr).map(str::to_string) {
                layer_uris.push(uri);
            }
        }
    }
    for uri in layer_uris {
        if existing_media.insert(uri.clone()) {
            let filename = uri.rsplit('/').next().unwrap_or(&uri).to_string();
            new_media.push(
                XmlNode::new("media")
                    .with_attrs([("uri", uri.clone()), ("filename", filename)])
                    .with("missing", None),
            );
            *added_media += 1;
        }
        if !media_exists(base_dir, &uri) {
            if !missing_media.contains(&uri) {
                missing_media.push(uri.clone());
            }
            if let Some(media) = new_media
                .iter_mut()
                .find(|m| m.get("uri") == Some(uri.as_str()))
            {
                *media = media.with("missing", Some("true"));
            }
            if let Some(media) = root
                .children
                .iter_mut()
                .find(|m| m.name == "media" && m.get("uri") == Some(uri.as_str()))
            {
                let updated = media.with("missing", Some("true"));
                *media = updated;
            }
        }
    }
    if !new_media.is_empty() {
        let insert_at = root
            .children
            .iter()
            .position(|c| c.name == "bookmark" || LAYER_TAGS.contains(&c.name.as_str()))
            .unwrap_or(root.children.len());
        for (offset, media) in new_media.into_iter().enumerate() {
            root.children.insert(insert_at + offset, media);
        }
    }
}

pub fn import_alight_xml(
    xml: &str,
    catalog: Option<&EffectCatalog>,
    base_dir: Option<&Path>,
) -> Result<AlightImport, String> {
    let mut node = XmlNode::parse(xml)?;
    if node.name != "scene" {
        return Err(format!("expected <scene>, found <{}>", node.name));
    }
    let mut added_media = 0usize;
    let mut missing_media = Vec::new();
    normalize_layout(&mut node, base_dir, &mut added_media, &mut missing_media);
    let mut mapped_effects = 0usize;
    let mut unknown_effects = Vec::new();
    normalize_effects(
        &mut node,
        catalog,
        &mut mapped_effects,
        &mut unknown_effects,
    );
    let scene = Scene { node };
    Ok(AlightImport {
        scene,
        mapped_effects,
        unknown_effects,
        added_media,
        missing_media,
    })
}

pub fn import_alight_bytes(
    bytes: &[u8],
    catalog: Option<&EffectCatalog>,
    base_dir: Option<&Path>,
) -> Result<AlightImport, String> {
    if bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"PK\x05\x06") {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
            .map_err(|e| format!("cannot open project archive: {e}"))?;
        let mut xml_text = None;
        for index in 0..archive.len() {
            let mut entry = archive
                .by_index(index)
                .map_err(|e| format!("cannot read archive entry: {e}"))?;
            let name = entry.name().to_string();
            if name.ends_with(".xml") || name.ends_with(".abmproj") {
                let mut text = String::new();
                entry
                    .read_to_string(&mut text)
                    .map_err(|e| format!("cannot read {name}: {e}"))?;
                if text.contains("<scene") {
                    xml_text = Some(text);
                    break;
                }
            }
        }
        let xml = xml_text.ok_or_else(|| "archive contains no scene xml".to_string())?;
        import_alight_xml(&xml, catalog, base_dir)
    } else {
        let text = std::str::from_utf8(bytes).map_err(|e| format!("project is not utf-8: {e}"))?;
        import_alight_xml(text, catalog, base_dir)
    }
}

pub fn import_alight_file(
    path: &Path,
    catalog: Option<&EffectCatalog>,
    base_dir: Option<&Path>,
) -> Result<AlightImport, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    import_alight_bytes(&bytes, catalog, base_dir)
}

pub fn export_alight_xml(scene: &Scene) -> String {
    let mut node = scene.node.clone();
    // Set Alight Motion identifiers
    node.attrs = node
        .attrs
        .into_iter()
        .filter(|(k, _)| !matches!(k.as_str(), "am" | "amplatform" | "amver"))
        .collect();
    node.attrs.push((
        "am".to_string(),
        "com.alightcreative.motion/5.0.273.1028425".to_string(),
    ));
    node.attrs
        .push(("amplatform".to_string(), "android".to_string()));
    node.attrs
        .push(("amver".to_string(), "1028425".to_string()));
    // Ensure export dimensions exist
    if !node.attrs.iter().any(|(k, _)| k == "exportWidth") {
        node.attrs.push((
            "exportWidth".to_string(),
            node.get("width").unwrap_or("1080").to_string(),
        ));
    }
    if !node.attrs.iter().any(|(k, _)| k == "exportHeight") {
        node.attrs.push((
            "exportHeight".to_string(),
            node.get("height").unwrap_or("1920").to_string(),
        ));
    }
    // Optionally strip "absent." prefix from effect ids for Alight-native format?
    // Keep as-is for internal compatibility (fixtures use "absent.*")
    node.to_xml()
}

pub fn export_alight_zip(scene: &Scene) -> Result<Vec<u8>, String> {
    let xml = export_alight_xml(scene);
    let mut buffer = Vec::new();
    {
        let mut writer = zip::ZipWriter::new(Cursor::new(&mut buffer));
        let options =
            zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        writer
            .start_file("project.xml", options)
            .map_err(|e| format!("cannot start zip entry: {e}"))?;
        std::io::Write::write_all(&mut writer, xml.as_bytes())
            .map_err(|e| format!("cannot write zip entry: {e}"))?;
        writer
            .finish()
            .map_err(|e| format!("cannot finish zip: {e}"))?;
    }
    Ok(buffer)
}

pub fn export_alight_file(scene: &Scene, path: &Path) -> Result<(), String> {
    let is_zip = path
        .extension()
        .map(|e| e.to_string_lossy().eq_ignore_ascii_case("zip"))
        .unwrap_or(false);
    let bytes = if is_zip {
        export_alight_zip(scene)?
    } else {
        export_alight_xml(scene).into_bytes()
    };
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
    }
    std::fs::write(path, bytes).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn catalog() -> EffectCatalog {
        EffectCatalog::load_dir(&base().join("assets/effects")).unwrap()
    }

    #[test]
    fn exports_alight_zip_and_reimports() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Zipped export" width="320" height="240" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <property name="size" type="vec2" value="40,40" />
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let zip_bytes = export_alight_zip(&scene).unwrap();
        assert!(zip_bytes.starts_with(b"PK\x03\x04"));
        let imported = import_alight_bytes(&zip_bytes, None, None).unwrap();
        assert_eq!(imported.scene.title(), "Zipped export");
        assert_eq!(imported.scene.layers_at(0).len(), 1);
        // Also check that export_alight_file writes a zip for .zip extensions.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("project.zip");
        export_alight_file(&scene, &path).unwrap();
        let written = std::fs::read(&path).unwrap();
        assert!(written.starts_with(b"PK\x03\x04"));
    }

    #[test]
    fn imports_the_sample_alight_scenes() {
        let catalog = catalog();
        for name in [
            "testdata/alight/move-transform.xml",
            "testdata/alight/effects-fixture.xml",
        ] {
            let path = base().join(name);
            let imported = import_alight_file(&path, Some(&catalog), Some(&base())).unwrap();
            assert!(
                imported.scene.layer_nodes().len() >= 1,
                "{name} has too few layers"
            );
            assert!(imported.scene.width() > 0 && imported.scene.height() > 0);
            assert_eq!(imported.scene.node.get("am"), Some("app.absentmotion"));
            assert_eq!(imported.scene.node.get("amplatform"), Some("rust"));
            assert_eq!(imported.scene.node.get("amver"), Some(NATIVE_AMVER));
            assert!(imported.scene.node.get("exportWidth").is_some());
        }
        let effects = import_alight_file(
            &base().join("testdata/alight/effects-fixture.xml"),
            Some(&catalog),
            Some(&base()),
        )
        .unwrap();
        assert!(
            effects.mapped_effects >= 2,
            "mapped effects report: {effects:?}"
        );
    }

    #[test]
    fn remaps_known_effects_and_reports_unknown_ones() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Alight" width="200" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="100,50,0" /></transform>
    <property name="size" type="vec2" value="50,50" />
    <effect id="absent.softglow"><property name="blur" value="20" /></effect>
    <effect id="absent.brightness"><property name="brightness" value="0.2" /></effect>
    <effect id="absent.neverheard"><property name="x" value="1" /></effect>
    <effect id="absent.blur"><property name="strength" value="10" /></effect>
  </shape>
</scene>
"##;
        let catalog = catalog();
        let imported = import_alight_xml(xml, Some(&catalog), None).unwrap();
        assert_eq!(imported.mapped_effects, 3);
        assert_eq!(
            imported.unknown_effects,
            vec!["absent.neverheard".to_string()]
        );
        let text = imported.scene.to_xml();
        assert!(text.contains("id=\"absent.softglow\""));
        assert!(text.contains("id=\"absent.brightnesscontrast\""));
        assert!(text.contains("id=\"absent.blur\""));
    }

    #[test]
    fn adds_missing_media_and_marks_unavailable_files() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("clip.png"), b"png").unwrap();
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Media" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="media" mediaFillMode="fill" s=".rect" fillImage="clip.png">
    <property name="size" type="vec2" value="50,50" />
  </shape>
  <shape id="2" startTime="0" endTime="1000" fillType="media" mediaFillMode="fill" s=".rect" fillImage="missing.png">
    <property name="size" type="vec2" value="50,50" />
  </shape>
</scene>
"##;
        let imported = import_alight_xml(xml, None, Some(dir.path())).unwrap();
        assert_eq!(imported.added_media, 2);
        assert_eq!(imported.missing_media, vec!["missing.png".to_string()]);
        let media: Vec<&XmlNode> = imported.scene.node.children_named("media").collect();
        assert_eq!(media.len(), 2);
        let missing = media
            .iter()
            .find(|m| m.get("uri") == Some("missing.png"))
            .unwrap();
        assert_eq!(missing.get("missing"), Some("true"));
        let present = media
            .iter()
            .find(|m| m.get("uri") == Some("clip.png"))
            .unwrap();
        assert_eq!(present.get("missing"), None);
        assert_eq!(imported.scene.layers_at(0).len(), 2);
    }

    #[test]
    fn imports_scene_xml_from_a_zip_archive() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Zipped" width="64" height="64" totalTime="500" fps="30">
  <shape id="7" startTime="0" endTime="500" fillType="color" s=".rect">
    <transform><location value="32,32,0" /></transform>
    <property name="size" type="vec2" value="20,20" />
  </shape>
</scene>
"##;
        let mut buffer = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(Cursor::new(&mut buffer));
            writer
                .start_file("project.xml", zip::write::FileOptions::default())
                .unwrap();
            std::io::Write::write_all(&mut writer, xml.as_bytes()).unwrap();
            writer.finish().unwrap();
        }
        assert!(buffer.starts_with(b"PK\x03\x04"));
        let imported = import_alight_bytes(&buffer, None, None).unwrap();
        assert_eq!(imported.scene.title(), "Zipped");
        assert_eq!(imported.scene.layer_nodes().len(), 1);
    }

    #[test]
    fn assigns_ids_to_layers_without_ids() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Ids" width="100" height="100" totalTime="1000" fps="30">
  <shape startTime="0" endTime="1000" fillType="color" s=".rect"><property name="size" type="vec2" value="10,10" /></shape>
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect"><property name="size" type="vec2" value="10,10" /></shape>
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect"><property name="size" type="vec2" value="10,10" /></shape>
</scene>
"##;
        let imported = import_alight_xml(xml, None, None).unwrap();
        let ids: HashSet<i64> = imported.scene.layers_at(0).iter().map(|l| l.id()).collect();
        assert_eq!(ids.len(), 3);
    }

    #[test]
    fn exports_alight_scene_xml_and_round_trips() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Export" width="640" height="360" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="100,100,0" /></transform>
    <fillColor value="#ffff0000" />
    <property name="size" type="vec2" value="50,50" />
    <effect id="absent.blur"><property name="strength" value="20" /></effect>
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let exported = export_alight_xml(&scene);
        assert!(exported.contains("com.alightcreative.motion"), "{exported}");
        assert!(exported.contains("amplatform=\"android\""), "{exported}");
        assert!(exported.contains("amver=\"1028425\""), "{exported}");
        assert!(exported.contains("exportWidth=\"640\""), "{exported}");
        assert!(exported.contains("exportHeight=\"360\""), "{exported}");
        assert!(exported.contains("absent.blur"), "{exported}");
        // Re-import the exported XML and confirm it parses cleanly.
        let reimported = import_alight_xml(&exported, None, None).unwrap();
        assert_eq!(reimported.scene.title(), "Export");
        assert_eq!(reimported.scene.layers_at(0).len(), 1);
    }

    #[test]
    fn exports_alight_file_to_disk() {
        let dir = tempfile::tempdir().unwrap();
        let scene = Scene::new("File", 1280, 720, 60, 2000, 0xff112233);
        let path = dir.path().join("out.xml");
        export_alight_file(&scene, &path).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("<scene"), "{text}");
        assert!(text.contains("title=\"File\""), "{text}");
        assert!(text.contains("com.alightcreative.motion"), "{text}");
    }
}
