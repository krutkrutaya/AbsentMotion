use crate::FrameBuffer;
use am_core::{Layer, Scene};
use skia_safe::{
    canvas::SrcRectConstraint, surfaces, BlendMode, Color, Data, FilterMode, Image, MipmapMode,
    Paint, PaintStyle, Point, RRect, Rect, SamplingOptions, Shader, Surface, TileMode,
};
use std::path::Path;

#[derive(Clone, Debug)]
pub struct SkiaRenderOptions {
    pub base_dir: Option<std::path::PathBuf>,
    pub draw_text: bool,
    /// When set, only layers whose id is in this list are drawn (top-level).
    pub only_layers: Option<Vec<i64>>,
    /// Clear the surface with transparent instead of the scene background.
    pub transparent_bg: bool,
}

impl Default for SkiaRenderOptions {
    fn default() -> Self {
        Self {
            base_dir: None,
            draw_text: true,
            only_layers: None,
            transparent_bg: false,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct DrawStyle {
    opacity: Option<f32>,
    blend: Option<BlendMode>,
}

pub fn render_scene_skia(
    scene: &Scene,
    time_ms: i32,
    width: u32,
    height: u32,
) -> Result<FrameBuffer, String> {
    render_scene_skia_with_options(scene, time_ms, width, height, &SkiaRenderOptions::default())
}

pub fn render_scene_skia_with_base(
    scene: &Scene,
    time_ms: i32,
    width: u32,
    height: u32,
    base_dir: Option<&Path>,
) -> Result<FrameBuffer, String> {
    let options = SkiaRenderOptions {
        base_dir: base_dir.map(|p| p.to_path_buf()),
        ..SkiaRenderOptions::default()
    };
    render_scene_skia_with_options(scene, time_ms, width, height, &options)
}

fn surface_for(width: u32, height: u32) -> Result<Surface, String> {
    surfaces::raster_n32_premul((width.max(1) as i32, height.max(1) as i32))
        .ok_or_else(|| "cannot create skia raster surface".to_string())
}

pub fn render_scene_skia_with_options(
    scene: &Scene,
    time_ms: i32,
    width: u32,
    height: u32,
    options: &SkiaRenderOptions,
) -> Result<FrameBuffer, String> {
    let width = width.max(1);
    let height = height.max(1);
    let mut surface = surface_for(width, height)?;
    let canvas = surface.canvas();
    if options.transparent_bg {
        canvas.clear(Color::TRANSPARENT);
    } else {
        let bg = scene.bg_color();
        let (ba, br, bgc, bb) = am_core::color::argb_channels(bg);
        canvas.clear(Color::from_argb(ba, br, bgc, bb));
    }

    let scene_w = scene.width().max(1) as f32;
    let scene_h = scene.height().max(1) as f32;
    let fit = (width as f32 / scene_w).min(height as f32 / scene_h);
    let offset_x = (width as f32 - scene_w * fit) * 0.5;
    let offset_y = (height as f32 - scene_h * fit) * 0.5;
    canvas.save();
    canvas.translate((offset_x, offset_y));
    canvas.scale((fit, fit));

    let layers = scene.layers_at(time_ms);
    render_layers(canvas, &layers, time_ms, options, 0);
    canvas.restore();

    let image = surface.image_snapshot();
    let pixmap = image
        .peek_pixels()
        .ok_or_else(|| "cannot read skia pixels".to_string())?;
    let bytes = pixmap
        .bytes()
        .ok_or_else(|| "skia pixmap has no bytes".to_string())?;
    let mut rgba = vec![0u8; (width as usize) * (height as usize) * 4];
    let row_bytes = pixmap.row_bytes() as usize;
    for y in 0..height as usize {
        for x in 0..width as usize {
            let src = y * row_bytes + x * 4;
            let dst = (y * width as usize + x) * 4;
            if src + 4 <= bytes.len() && dst + 4 <= rgba.len() {
                rgba[dst] = bytes[src + 2];
                rgba[dst + 1] = bytes[src + 1];
                rgba[dst + 2] = bytes[src];
                rgba[dst + 3] = bytes[src + 3];
            }
        }
    }
    Ok(FrameBuffer {
        width,
        height,
        rgba,
    })
}

fn render_layers(
    canvas: &skia_safe::Canvas,
    layers: &[Layer],
    time_ms: i32,
    options: &SkiaRenderOptions,
    depth: usize,
) {
    let mut index = 0;
    while index < layers.len() {
        if depth == 0 {
            if let Some(only) = &options.only_layers {
                if !only.contains(&layers[index].id()) {
                    index += 1;
                    continue;
                }
            }
        }
        let mut end = index + 1;
        while end < layers.len() && layers[end].is_clipping_mask() {
            end += 1;
        }
        if depth == 0 {
            if let Some(only) = &options.only_layers {
                // Keep clipping-mask attachments with the base only if they are selected too;
                // otherwise keep the whole stack when the base is selected.
                if !only.contains(&layers[index].id()) {
                    index = end;
                    continue;
                }
            }
        }
        if end > index + 1 && !layers[index].is_clipping_mask() {
            draw_clipped_stack(canvas, layers, index, end, time_ms, options, depth);
        } else {
            draw_layer_index(
                canvas,
                layers,
                index,
                time_ms,
                options,
                depth,
                DrawStyle::default(),
            );
        }
        index = end;
    }
}

fn find_layer_index(layers: &[Layer], id: i64) -> Option<usize> {
    layers.iter().position(|layer| layer.id() == id)
}

fn ancestor_indices(layers: &[Layer], index: usize) -> Vec<usize> {
    let mut chain = Vec::new();
    let mut current = index;
    for _ in 0..16 {
        let Some(parent) = layers[current].parent_id() else {
            break;
        };
        let Some(parent_index) = find_layer_index(layers, parent) else {
            break;
        };
        if parent_index == current || chain.contains(&parent_index) {
            break;
        }
        chain.push(parent_index);
        current = parent_index;
    }
    chain.reverse();
    chain
}

fn effective_opacity(layers: &[Layer], index: usize) -> f32 {
    let mut opacity = layers[index].opacity().clamp(0.0, 1.0);
    for ancestor in ancestor_indices(layers, index) {
        opacity *= layers[ancestor].opacity().clamp(0.0, 1.0);
    }
    opacity.clamp(0.0, 1.0)
}

fn draw_layer_index(
    canvas: &skia_safe::Canvas,
    layers: &[Layer],
    index: usize,
    time_ms: i32,
    options: &SkiaRenderOptions,
    depth: usize,
    style: DrawStyle,
) {
    let layer = &layers[index];
    if layer.hidden() || !layer.active_at(time_ms) {
        return;
    }
    if matches!(layer.kind(), "audio" | "camera" | "light" | "nullobj") {
        return;
    }
    let ancestors = ancestor_indices(layers, index);
    for &ancestor in &ancestors {
        if layers[ancestor].hidden() || !layers[ancestor].active_at(time_ms) {
            return;
        }
    }
    canvas.save();
    for &ancestor in &ancestors {
        apply_layer_transform(canvas, &layers[ancestor]);
    }
    apply_layer_transform(canvas, layer);
    let opacity = style
        .opacity
        .unwrap_or_else(|| effective_opacity(layers, index));
    draw_layer_content(canvas, layer, options, time_ms, opacity, style.blend, depth);
    canvas.restore();
}

fn draw_clipped_stack(
    canvas: &skia_safe::Canvas,
    layers: &[Layer],
    start: usize,
    end: usize,
    time_ms: i32,
    options: &SkiaRenderOptions,
    depth: usize,
) {
    let base = &layers[start];
    if base.hidden() || !base.active_at(time_ms) {
        return;
    }
    let opacity = effective_opacity(layers, start);
    if opacity <= 0.0 {
        return;
    }
    let alpha = (opacity * 255.0).round().clamp(0.0, 255.0) as u32;
    canvas.save_layer_alpha(None::<Rect>, alpha);
    draw_layer_index(
        canvas,
        layers,
        start,
        time_ms,
        options,
        depth,
        DrawStyle {
            opacity: Some(1.0),
            blend: None,
        },
    );
    for mask_index in start + 1..end {
        draw_layer_index(
            canvas,
            layers,
            mask_index,
            time_ms,
            options,
            depth,
            DrawStyle {
                opacity: None,
                blend: Some(BlendMode::SrcATop),
            },
        );
    }
    canvas.restore();
}

fn apply_layer_transform(canvas: &skia_safe::Canvas, layer: &Layer) {
    let loc = layer.location();
    canvas.translate((loc[0], loc[1]));
    let rotation = layer.rotation();
    if rotation != 0.0 {
        canvas.rotate(rotation, None);
    }
    let skew = layer.skew();
    if skew[0] != 0.0 || skew[1] != 0.0 {
        canvas.skew((skew[0].tan(), skew[1].tan()));
    }
    let scale = layer.scale();
    canvas.scale((scale[0], scale[1]));
    let pivot = layer.pivot();
    if pivot[0] != 0.0 || pivot[1] != 0.0 {
        canvas.translate((-pivot[0], -pivot[1]));
    }
}

fn nested_time(layer: &Layer, inner: &Scene, time_ms: i32) -> Option<i32> {
    let local = time_ms - layer.start_time();
    if local < 0 {
        return None;
    }
    let total = inner.total_time() as i64;
    let local64 = local as i64;
    let retime = inner.node.get("retime").unwrap_or("off");
    let value = match retime {
        "loop" | "loop-stretch" => {
            let start = inner
                .node
                .get("retimeIn")
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(0)
                .clamp(0, total);
            let end = inner
                .node
                .get("retimeOut")
                .and_then(|v| v.parse::<i64>().ok())
                .filter(|v| *v > 0)
                .unwrap_or(total)
                .clamp(start, total);
            let span = (end - start).max(1);
            if local64 < start {
                local
            } else {
                (start + (local64 - start) % span) as i32
            }
        }
        "blank" => {
            if local64 < total {
                local
            } else {
                return None;
            }
        }
        "stretch" | "freeze" => local.min(total as i32),
        _ => local,
    };
    Some(value.max(0))
}

fn draw_group(
    canvas: &skia_safe::Canvas,
    layer: &Layer,
    options: &SkiaRenderOptions,
    time_ms: i32,
    opacity: f32,
    blend: Option<BlendMode>,
    depth: usize,
) {
    if depth >= 12 {
        return;
    }
    let Some(inner) = layer.nested_scene() else {
        return;
    };
    let Some(inner_time) = nested_time(layer, &inner, time_ms) else {
        return;
    };
    let inner_w = inner.width().max(1) as f32;
    let inner_h = inner.height().max(1) as f32;
    let saved_layer = opacity < 0.999 || blend.is_some();
    if saved_layer {
        let mut layer_paint = Paint::default();
        layer_paint.set_alpha_f(opacity.clamp(0.0, 1.0));
        if let Some(blend) = blend {
            layer_paint.set_blend_mode(blend);
        }
        let rec = skia_safe::canvas::SaveLayerRec::default().paint(&layer_paint);
        canvas.save_layer(&rec);
    }
    canvas.save();
    canvas.translate((-inner_w * 0.5, -inner_h * 0.5));
    let bg = inner.bg_color();
    let (a, r, g, b) = am_core::color::argb_channels(bg);
    if a > 0 {
        let mut paint = Paint::default();
        paint.set_color(Color::from_argb(a, r, g, b));
        canvas.draw_rect(Rect::from_xywh(0.0, 0.0, inner_w, inner_h), &paint);
    }
    let inner_layers = inner.layers_at(inner_time);
    render_layers(canvas, &inner_layers, inner_time, options, depth + 1);
    canvas.restore();
    if saved_layer {
        canvas.restore();
    }
}

fn draw_layer_content(
    canvas: &skia_safe::Canvas,
    layer: &Layer,
    options: &SkiaRenderOptions,
    time_ms: i32,
    opacity: f32,
    blend: Option<BlendMode>,
    depth: usize,
) {
    if let Some(mask) = layer.node.child("brushMask") {
        if mask.get("on") != Some("false") {
            let strokes: Vec<&am_core::XmlNode> = mask.children_named("stroke").collect();
            if !strokes.is_empty() {
                let inverted = mask.get("invert") == Some("true");
                let mask_blend = if inverted {
                    BlendMode::DstOut
                } else {
                    BlendMode::DstIn
                };
                // Content is rendered into a layer, then the stroke mask is composited
                // over the whole layer with DstIn/DstOut so uncovered pixels become transparent.
                canvas.save_layer_alpha(None::<Rect>, 255);
                draw_layer_content_core(canvas, layer, options, time_ms, opacity, blend, depth);
                let mut mask_paint = Paint::default();
                mask_paint.set_blend_mode(mask_blend);
                let rec = skia_safe::canvas::SaveLayerRec::default().paint(&mask_paint);
                canvas.save_layer(&rec);
                draw_stroke_list(canvas, &strokes, 1.0, None);
                canvas.restore();
                canvas.restore();
                return;
            }
        }
    }
    draw_layer_content_core(canvas, layer, options, time_ms, opacity, blend, depth);
    if let Some(paint_node) = layer.node.child("paint") {
        let strokes: Vec<&am_core::XmlNode> = paint_node.children_named("stroke").collect();
        draw_stroke_list(canvas, &strokes, opacity, blend);
    }
}

fn draw_layer_content_core(
    canvas: &skia_safe::Canvas,
    layer: &Layer,
    options: &SkiaRenderOptions,
    time_ms: i32,
    opacity: f32,
    blend: Option<BlendMode>,
    depth: usize,
) {
    let blend = blend.or_else(|| layer.node.get("blending").and_then(blend_mode_from_name));
    if layer.kind() == "text" && options.draw_text {
        draw_text_layer(canvas, layer, opacity, blend, options);
        return;
    }
    if layer.kind() == "embedScene" {
        draw_group(canvas, layer, options, time_ms, opacity, blend, depth);
        return;
    }
    if layer.kind() == "drawing" {
        draw_drawing_layer(canvas, layer, opacity, blend);
        return;
    }

    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Fill);
    if let Some(blend) = blend {
        paint.set_blend_mode(blend);
    }
    let sigma = layer.effect_blur_sigma();
    if sigma > 0.0 {
        if let Some(filter) =
            skia_safe::MaskFilter::blur(skia_safe::BlurStyle::Normal, sigma * 0.5, None)
        {
            paint.set_mask_filter(filter);
        }
    }
    let [w, h] = layer.size();
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let rect = Rect::from_xywh(-w * 0.5, -h * 0.5, w, h);
    let shape = layer.shape();
    if layer.fill_type() == "media" {
        let image = if let Some(rel) = layer.node.get("fillVideo") {
            load_video_image(rel, options.base_dir.as_deref(), time_ms)
        } else {
            layer
                .node
                .get("fillImage")
                .and_then(|rel| load_image(rel, options.base_dir.as_deref()))
        };
        if let Some(image) = image {
            let iw = image.width() as f32;
            let ih = image.height() as f32;
            let src = Rect::from_xywh(0.0, 0.0, iw, ih);
            let dst = match layer.media_fill_mode() {
                "fit" => fit_rect(rect, iw, ih),
                "stretch" => rect,
                _ => fill_rect(rect, iw, ih),
            };
            let clip = shape_path(layer, shape, w, h, rect);
            canvas.save();
            canvas.clip_path(&clip, None, true);
            paint.set_color(tinted(layer.fill_color(), opacity));
            let sampling = SamplingOptions::new(FilterMode::Linear, MipmapMode::None);
            canvas.draw_image_rect_with_sampling_options(
                &image,
                Some((&src, SrcRectConstraint::Fast)),
                dst,
                sampling,
                &paint,
            );
            canvas.restore();
            return;
        }
    }

    let path = shape_path(layer, shape, w, h, rect);
    draw_shape_shadow(canvas, layer, &path, opacity, blend);
    if layer.fill_type() != "none" {
        if let Some(shader) = shape_gradient_shader(layer, rect, opacity) {
            paint.set_shader(shader);
            canvas.draw_path(&path, &paint);
        } else {
            paint.set_color(tinted(layer.fill_color(), opacity));
            canvas.draw_path(&path, &paint);
        }
    }
    draw_shape_stroke(canvas, layer, &path, opacity, blend);
}

fn parse_stroke_points(raw: &str) -> Vec<(f32, f32, f32)> {
    raw.split(';')
        .filter_map(|part| {
            let v: Vec<f32> = part
                .split(',')
                .filter_map(|p| p.trim().parse::<f32>().ok())
                .collect();
            match v.len() {
                0 => None,
                1 => Some((v[0], 0.0, 1.0)),
                2 => Some((v[0], v[1], 1.0)),
                _ => Some((v[0], v[1], v[2])),
            }
        })
        .collect()
}

fn draw_drawing_layer(
    canvas: &skia_safe::Canvas,
    layer: &Layer,
    opacity: f32,
    blend: Option<BlendMode>,
) {
    let strokes: Vec<&am_core::XmlNode> = layer.node.children_named("stroke").collect();
    draw_stroke_list(canvas, &strokes, opacity, blend);
}

fn draw_stroke_list(
    canvas: &skia_safe::Canvas,
    strokes: &[&am_core::XmlNode],
    opacity: f32,
    blend: Option<BlendMode>,
) {
    if strokes.is_empty() {
        return;
    }
    let has_eraser = strokes.iter().any(|s| s.get("type") == Some("eraser"));
    let use_layer = has_eraser || opacity < 0.999;
    if use_layer {
        let alpha = (opacity.clamp(0.0, 1.0) * 255.0).round() as u32;
        canvas.save_layer_alpha(None::<Rect>, alpha);
    }
    for stroke in strokes {
        let Some(points) = stroke.get("points").map(parse_stroke_points) else {
            continue;
        };
        if points.is_empty() {
            continue;
        }
        let color = stroke
            .get("color")
            .and_then(parse_hex_color)
            .unwrap_or(0xFF00_00FF);
        let width = stroke
            .get("width")
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(5.0)
            .max(0.5);
        let kind = stroke.get("type").unwrap_or("pen");
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        if let Some(blend) = blend {
            paint.set_blend_mode(blend);
        }
        let stroke_opacity = if use_layer { 1.0 } else { opacity };
        if kind == "eraser" {
            paint.set_blend_mode(BlendMode::Clear);
            paint.set_color(Color::from_argb(255, 0, 0, 0));
        } else {
            paint.set_color(tinted(color, stroke_opacity));
        }
        let hardness = stroke
            .get("hardness")
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(1.0)
            .clamp(0.0, 1.0);
        if hardness < 1.0 && kind != "eraser" {
            let sigma = (1.0 - hardness) * width * 0.5;
            if sigma > 0.1 {
                if let Some(filter) =
                    skia_safe::MaskFilter::blur(skia_safe::BlurStyle::Normal, sigma, None)
                {
                    paint.set_mask_filter(filter);
                }
            }
        }
        if kind == "fill" {
            let mut builder = skia_safe::PathBuilder::new();
            builder.move_to((points[0].0, points[0].1));
            for p in &points[1..] {
                builder.line_to((p.0, p.1));
            }
            builder.close();
            let path = builder.detach();
            paint.set_style(PaintStyle::Fill);
            canvas.draw_path(&path, &paint);
            continue;
        }
        paint.set_style(PaintStyle::Stroke);
        paint.set_stroke_cap(skia_safe::PaintCap::Round);
        paint.set_stroke_join(skia_safe::PaintJoin::Round);
        if points.len() == 1 {
            let p = points[0];
            let radius = width * 0.5 * if kind == "brush" { p.2.max(0.05) } else { 1.0 };
            paint.set_style(PaintStyle::Fill);
            canvas.draw_circle((p.0, p.1), radius, &paint);
            continue;
        }
        for pair in points.windows(2) {
            let a = pair[0];
            let b = pair[1];
            let pressure = if kind == "brush" {
                ((a.2 + b.2) * 0.5).clamp(0.05, 4.0)
            } else {
                1.0
            };
            paint.set_stroke_width(width * pressure);
            canvas.draw_line((a.0, a.1), (b.0, b.1), &paint);
        }
    }
    if use_layer {
        canvas.restore();
    }
}

fn blend_mode_from_name(name: &str) -> Option<BlendMode> {
    match name {
        "multiply" => Some(BlendMode::Multiply),
        "screen" => Some(BlendMode::Screen),
        "overlay" => Some(BlendMode::Overlay),
        "darken" => Some(BlendMode::Darken),
        "lighten" => Some(BlendMode::Lighten),
        "difference" | "diff" => Some(BlendMode::Difference),
        "exclusion" => Some(BlendMode::Exclusion),
        "plus" | "add" => Some(BlendMode::Plus),
        "hardlight" | "hard-light" => Some(BlendMode::HardLight),
        "softlight" | "soft-light" => Some(BlendMode::SoftLight),
        "colordodge" => Some(BlendMode::ColorDodge),
        "colorburn" => Some(BlendMode::ColorBurn),
        "hue" => Some(BlendMode::Hue),
        "saturation" => Some(BlendMode::Saturation),
        "color" => Some(BlendMode::Color),
        "luminosity" => Some(BlendMode::Luminosity),
        "xor" => Some(BlendMode::Xor),
        _ => None,
    }
}

fn vec2_prop(layer: &Layer, name: &str) -> Option<[f32; 2]> {
    let v = layer.prop(name)?;
    match v.len() {
        0 => None,
        1 => Some([v[0], v[0]]),
        _ => Some([v[0], v[1]]),
    }
}

fn scalar_prop(layer: &Layer, name: &str, default: f32) -> f32 {
    layer
        .prop(name)
        .and_then(|v| v.first().copied())
        .unwrap_or(default)
}

fn bool_prop(layer: &Layer, name: &str, default: bool) -> bool {
    match layer.prop_text(name).as_deref() {
        Some("true") => true,
        Some("false") => false,
        _ => default,
    }
}

fn polygon_into(builder: &mut skia_safe::PathBuilder, pts: &[[f32; 2]]) {
    if pts.is_empty() {
        return;
    }
    builder.move_to((pts[0][0], pts[0][1]));
    for p in &pts[1..] {
        builder.line_to((p[0], p[1]));
    }
    builder.close();
}

fn arc_points(radius: f32, start_deg: f32, end_deg: f32) -> Vec<[f32; 2]> {
    let start = start_deg.to_radians();
    let sweep = (end_deg - start_deg).to_radians();
    let steps = ((sweep.abs() / (std::f32::consts::PI / 32.0)).ceil() as usize).clamp(4, 256);
    (0..=steps)
        .map(|i| {
            let a = start + sweep * (i as f32 / steps as f32);
            [radius * a.cos(), radius * a.sin()]
        })
        .collect()
}

fn read_svg_num(bytes: &[u8], i: &mut usize) -> Option<f32> {
    while *i < bytes.len() && (bytes[*i].is_ascii_whitespace() || bytes[*i] == b',') {
        *i += 1;
    }
    let start = *i;
    if *i < bytes.len() && (bytes[*i] == b'-' || bytes[*i] == b'+') {
        *i += 1;
    }
    let mut seen_dot = false;
    while *i < bytes.len() && (bytes[*i].is_ascii_digit() || (bytes[*i] == b'.' && !seen_dot)) {
        if bytes[*i] == b'.' {
            seen_dot = true;
        }
        *i += 1;
    }
    if *i < bytes.len() && (bytes[*i] == b'e' || bytes[*i] == b'E') {
        *i += 1;
        if *i < bytes.len() && (bytes[*i] == b'-' || bytes[*i] == b'+') {
            *i += 1;
        }
        while *i < bytes.len() && bytes[*i].is_ascii_digit() {
            *i += 1;
        }
    }
    if *i == start {
        return None;
    }
    std::str::from_utf8(&bytes[start..*i])
        .ok()?
        .parse::<f32>()
        .ok()
}

fn svg_path_into(builder: &mut skia_safe::PathBuilder, d: &str) -> bool {
    let bytes = d.as_bytes();
    let mut i = 0usize;
    let mut cmd = b' ';
    let (mut cx, mut cy) = (0f32, 0f32);
    let (mut sx, mut sy) = (0f32, 0f32);
    let mut count = 0usize;
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        if bytes[i].is_ascii_alphabetic() {
            cmd = bytes[i];
            i += 1;
            if cmd == b'Z' || cmd == b'z' {
                builder.close();
                cx = sx;
                cy = sy;
                continue;
            }
        }
        let rel = cmd.is_ascii_lowercase();
        let op = cmd.to_ascii_uppercase();
        match op {
            b'M' => {
                let (Some(x), Some(y)) = (read_svg_num(bytes, &mut i), read_svg_num(bytes, &mut i))
                else {
                    break;
                };
                let px = if rel { cx + x } else { x };
                let py = if rel { cy + y } else { y };
                builder.move_to((px, py));
                cx = px;
                cy = py;
                sx = px;
                sy = py;
                cmd = if rel { b'l' } else { b'L' };
                count += 1;
            }
            b'L' => {
                let (Some(x), Some(y)) = (read_svg_num(bytes, &mut i), read_svg_num(bytes, &mut i))
                else {
                    break;
                };
                let px = if rel { cx + x } else { x };
                let py = if rel { cy + y } else { y };
                builder.line_to((px, py));
                cx = px;
                cy = py;
                count += 1;
            }
            b'H' => {
                let Some(x) = read_svg_num(bytes, &mut i) else {
                    break;
                };
                let px = if rel { cx + x } else { x };
                builder.line_to((px, cy));
                cx = px;
                count += 1;
            }
            b'V' => {
                let Some(y) = read_svg_num(bytes, &mut i) else {
                    break;
                };
                let py = if rel { cy + y } else { y };
                builder.line_to((cx, py));
                cy = py;
                count += 1;
            }
            b'C' => {
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) = (
                    read_svg_num(bytes, &mut i),
                    read_svg_num(bytes, &mut i),
                    read_svg_num(bytes, &mut i),
                    read_svg_num(bytes, &mut i),
                    read_svg_num(bytes, &mut i),
                    read_svg_num(bytes, &mut i),
                ) else {
                    break;
                };
                let px = if rel { cx + x } else { x };
                let py = if rel { cy + y } else { y };
                let c1 = (
                    if rel { cx + x1 } else { x1 },
                    if rel { cy + y1 } else { y1 },
                );
                let c2 = (
                    if rel { cx + x2 } else { x2 },
                    if rel { cy + y2 } else { y2 },
                );
                builder.cubic_to(c1, c2, (px, py));
                cx = px;
                cy = py;
                count += 1;
            }
            b'Q' => {
                let (Some(x1), Some(y1), Some(x), Some(y)) = (
                    read_svg_num(bytes, &mut i),
                    read_svg_num(bytes, &mut i),
                    read_svg_num(bytes, &mut i),
                    read_svg_num(bytes, &mut i),
                ) else {
                    break;
                };
                let px = if rel { cx + x } else { x };
                let py = if rel { cy + y } else { y };
                let c1 = (
                    if rel { cx + x1 } else { x1 },
                    if rel { cy + y1 } else { y1 },
                );
                builder.quad_to(c1, (px, py));
                cx = px;
                cy = py;
                count += 1;
            }
            _ => break,
        }
    }
    count > 0
}

fn custom_path(layer: &Layer, path_node: &am_core::XmlNode) -> Option<skia_safe::Path> {
    if let Some(d) = path_node.get("d") {
        let mut builder = skia_safe::PathBuilder::new();
        if svg_path_into(&mut builder, d) {
            return Some(builder.detach());
        }
    }
    let contours: Vec<&am_core::XmlNode> = path_node.children_named("contour").collect();
    if !contours.is_empty() {
        let mut builder = skia_safe::PathBuilder::new();
        let mut any = false;
        let mut exclude = false;
        for contour in contours {
            if let Some(d) = contour.get("d") {
                any |= svg_path_into(&mut builder, d);
            }
            if contour.get("exclude") == Some("true") {
                exclude = true;
            }
        }
        if any {
            let mut path = builder.detach();
            if exclude {
                path.set_fill_type(skia_safe::PathFillType::EvenOdd);
            }
            return Some(path);
        }
    }
    let knots: Vec<&am_core::XmlNode> = path_node.children_named("knot").collect();
    if knots.len() >= 2 {
        let mut pts: Vec<([f32; 2], [f32; 2], [f32; 2])> = Vec::new();
        for knot in knots {
            let p = knot
                .child("p")
                .and_then(|n| node_value(n, layer.t))
                .and_then(|s| parse_vec2(&s))?;
            let in_ = knot
                .child("in")
                .and_then(|n| node_value(n, layer.t))
                .and_then(|s| parse_vec2(&s))
                .unwrap_or([0.0, 0.0]);
            let out = knot
                .child("out")
                .and_then(|n| node_value(n, layer.t))
                .and_then(|s| parse_vec2(&s))
                .unwrap_or([0.0, 0.0]);
            pts.push((p, in_, out));
        }
        let mut builder = skia_safe::PathBuilder::new();
        builder.move_to((pts[0].0[0], pts[0].0[1]));
        for i in 1..pts.len() {
            let prev = pts[i - 1];
            let cur = pts[i];
            let c1 = (prev.0[0] + prev.2[0], prev.0[1] + prev.2[1]);
            let c2 = (cur.0[0] + cur.1[0], cur.0[1] + cur.1[1]);
            builder.cubic_to(c1, c2, (cur.0[0], cur.0[1]));
        }
        if path_node.get("closed") == Some("true") {
            let last = pts[pts.len() - 1];
            let first = pts[0];
            let c1 = (last.0[0] + last.2[0], last.0[1] + last.2[1]);
            let c2 = (first.0[0] + first.1[0], first.0[1] + first.1[1]);
            builder.cubic_to(c1, c2, (first.0[0], first.0[1]));
            builder.close();
        }
        return Some(builder.detach());
    }
    None
}

fn shape_path(layer: &Layer, shape: &str, w: f32, h: f32, rect: Rect) -> skia_safe::Path {
    let mut builder = skia_safe::PathBuilder::new();
    if let Some(path_node) = layer.node.child("path") {
        if let Some(path) = custom_path(layer, path_node) {
            return path;
        }
    }
    if shape.starts_with("callout") {
        let radius = scalar_prop(layer, "cornerRadius", w.min(h) * 0.15);
        let rrect = RRect::new_rect_xy(rect, radius, radius);
        builder.add_rrect(rrect, skia_safe::PathDirection::CW, None);
        let tail = vec2_prop(layer, "tail").unwrap_or([0.0, h * 0.5 + 20.0]);
        let tail_width = scalar_prop(layer, "tailWidth", 40.0);
        builder.move_to((tail[0] - tail_width * 0.5, h * 0.5));
        builder.line_to((tail[0], tail[1]));
        builder.line_to((tail[0] + tail_width * 0.5, h * 0.5));
        builder.close();
        return builder.detach();
    }
    match shape {
        "circle" | "oval" | "ellipse" => {
            builder.add_oval(rect, skia_safe::PathDirection::CW, None);
        }
        "roundrect" | "roundedrect" | "round_rect" => {
            let radius = scalar_prop(layer, "cornerRadius", w.min(h) * 0.15);
            let rrect = RRect::new_rect_xy(rect, radius, radius);
            builder.add_rrect(rrect, skia_safe::PathDirection::CW, None);
        }
        "triangle" => match (
            vec2_prop(layer, "p1"),
            vec2_prop(layer, "p2"),
            vec2_prop(layer, "p3"),
        ) {
            (Some(p1), Some(p2), Some(p3)) => polygon_into(&mut builder, &[p1, p2, p3]),
            _ => polygon_into(
                &mut builder,
                &[[0.0, -h * 0.5], [w * 0.5, h * 0.5], [-w * 0.5, h * 0.5]],
            ),
        },
        "quad" | "penta" | "hexa" => {
            let count = match shape {
                "quad" => 4,
                "penta" => 5,
                _ => 6,
            };
            let mut pts = Vec::new();
            for i in 1..=count {
                if let Some(p) = vec2_prop(layer, &format!("p{i}")) {
                    pts.push(p);
                }
            }
            if pts.len() >= 3 {
                polygon_into(&mut builder, &pts);
            } else {
                builder.add_oval(rect, skia_safe::PathDirection::CW, None);
            }
        }
        "poly" => {
            let sides = scalar_prop(layer, "sideCount", 6.0).round().max(3.0) as usize;
            let radius = scalar_prop(layer, "radius", w.min(h) * 0.5);
            let offset = scalar_prop(layer, "offsetAngle", 0.0).to_radians();
            let start = -std::f32::consts::FRAC_PI_2 + offset;
            let pts: Vec<[f32; 2]> = (0..sides)
                .map(|i| {
                    let a = start + i as f32 * std::f32::consts::TAU / sides as f32;
                    [radius * a.cos(), radius * a.sin()]
                })
                .collect();
            polygon_into(&mut builder, &pts);
        }
        "star" | "multifoil" => {
            let points = scalar_prop(layer, "pointCount", 5.0).round().max(2.0) as usize;
            let outer = scalar_prop(layer, "outerRadius", w.min(h) * 0.5);
            let inner = scalar_prop(layer, "innerRadius", outer * 0.5);
            let offset = scalar_prop(layer, "offsetAngle", 0.0).to_radians();
            let start = -std::f32::consts::FRAC_PI_2 + offset;
            let mut pts = Vec::with_capacity(points * 2);
            for i in 0..points * 2 {
                let a = start + i as f32 * std::f32::consts::PI / points as f32;
                let r = if i % 2 == 0 { outer } else { inner };
                pts.push([r * a.cos(), r * a.sin()]);
            }
            polygon_into(&mut builder, &pts);
        }
        "plus" => {
            let stem = scalar_prop(layer, "stemSize", w.min(h) * 0.5);
            let hw = w * 0.5;
            let hh = h * 0.5;
            let s = stem * 0.5;
            let pts = [
                [-s, -hh],
                [s, -hh],
                [s, -s],
                [hw, -s],
                [hw, s],
                [s, s],
                [s, hh],
                [-s, hh],
                [-s, s],
                [-hw, s],
                [-hw, -s],
                [-s, -s],
            ];
            polygon_into(&mut builder, &pts);
        }
        "line" => {
            let p1 = vec2_prop(layer, "p1").unwrap_or([-w * 0.5, h * 0.5]);
            let p2 = vec2_prop(layer, "p2").unwrap_or([w * 0.5, -h * 0.5]);
            builder.move_to((p1[0], p1[1]));
            builder.line_to((p2[0], p2[1]));
        }
        "wideline" | "arrow" => {
            let end = vec2_prop(layer, "end").unwrap_or([w * 0.5, -h * 0.5]);
            let line_width = scalar_prop(layer, "lineWidth", 20.0);
            let len = (end[0] * end[0] + end[1] * end[1]).sqrt().max(1e-3);
            let ux = end[0] / len;
            let uy = end[1] / len;
            let nx = -uy * line_width * 0.5;
            let ny = ux * line_width * 0.5;
            if shape == "arrow" {
                let head_width = scalar_prop(layer, "headWidth", line_width * 2.0);
                let head_length = scalar_prop(layer, "headLength", line_width * 2.5).min(len * 0.9);
                let sx = end[0] - ux * head_length;
                let sy = end[1] - uy * head_length;
                let hn = -uy * head_width * 0.5;
                let hm = ux * head_width * 0.5;
                let pts = [
                    [nx, ny],
                    [sx + nx, sy + ny],
                    [sx + hn, sy + hm],
                    [end[0], end[1]],
                    [sx - hn, sy - hm],
                    [sx - nx, sy - ny],
                    [-nx, -ny],
                ];
                polygon_into(&mut builder, &pts);
            } else {
                let pts = [
                    [nx, ny],
                    [end[0] + nx, end[1] + ny],
                    [end[0] - nx, end[1] - ny],
                    [-nx, -ny],
                ];
                polygon_into(&mut builder, &pts);
            }
        }
        "arc" => {
            let start = scalar_prop(layer, "startAngle", 0.0);
            let end = scalar_prop(layer, "endAngle", 90.0);
            let radius = scalar_prop(layer, "radius", w.min(h) * 0.5);
            let pts = arc_points(radius, start, end);
            polygon_into(&mut builder, &pts);
            if bool_prop(layer, "closed", false) {
                builder.move_to((pts[pts.len() - 1][0], pts[pts.len() - 1][1]));
                builder.line_to((0.0, 0.0));
                builder.line_to((pts[0][0], pts[0][1]));
                builder.close();
            }
        }
        "pie" => {
            let start = scalar_prop(layer, "startAngle", 0.0);
            let end = scalar_prop(layer, "endAngle", 90.0);
            let radius = scalar_prop(layer, "radius", w.min(h) * 0.5);
            let pts = arc_points(radius, start, end);
            builder.move_to((0.0, 0.0));
            for p in &pts {
                builder.line_to((p[0], p[1]));
            }
            builder.close();
        }
        "moon" => {
            let radius = scalar_prop(layer, "radius", w.min(h) * 0.5);
            let offset = scalar_prop(layer, "offset", radius * 0.8);
            let cut = (offset - radius).max(0.0);
            if cut <= 0.0 {
                builder.add_oval(rect, skia_safe::PathDirection::CW, None);
            } else {
                let mut outer = arc_points(radius, -90.0, 90.0);
                let inner_cut = cut.min(radius * 1.8);
                let chord = (radius * radius - (inner_cut * 0.5) * (inner_cut * 0.5))
                    .max(0.0)
                    .sqrt();
                let inner_r = inner_cut * 0.5;
                let mut inner = Vec::new();
                let steps = 24;
                for i in 0..=steps {
                    let a = -std::f32::consts::FRAC_PI_2
                        + std::f32::consts::PI * i as f32 / steps as f32;
                    inner.push([inner_cut * 0.5 + inner_r * a.cos(), chord * a.sin()]);
                }
                outer.extend(inner);
                polygon_into(&mut builder, &outer);
            }
        }
        "rect" | "" => {
            polygon_into(
                &mut builder,
                &[
                    [-w * 0.5, -h * 0.5],
                    [w * 0.5, -h * 0.5],
                    [w * 0.5, h * 0.5],
                    [-w * 0.5, h * 0.5],
                ],
            );
        }
        _ => {
            polygon_into(
                &mut builder,
                &[
                    [-w * 0.5, -h * 0.5],
                    [w * 0.5, -h * 0.5],
                    [w * 0.5, h * 0.5],
                    [-w * 0.5, h * 0.5],
                ],
            );
        }
    }
    builder.detach()
}

fn node_value(node: &am_core::XmlNode, t: f32) -> Option<String> {
    am_core::scene::value_at(node, t)
}

fn node_number_at(node: &am_core::XmlNode, t: f32) -> Option<f32> {
    node_value(node, t).and_then(|v| v.trim().parse::<f32>().ok())
}

fn node_color_at(node: &am_core::XmlNode, t: f32) -> Option<u32> {
    node_value(node, t).and_then(|v| parse_hex_color(&v))
}

fn shape_gradient_shader(layer: &Layer, rect: Rect, opacity: f32) -> Option<Shader> {
    if layer.fill_type() != "gradient" {
        return None;
    }
    let grad = layer.node.child("gradient")?;
    let kind = grad.get("type").unwrap_or("linear");
    let start_color = grad
        .get("startColor")
        .and_then(parse_hex_color)
        .unwrap_or(0xFFFF_FFFF);
    let end_color = grad
        .get("endColor")
        .and_then(parse_hex_color)
        .unwrap_or(0xFFFF_FFFF);
    let colors = [tinted(start_color, opacity), tinted(end_color, opacity)];
    let start = grad.get("start").and_then(parse_vec2).unwrap_or([0.0, 0.5]);
    let end = grad.get("end").and_then(parse_vec2).unwrap_or([1.0, 0.5]);
    let p0 = Point::new(
        rect.left() + start[0] * rect.width(),
        rect.top() + start[1] * rect.height(),
    );
    let p1 = Point::new(
        rect.left() + end[0] * rect.width(),
        rect.top() + end[1] * rect.height(),
    );
    match kind {
        "radial" => {
            let radius = ((p1.x - p0.x).powi(2) + (p1.y - p0.y).powi(2))
                .sqrt()
                .max(1.0);
            Shader::radial_gradient(
                (p0.x, p0.y),
                radius,
                &colors[..],
                None,
                TileMode::Clamp,
                None,
                None,
            )
        }
        "sweep" => Shader::sweep_gradient(
            (p0.x, p0.y),
            &colors[..],
            None,
            TileMode::Clamp,
            None,
            None,
            None,
        ),
        _ => Shader::linear_gradient((p0, p1), &colors[..], None, TileMode::Clamp, None, None),
    }
}

fn draw_shape_shadow(
    canvas: &skia_safe::Canvas,
    layer: &Layer,
    path: &skia_safe::Path,
    opacity: f32,
    blend: Option<BlendMode>,
) {
    let Some(shadow) = layer.node.child("shadow") else {
        return;
    };
    let color = shadow
        .child("color")
        .and_then(|n| node_color_at(n, layer.t))
        .unwrap_or(0xFF00_0000);
    let shadow_opacity = shadow
        .child("opacity")
        .and_then(|n| node_number_at(n, layer.t))
        .unwrap_or(1.0);
    let size = shadow
        .child("size")
        .and_then(|n| node_number_at(n, layer.t))
        .unwrap_or(0.0);
    let offset = shadow
        .child("offset")
        .and_then(|n| node_value(n, layer.t))
        .and_then(|s| parse_vec2(&s))
        .unwrap_or([0.0, 0.0]);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    if let Some(blend) = blend {
        paint.set_blend_mode(blend);
    }
    paint.set_color(tinted(color, opacity * shadow_opacity));
    if size > 0.0 {
        if let Some(filter) =
            skia_safe::MaskFilter::blur(skia_safe::BlurStyle::Normal, size * 0.5, None)
        {
            paint.set_mask_filter(filter);
        }
    }
    canvas.save();
    canvas.translate((offset[0], offset[1]));
    canvas.draw_path(path, &paint);
    canvas.restore();
}

fn draw_shape_stroke(
    canvas: &skia_safe::Canvas,
    layer: &Layer,
    path: &skia_safe::Path,
    opacity: f32,
    blend: Option<BlendMode>,
) {
    let Some(stroke) = layer
        .node
        .child("path-stroke")
        .or_else(|| layer.node.child("border"))
    else {
        return;
    };
    let color = stroke
        .child("color")
        .and_then(|n| node_color_at(n, layer.t))
        .or_else(|| stroke.get("color").and_then(parse_hex_color))
        .unwrap_or(0xFFFF_FFFF);
    let size = stroke
        .child("size")
        .and_then(|n| node_number_at(n, layer.t))
        .or_else(|| stroke.get("size").and_then(|v| v.parse::<f32>().ok()))
        .unwrap_or(0.0);
    if size <= 0.0 {
        return;
    }
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Stroke);
    if let Some(blend) = blend {
        paint.set_blend_mode(blend);
    }
    paint.set_color(tinted(color, opacity));
    paint.set_stroke_cap(match stroke.get("cap").unwrap_or("butt") {
        "round" => skia_safe::PaintCap::Round,
        "square" => skia_safe::PaintCap::Square,
        _ => skia_safe::PaintCap::Butt,
    });
    paint.set_stroke_join(match stroke.get("join").unwrap_or("miter") {
        "round" => skia_safe::PaintJoin::Round,
        "bevel" => skia_safe::PaintJoin::Bevel,
        _ => skia_safe::PaintJoin::Miter,
    });
    match stroke.get("direction").unwrap_or("centered") {
        "inside" => {
            canvas.save();
            canvas.clip_path(path, None, true);
            paint.set_stroke_width(size * 2.0);
            canvas.draw_path(path, &paint);
            canvas.restore();
        }
        "outside" => {
            canvas.save();
            canvas.clip_path(path, Some(skia_safe::ClipOp::Difference), true);
            paint.set_stroke_width(size * 2.0);
            canvas.draw_path(path, &paint);
            canvas.restore();
        }
        _ => {
            paint.set_stroke_width(size);
            canvas.draw_path(path, &paint);
        }
    }
}

fn fit_rect(bounds: Rect, iw: f32, ih: f32) -> Rect {
    if iw <= 0.0 || ih <= 0.0 {
        return bounds;
    }
    let scale = (bounds.width() / iw).min(bounds.height() / ih);
    let w = iw * scale;
    let h = ih * scale;
    Rect::from_xywh(
        bounds.left() + (bounds.width() - w) * 0.5,
        bounds.top() + (bounds.height() - h) * 0.5,
        w,
        h,
    )
}

fn fill_rect(bounds: Rect, iw: f32, ih: f32) -> Rect {
    if iw <= 0.0 || ih <= 0.0 {
        return bounds;
    }
    let scale = (bounds.width() / iw).max(bounds.height() / ih);
    let w = iw * scale;
    let h = ih * scale;
    Rect::from_xywh(
        bounds.left() + (bounds.width() - w) * 0.5,
        bounds.top() + (bounds.height() - h) * 0.5,
        w,
        h,
    )
}

fn resolve_media_path(rel: &str, base_dir: Option<&Path>) -> std::path::PathBuf {
    let path = std::path::PathBuf::from(rel);
    match base_dir {
        Some(base) if !path.is_absolute() => base.join(path),
        _ => path,
    }
}

fn load_image(rel: &str, base_dir: Option<&Path>) -> Option<Image> {
    let path = resolve_media_path(rel, base_dir);
    let bytes = std::fs::read(path).ok()?;
    Image::from_encoded(Data::new_copy(&bytes))
}

fn load_video_image(rel: &str, base_dir: Option<&Path>, time_ms: i32) -> Option<Image> {
    let path = resolve_media_path(rel, base_dir);
    let frame = crate::video::extract_video_frame(&path, time_ms).ok()?;
    let png = frame.to_png_bytes().ok()?;
    Image::from_encoded(Data::new_copy(&png))
}

fn resolve_typeface(
    font_family: &str,
    font_attr: Option<&str>,
    base_dir: Option<&Path>,
) -> Option<skia_safe::Typeface> {
    let mgr = skia_safe::FontMgr::default();
    let style = skia_safe::FontStyle::default();
    let weight = font_attr
        .and_then(|v| v.split('&').find_map(|part| part.strip_prefix("weight=")))
        .and_then(|v| v.parse::<i32>().ok());
    let italic = font_attr.map(|v| v.contains("italic=1")).unwrap_or(false);
    let style = match (weight, italic) {
        (Some(w), true) => skia_safe::FontStyle::new(
            w.clamp(100, 900).into(),
            skia_safe::font_style::Width::NORMAL,
            skia_safe::font_style::Slant::Italic,
        ),
        (Some(w), false) => skia_safe::FontStyle::new(
            w.clamp(100, 900).into(),
            skia_safe::font_style::Width::NORMAL,
            skia_safe::font_style::Slant::Upright,
        ),
        (None, true) => skia_safe::FontStyle::new(
            400.into(),
            skia_safe::font_style::Width::NORMAL,
            skia_safe::font_style::Slant::Italic,
        ),
        (None, false) => style,
    };

    // Try local font file loading first
    if let Some(base) = base_dir {
        // Check if font_family looks like a file path or exists in fonts dirs
        if let Some(font_path) = try_local_font_path(font_family, base) {
            if let Some(tf) = load_typeface_from_file(&mgr, &font_path) {
                return Some(tf);
            }
        }
        // Also check base_dir/testdata/fonts and base_dir/fonts for matching family
        if let Some(tf) = find_local_font_by_family(&mgr, font_family, base) {
            return Some(tf);
        }
    }

    // Fallback: system font matching
    let families: Vec<&str> = vec![font_family, "Arial", "Segoe UI", "Verdana", "DejaVu Sans"];
    for family in families {
        if let Some(typeface) = mgr.match_family_style(family, style.clone()) {
            return Some(typeface);
        }
        if let Some(typeface) = mgr.match_family_style(family, skia_safe::FontStyle::default()) {
            return Some(typeface);
        }
    }
    mgr.legacy_make_typeface(None, style.clone())
}

fn try_local_font_path(name: &str, base: &Path) -> Option<std::path::PathBuf> {
    let path = Path::new(name);
    if path.extension().is_some_and(|e| {
        matches!(
            e.to_string_lossy().to_lowercase().as_str(),
            "ttf" | "otf" | "ttc" | "woff" | "woff2"
        )
    }) {
        if path.is_absolute() {
            Some(path.to_path_buf())
        } else {
            Some(base.join(path))
        }
    } else {
        None
    }
}

fn load_typeface_from_file(mgr: &skia_safe::FontMgr, path: &Path) -> Option<skia_safe::Typeface> {
    let bytes = std::fs::read(path).ok()?;
    mgr.new_from_bytes(&bytes, None)
}

fn find_local_font_by_family(
    mgr: &skia_safe::FontMgr,
    family: &str,
    base: &Path,
) -> Option<skia_safe::Typeface> {
    let font_dirs = [base.join("testdata/fonts"), base.join("fonts")];
    let target = family.to_lowercase().replace(['-', '_'], "");
    for dir in &font_dirs {
        if !dir.is_dir() {
            continue;
        }
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.extension().is_some_and(|e| {
                    matches!(
                        e.to_string_lossy().to_lowercase().as_str(),
                        "ttf" | "otf" | "ttc" | "woff" | "woff2"
                    )
                }) {
                    continue;
                }
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_lowercase()
                    .replace(['-', '_'], "");
                if stem == target {
                    if let Some(tf) = load_typeface_from_file(mgr, &path) {
                        return Some(tf);
                    }
                }
            }
        }
    }
    None
}

fn draw_text_layer(
    canvas: &skia_safe::Canvas,
    layer: &Layer,
    opacity: f32,
    blend: Option<BlendMode>,
    options: &SkiaRenderOptions,
) {
    let text = layer
        .prop_text("text")
        .or_else(|| {
            layer.node.child("content").and_then(|c| {
                if c.text.is_empty() {
                    None
                } else {
                    Some(c.text.clone())
                }
            })
        })
        .unwrap_or_else(|| layer.label());
    if text.is_empty() {
        return;
    }
    let size = layer
        .node
        .get("size")
        .and_then(|v| v.parse::<f32>().ok())
        .or_else(|| layer.prop("fontSize").and_then(|v| v.first().copied()))
        .unwrap_or(18.0)
        .max(4.0);
    let wrap_width = layer
        .node
        .get("wrapWidth")
        .and_then(|v| v.parse::<f32>().ok())
        .or_else(|| layer.prop("wrapWidth").and_then(|v| v.first().copied()))
        .unwrap_or(512.0);
    let align = layer.node.get("align").unwrap_or("left");
    let family_owned = layer.prop_text("fontFamily");
    let raw_font = layer.node.get("font").unwrap_or("");
    let font_family = if raw_font.starts_with("googlefonts?") {
        // Extract name= from googlefonts?name=Roboto&weight=700
        raw_font
            .split('&')
            .find_map(|p| p.strip_prefix("name="))
            .map(|s| {
                s.replace("%20", " ")
                    .split('&')
                    .next()
                    .unwrap_or(s)
                    .to_string()
            })
            .unwrap_or_else(|| "sans-serif".to_string())
    } else {
        raw_font
            .split('?')
            .next()
            .or(family_owned.as_deref())
            .unwrap_or("sans-serif")
            .to_string()
    };
    let weight_attr;
    let font_attr = layer.node.get("font");
    let weight_from_effect = layer
        .node
        .children_named("effect")
        .find(|e| {
            matches!(
                e.get("id"),
                Some("absent.fontweight") | Some("com.alightcreative.effects.fontweight")
            )
        })
        .and_then(|e| {
            e.children_named("property")
                .find(|p| p.get("name") == Some("weight"))
                .and_then(|p| p.get("value"))
                .and_then(|v| v.parse::<i32>().ok())
        })
        .or_else(|| {
            layer
                .node
                .get("font")
                .and_then(|v| v.split('&').find_map(|part| part.strip_prefix("weight=")))
                .and_then(|v| v.parse::<i32>().ok())
        });
    let effective_font_attr = if let Some(weight) = weight_from_effect {
        weight_attr = format!("weight={weight}");
        Some(weight_attr.as_str())
    } else {
        font_attr
    };
    let Some(typeface) = resolve_typeface(
        &font_family,
        effective_font_attr,
        options.base_dir.as_deref(),
    ) else {
        return;
    };
    let font = skia_safe::Font::from_typeface(typeface, size);

    let lines: Vec<String> = if wrap_width > 0.0 {
        wrap_text(&text, &font, wrap_width)
    } else {
        text.split('\n').map(str::to_string).collect()
    };

    let (letter_spacing, line_spacing_mult) = layer
        .node
        .children_named("effect")
        .find(|e| {
            matches!(
                e.get("id"),
                Some("absent.textspacing") | Some("com.alightcreative.effects.textspacing")
            )
        })
        .map(|e| {
            let value_of = |name: &str, fallback: f32| {
                e.children_named("property")
                    .find(|p| p.get("name") == Some(name))
                    .and_then(|p| p.get("value"))
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(fallback)
            };
            (value_of("letterspacing", 0.0), value_of("linespacing", 1.0))
        })
        .unwrap_or((0.0, 1.0));
    let line_height = size * 1.2 * line_spacing_mult;
    let total_height = lines.len() as f32 * line_height;
    let start_y = -(total_height * 0.5) + size * 0.3;

    let wrap_w = if wrap_width > 0.0 {
        wrap_width
    } else {
        lines
            .iter()
            .map(|l| font.measure_str(l, None).0)
            .fold(0.0, f32::max)
    };

    draw_text_shadow_and_border(
        canvas,
        layer,
        &lines,
        opacity,
        blend,
        &font,
        size,
        wrap_w,
        align,
        start_y,
        letter_spacing,
        line_spacing_mult,
    );

    for (i, line) in lines.iter().enumerate() {
        let y = start_y + i as f32 * line_height;
        let (x_offset, paint) = create_text_paint(
            layer,
            opacity,
            blend,
            line,
            &font,
            align,
            wrap_w,
            letter_spacing,
        );
        draw_text_line(canvas, line, (x_offset, y), &font, &paint, letter_spacing);
    }
}

fn draw_text_line(
    canvas: &skia_safe::Canvas,
    line: &str,
    origin: (f32, f32),
    font: &skia_safe::Font,
    paint: &Paint,
    letter_spacing: f32,
) {
    if letter_spacing == 0.0 {
        canvas.draw_str(line, origin, font, paint);
        return;
    }
    let mut x = origin.0;
    for ch in line.chars() {
        let mut buf = [0u8; 4];
        let encoded: &str = ch.encode_utf8(&mut buf);
        canvas.draw_str(encoded, (x, origin.1), font, paint);
        let advance = font.measure_str(encoded, None).0 + letter_spacing;
        x += advance;
    }
}

fn wrap_text(text: &str, font: &skia_safe::Font, max_width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            let test = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };
            let width = font.measure_str(&test, None).0;
            if width <= max_width || current.is_empty() {
                current = test;
            } else {
                lines.push(current);
                current = word.to_string();
            }
        }
        if !current.is_empty() {
            lines.push(current);
        } else {
            lines.push(String::new());
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn align_offset(align: &str, line_width: f32, wrap_w: f32) -> f32 {
    match align {
        "left" | "justify" => -wrap_w * 0.5,
        "right" => wrap_w * 0.5 - line_width,
        _ => -line_width * 0.5,
    }
}

fn create_text_paint(
    layer: &Layer,
    opacity: f32,
    blend: Option<BlendMode>,
    line: &str,
    font: &skia_safe::Font,
    align: &str,
    wrap_w: f32,
    letter_spacing: f32,
) -> (f32, Paint) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    if let Some(blend) = blend {
        paint.set_blend_mode(blend);
    }
    let line_width = if letter_spacing == 0.0 {
        font.measure_str(line, None).0
    } else {
        let chars = line.chars().count() as f32;
        font.measure_str(line, None).0 + letter_spacing * (chars - 1.0).max(0.0)
    };
    if layer.fill_type() == "gradient" {
        if let Some(grad) = layer.node.child("gradient") {
            let start = grad.get("start").and_then(parse_vec2).unwrap_or([0.0, 0.5]);
            let end = grad.get("end").and_then(parse_vec2).unwrap_or([1.0, 0.5]);
            let sc = parse_hex_color(grad.get("startColor").unwrap_or("#ffffffff"))
                .unwrap_or(0xFFFF_FFFF);
            let ec =
                parse_hex_color(grad.get("endColor").unwrap_or("#ffffffff")).unwrap_or(0xFFFF_FFFF);
            let c1 = tinted(sc, opacity);
            let c2 = tinted(ec, opacity);
            let w = wrap_w.max(line_width);
            let p0 = Point::new(-w * 0.5 + w * start[0], -w * 0.5 + w * start[1]);
            let p1 = Point::new(-w * 0.5 + w * end[0], -w * 0.5 + w * end[1]);
            let colors = [c1, c2];
            if let Some(shader) =
                Shader::linear_gradient((p0, p1), &colors[..], None, TileMode::Clamp, None, None)
            {
                paint.set_shader(shader);
            }
        }
    }
    if paint.shader().is_none() {
        paint.set_color(tinted(layer.fill_color(), opacity));
    }
    let x_offset = align_offset(align, line_width, wrap_w);
    (x_offset, paint)
}

#[allow(clippy::too_many_arguments)]
fn draw_text_shadow_and_border(
    canvas: &skia_safe::Canvas,
    layer: &Layer,
    lines: &[String],
    opacity: f32,
    blend: Option<BlendMode>,
    font: &skia_safe::Font,
    size: f32,
    wrap_w: f32,
    align: &str,
    start_y: f32,
    letter_spacing: f32,
    line_spacing_mult: f32,
) {
    let border = layer.node.child("border");
    let shadow = layer.node.child("shadow");
    if border.is_none() && shadow.is_none() {
        return;
    }
    let line_height = size * 1.2 * line_spacing_mult;
    for (i, line) in lines.iter().enumerate() {
        let y = start_y + i as f32 * line_height;
        let line_width = if letter_spacing == 0.0 {
            font.measure_str(line, None).0
        } else {
            let chars = line.chars().count() as f32;
            font.measure_str(line, None).0 + letter_spacing * (chars - 1.0).max(0.0)
        };
        let x = align_offset(align, line_width, wrap_w);
        if let Some(shadow) = shadow {
            let mut paint = Paint::default();
            paint.set_anti_alias(true);
            if let Some(blend) = blend {
                paint.set_blend_mode(blend);
            }
            let color_str = shadow
                .child("color")
                .and_then(|c| c.get("value"))
                .unwrap_or("#ff000000");
            let shadow_color = parse_hex_color(color_str).unwrap_or(0xFF00_0000);
            let opacity_val = shadow
                .child("opacity")
                .and_then(|o| o.get("value"))
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1.0);
            paint.set_color(tinted(shadow_color, opacity * opacity_val));
            let blur = shadow
                .child("size")
                .and_then(|s| s.get("value"))
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(8.0);
            if blur > 0.0 {
                paint.set_mask_filter(skia_safe::MaskFilter::blur(
                    skia_safe::BlurStyle::Normal,
                    blur * 0.5,
                    None,
                ));
            }
            draw_text_line(
                canvas,
                line,
                (x, y + blur * 0.25),
                font,
                &paint,
                letter_spacing,
            );
        }
        if let Some(border) = border {
            let mut paint = Paint::default();
            paint.set_anti_alias(true);
            if let Some(blend) = blend {
                paint.set_blend_mode(blend);
            }
            paint.set_style(PaintStyle::Stroke);
            let color_str = border
                .child("color")
                .and_then(|c| c.get("value"))
                .unwrap_or("#ffffffff");
            let border_color = parse_hex_color(color_str).unwrap_or(0xFFFF_FFFF);
            paint.set_color(tinted(border_color, opacity));
            let thickness = border
                .child("size")
                .and_then(|s| s.get("value"))
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(4.0);
            paint.set_stroke_width(thickness);
            if border.get("direction") == Some("inside") {
                paint.set_stroke_width(thickness * -1.0);
            }
            draw_text_line(canvas, line, (x, y), font, &paint, letter_spacing);
        }
    }
}

fn tinted(argb: u32, opacity: f32) -> Color {
    let (a, r, g, b) = am_core::color::argb_channels(argb);
    let alpha = ((opacity * (a as f32 / 255.0)) * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    Color::from_argb(alpha, r, g, b)
}

fn parse_vec2(s: &str) -> Option<[f32; 2]> {
    let parts: Vec<f32> = s.split(',').filter_map(|p| p.trim().parse().ok()).collect();
    if parts.len() == 2 {
        Some([parts[0], parts[1]])
    } else {
        None
    }
}

fn parse_hex_color(s: &str) -> Option<u32> {
    let s = s.trim().trim_start_matches('#');
    if s.len() == 8 {
        u32::from_str_radix(s, 16).ok()
    } else if s.len() == 6 {
        u32::from_str_radix(s, 16).ok().map(|v| (v << 8) | 0xFF)
    } else {
        None
    }
}
