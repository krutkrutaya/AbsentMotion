//! Clean SVG vector document exporter with XML escaping, gradients, and groups.

use crate::color::argb_channels;
use crate::gradient::{Gradient, GradientKind};
use crate::path2d::Point2;

#[derive(Debug, Clone, Default)]
pub struct SvgBuilder {
    width: f32,
    height: f32,
    defs: Vec<String>,
    body: Vec<String>,
}

impl SvgBuilder {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width: width.max(1.0),
            height: height.max(1.0),
            defs: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn add_gradient(&mut self, id: &str, grad: &Gradient) {
        let mut stops_xml = String::new();
        for s in &grad.stops {
            let (a, r, g, b) = argb_channels(s.argb);
            let opacity = a as f32 / 255.0;
            stops_xml.push_str(&format!(
                "<stop offset=\"{:.1}%\" stop-color=\"#{:02x}{:02x}{:02x}\" stop-opacity=\"{:.3}\" />",
                s.pos * 100.0,
                r,
                g,
                b,
                opacity
            ));
        }
        let esc_id = xml_escape(id);
        match grad.kind {
            GradientKind::Radial => {
                let r = ((grad.end[0] - grad.start[0]).powi(2)
                    + (grad.end[1] - grad.start[1]).powi(2))
                .sqrt()
                .max(0.01);
                self.defs.push(format!(
                    "<radialGradient id=\"{esc_id}\" cx=\"{:.3}\" cy=\"{:.3}\" r=\"{r:.3}\">{stops_xml}</radialGradient>",
                    grad.start[0], grad.start[1]
                ));
            }
            GradientKind::Linear | GradientKind::Sweep => {
                self.defs.push(format!(
                    "<linearGradient id=\"{esc_id}\" x1=\"{:.3}\" y1=\"{:.3}\" x2=\"{:.3}\" y2=\"{:.3}\">{stops_xml}</linearGradient>",
                    grad.start[0], grad.start[1], grad.end[0], grad.end[1]
                ));
            }
        }
    }

    pub fn add_rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        rx: f32,
        fill: &str,
        stroke: Option<(&str, f32)>,
    ) {
        let stroke_attr = match stroke {
            Some((col, sw)) => format!(" stroke=\"{}\" stroke-width=\"{sw:.2}\"", xml_escape(col)),
            None => String::new(),
        };
        self.body.push(format!(
            "<rect x=\"{x:.2}\" y=\"{y:.2}\" width=\"{w:.2}\" height=\"{h:.2}\" rx=\"{rx:.2}\" fill=\"{}\"{stroke_attr} />",
            xml_escape(fill)
        ));
    }

    pub fn add_circle(&mut self, cx: f32, cy: f32, r: f32, fill: &str) {
        self.body.push(format!(
            "<circle cx=\"{cx:.2}\" cy=\"{cy:.2}\" r=\"{:.2}\" fill=\"{}\" />",
            r.max(0.0),
            xml_escape(fill)
        ));
    }

    pub fn add_polyline(
        &mut self,
        points: &[Point2],
        closed: bool,
        fill: &str,
        stroke: &str,
        sw: f32,
    ) {
        if points.len() < 2 {
            return;
        }
        let mut d = format!("M {:.2} {:.2}", points[0].x, points[0].y);
        for p in points.iter().skip(1) {
            d.push_str(&format!(" L {:.2} {:.2}", p.x, p.y));
        }
        if closed {
            d.push_str(" Z");
        }
        self.body.push(format!(
            "<path d=\"{d}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{sw:.2}\" />",
            xml_escape(fill),
            xml_escape(stroke)
        ));
    }

    pub fn add_text(&mut self, x: f32, y: f32, content: &str, font_size: f32, fill: &str) {
        self.body.push(format!(
            "<text x=\"{x:.2}\" y=\"{y:.2}\" font-size=\"{font_size:.1}\" fill=\"{}\">{}</text>",
            xml_escape(fill),
            xml_escape(content)
        ));
    }

    pub fn finish(&self) -> String {
        let mut out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.0}\" height=\"{:.0}\" viewBox=\"0 0 {:.2} {:.2}\">\n",
            self.width, self.height, self.width, self.height
        );
        if !self.defs.is_empty() {
            out.push_str("  <defs>\n");
            for d in &self.defs {
                out.push_str("    ");
                out.push_str(d);
                out.push('\n');
            }
            out.push_str("  </defs>\n");
        }
        for el in &self.body {
            out.push_str("  ");
            out.push_str(el);
            out.push('\n');
        }
        out.push_str("</svg>\n");
        out
    }
}

pub fn argb_to_svg_rgb(argb: u32) -> String {
    let (_, r, g, b) = argb_channels(argb);
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_svg_with_escaped_text() {
        let mut svg = SvgBuilder::new(200.0, 100.0);
        svg.add_rect(0.0, 0.0, 200.0, 100.0, 8.0, "#112233", None);
        svg.add_text(10.0, 50.0, "A < B & \"C\"", 24.0, "#ffffff");
        let xml = svg.finish();
        assert!(xml.contains("<svg "));
        assert!(xml.contains("A &lt; B &amp; &quot;C&quot;"));
        assert!(xml.contains("</svg>"));
    }
}
