//! Fluent AbsentMotion XML writer for scenes, layers, transforms, keyframes, and effects.

use crate::color::format_color;
use crate::svg_writer::xml_escape;

#[derive(Debug, Clone)]
pub struct SceneXmlBuilder {
    title: String,
    width: u32,
    height: u32,
    fps: u32,
    total_time_ms: u32,
    bg_argb: u32,
    layers: Vec<String>,
}

impl SceneXmlBuilder {
    pub fn new(
        title: impl Into<String>,
        width: u32,
        height: u32,
        fps: u32,
        total_time_ms: u32,
    ) -> Self {
        Self {
            title: title.into(),
            width: width.max(16),
            height: height.max(16),
            fps: fps.clamp(1, 240),
            total_time_ms: total_time_ms.max(1),
            bg_argb: 0xFF00_0000,
            layers: Vec::new(),
        }
    }

    pub fn with_bg(mut self, argb: u32) -> Self {
        self.bg_argb = argb;
        self
    }

    pub fn add_rect_layer(
        &mut self,
        id: i64,
        label: &str,
        start_ms: u32,
        end_ms: u32,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        fill_argb: u32,
    ) {
        self.layers.push(format!(
            "  <shape id=\"{id}\" label=\"{}\" startTime=\"{start_ms}\" endTime=\"{end_ms}\" fillType=\"color\" s=\".rect\">\n    <transform><location value=\"{x:.1},{y:.1},0\" /></transform>\n    <fillColor value=\"{}\" />\n    <property name=\"size\" type=\"vec2\" value=\"{w:.1},{h:.1}\" />\n  </shape>",
            xml_escape(label),
            format_color(fill_argb)
        ));
    }

    pub fn add_text_layer(
        &mut self,
        id: i64,
        label: &str,
        content: &str,
        start_ms: u32,
        end_ms: u32,
        x: f32,
        y: f32,
        font_size: f32,
        fill_argb: u32,
    ) {
        self.layers.push(format!(
            "  <text id=\"{id}\" label=\"{}\" startTime=\"{start_ms}\" endTime=\"{end_ms}\" fillType=\"color\" size=\"{font_size:.1}\" align=\"center\">\n    <transform><location value=\"{x:.1},{y:.1},0\" /></transform>\n    <fillColor value=\"{}\" />\n    <content>{}</content>\n  </text>",
            xml_escape(label),
            format_color(fill_argb),
            xml_escape(content)
        ));
    }

    pub fn build(&self) -> String {
        let mut out = format!(
            "<?xml version='1.0' encoding='UTF-8' ?>\n<scene title=\"{}\" width=\"{}\" height=\"{}\" bgcolor=\"{}\" totalTime=\"{}\" fps=\"{}\">\n",
            xml_escape(&self.title),
            self.width,
            self.height,
            format_color(self.bg_argb),
            self.total_time_ms,
            self.fps
        );
        for layer in &self.layers {
            out.push_str(layer);
            out.push('\n');
        }
        out.push_str("</scene>\n");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_xml_parses_cleanly_as_scene() {
        let mut b = SceneXmlBuilder::new("Generated", 1080, 1920, 60, 3000);
        b.add_rect_layer(
            1,
            "BG Box",
            0,
            3000,
            540.0,
            960.0,
            400.0,
            200.0,
            0xFFFF_8F66,
        );
        b.add_text_layer(
            2,
            "Title",
            "Hello & Go",
            0,
            2000,
            540.0,
            960.0,
            64.0,
            0xFFFF_FFFF,
        );
        let xml = b.build();
        let scene = crate::scene::Scene::parse(&xml).unwrap();
        assert_eq!(scene.width(), 1080);
        assert_eq!(scene.height(), 1920);
        assert_eq!(scene.layers_at(0).len(), 2);
    }
}
