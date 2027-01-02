//! SVG vector importer converting `<svg>` documents into [`Scene`] layers.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/model/SvgImport.kt`.

use crate::color::parse_color;
use crate::scene::Scene;

/// Maximum number of layers imported from one SVG file (guards against zip-bomb/DoS SVGs).
pub const MAX_SVG_LAYERS: usize = 512;

/// Summary report returned alongside the imported [`Scene`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SvgImportReport {
    pub layers_created: usize,
    pub skipped_elements: usize,
    pub truncated: bool,
}

/// Result of importing an SVG string.
#[derive(Debug, Clone)]
pub struct SvgImportResult {
    pub scene: Scene,
    pub report: SvgImportReport,
}

/// Parse an SVG document string into an [`am_core::Scene`].
pub fn import_svg(
    title: &str,
    svg_xml: &str,
    duration_ms: u32,
    fps: u32,
) -> Result<SvgImportResult, String> {
    let doc = roxmltree::Document::parse(svg_xml).map_err(|e| format!("SVG XML parse: {e}"))?;
    let root = doc.root_element();
    if !root.has_tag_name("svg") {
        return Err("root element is not <svg>".to_string());
    }

    let (width, height) = parse_svg_dimensions(&root);
    let mut scene = Scene::new(
        title,
        width,
        height,
        fps.max(1),
        duration_ms.max(1),
        0x0000_0000,
    );

    let mut report = SvgImportReport {
        layers_created: 0,
        skipped_elements: 0,
        truncated: false,
    };

    for node in doc.descendants() {
        if !node.is_element() || node.has_tag_name("svg") || node.has_tag_name("defs") {
            continue;
        }
        if report.layers_created >= MAX_SVG_LAYERS {
            report.truncated = true;
            break;
        }
        let fill = parse_svg_paint(node.attribute("fill")).unwrap_or(0xFFFF_FFFF);
        let label = node.attribute("id").unwrap_or(node.tag_name().name());
        match node.tag_name().name() {
            "rect" => {
                let x = parse_len(node.attribute("x")).unwrap_or(0.0);
                let y = parse_len(node.attribute("y")).unwrap_or(0.0);
                let w = parse_len(node.attribute("width")).unwrap_or(100.0).max(1.0);
                let h = parse_len(node.attribute("height"))
                    .unwrap_or(100.0)
                    .max(1.0);
                let rx = parse_len(node.attribute("rx")).unwrap_or(0.0);
                let id = scene.add_shape(label, [w, h], [x + w * 0.5, y + h * 0.5, 0.0], fill);
                if rx > 0.0 {
                    let _ = scene.set_layer_attr(id, "s", Some(".roundrect"));
                }
                report.layers_created += 1;
            }
            "circle" => {
                let cx = parse_len(node.attribute("cx")).unwrap_or(width as f32 * 0.5);
                let cy = parse_len(node.attribute("cy")).unwrap_or(height as f32 * 0.5);
                let r = parse_len(node.attribute("r")).unwrap_or(50.0).max(1.0);
                let id = scene.add_shape(label, [r * 2.0, r * 2.0], [cx, cy, 0.0], fill);
                let _ = scene.set_layer_attr(id, "s", Some(".circle"));
                report.layers_created += 1;
            }
            "ellipse" => {
                let cx = parse_len(node.attribute("cx")).unwrap_or(width as f32 * 0.5);
                let cy = parse_len(node.attribute("cy")).unwrap_or(height as f32 * 0.5);
                let rx = parse_len(node.attribute("rx")).unwrap_or(60.0).max(1.0);
                let ry = parse_len(node.attribute("ry")).unwrap_or(40.0).max(1.0);
                let id = scene.add_shape(label, [rx * 2.0, ry * 2.0], [cx, cy, 0.0], fill);
                let _ = scene.set_layer_attr(id, "s", Some(".circle"));
                report.layers_created += 1;
            }
            "polygon" | "polyline" => {
                let pts = parse_points(node.attribute("points").unwrap_or(""));
                if let Some((cx, cy, w, h)) = points_bounds(&pts) {
                    let id = scene.add_shape(label, [w.max(1.0), h.max(1.0)], [cx, cy, 0.0], fill);
                    let _ = scene.set_layer_attr(id, "s", Some(".rect"));
                    report.layers_created += 1;
                } else {
                    report.skipped_elements += 1;
                }
            }
            "path" => {
                if let Some(d) = node.attribute("d").filter(|s| !s.trim().is_empty()) {
                    let id = scene.add_shape(
                        label,
                        [width as f32 * 0.5, height as f32 * 0.5],
                        [width as f32 * 0.5, height as f32 * 0.5, 0.0],
                        fill,
                    );
                    let _ = scene.set_layer_attr(id, "d", Some(d));
                    report.layers_created += 1;
                } else {
                    report.skipped_elements += 1;
                }
            }
            _ => {
                report.skipped_elements += 1;
            }
        }
    }

    Ok(SvgImportResult { scene, report })
}

fn parse_svg_dimensions(root: &roxmltree::Node<'_, '_>) -> (u32, u32) {
    if let Some(vb) = root.attribute("viewBox") {
        let nums: Vec<f32> = vb
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse::<f32>().ok())
            .filter(|v| v.is_finite())
            .collect();
        if nums.len() == 4 && nums[2] > 0.0 && nums[3] > 0.0 {
            return (
                nums[2].round().clamp(1.0, 8192.0) as u32,
                nums[3].round().clamp(1.0, 8192.0) as u32,
            );
        }
    }
    let w = parse_len(root.attribute("width"))
        .map(|v| v.round().clamp(1.0, 8192.0) as u32)
        .unwrap_or(1080);
    let h = parse_len(root.attribute("height"))
        .map(|v| v.round().clamp(1.0, 8192.0) as u32)
        .unwrap_or(1080);
    (w, h)
}

fn parse_len(raw: Option<&str>) -> Option<f32> {
    let s = raw?.trim();
    let stripped = s.trim_end_matches("px").trim_end_matches("pt").trim();
    let v = stripped.parse::<f32>().ok()?;
    v.is_finite().then_some(v)
}

fn parse_svg_paint(raw: Option<&str>) -> Option<u32> {
    let s = raw?.trim();
    if s.eq_ignore_ascii_case("none") {
        return Some(0x0000_0000);
    }
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() == 3 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            let mut expanded = String::with_capacity(7);
            expanded.push('#');
            for b in hex.bytes() {
                expanded.push(b as char);
                expanded.push(b as char);
            }
            return parse_color(&expanded);
        }
        return parse_color(s);
    }
    match s.to_ascii_lowercase().as_str() {
        "black" => Some(0xFF00_0000),
        "white" => Some(0xFFFF_FFFF),
        "red" => Some(0xFFFF_0000),
        "green" => Some(0xFF00_8000),
        "blue" => Some(0xFF00_00FF),
        "yellow" => Some(0xFFFF_FF00),
        _ => None,
    }
}

fn parse_points(raw: &str) -> Vec<(f32, f32)> {
    let nums: Vec<f32> = raw
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<f32>().ok())
        .filter(|v| v.is_finite())
        .collect();
    nums.chunks_exact(2).map(|c| (c[0], c[1])).collect()
}

fn points_bounds(pts: &[(f32, f32)]) -> Option<(f32, f32, f32, f32)> {
    let first = pts.first()?;
    let (mut min_x, mut max_x) = (first.0, first.0);
    let (mut min_y, mut max_y) = (first.1, first.1);
    for &(x, y) in &pts[1..] {
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    Some((
        (min_x + max_x) * 0.5,
        (min_y + max_y) * 0.5,
        (max_x - min_x).max(0.0),
        (max_y - min_y).max(0.0),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_basic_svg_shapes() {
        let svg = r##"<svg viewBox="0 0 800 600" xmlns="http://www.w3.org/2000/svg">
          <rect id="bg" x="0" y="0" width="800" height="600" fill="#123"/>
          <circle id="dot" cx="400" cy="300" r="50" fill="red"/>
          <polygon id="tri" points="0,0 100,0 50,100" fill="#ff8f66"/>
          <path id="p" d="M0,0 L10,10" fill="none"/>
        </svg>"##;
        let res = import_svg("Logo", svg, 2000, 30).unwrap();
        assert_eq!(res.scene.width(), 800);
        assert_eq!(res.scene.height(), 600);
        assert_eq!(res.report.layers_created, 4);
        assert!(!res.report.truncated);
    }

    #[test]
    fn rejects_non_svg_root() {
        assert!(import_svg("Bad", "<div/>", 1000, 30).is_err());
    }
}
