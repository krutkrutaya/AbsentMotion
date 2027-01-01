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
}

impl Default for SkiaRenderOptions {
    fn default() -> Self {
        Self {
            base_dir: None,
            draw_text: true,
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
        draw_text: true,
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
    let bg = scene.bg_color();
    let (ba, br, bgc, bb) = am_core::color::argb_channels(bg);
    canvas.clear(Color::from_argb(ba, br, bgc, bb));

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
        let mut end = index + 1;
        while end < layers.len() && layers[end].is_clipping_mask() {
            end += 1;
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
        canvas.skew((skew[0].to_radians(), skew[1].to_radians()));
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
    let saved_layer = opacity < 0.999;
    if saved_layer {
        let alpha = (opacity.clamp(0.0, 1.0) * 255.0).round() as u32;
        canvas.save_layer_alpha(None::<Rect>, alpha);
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
    if layer.kind() == "text" && options.draw_text {
        draw_text_layer(canvas, layer, opacity, blend);
        return;
    }
    if layer.kind() == "embedScene" {
        draw_group(canvas, layer, options, time_ms, opacity, depth);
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
            canvas.save();
            clip_shape(canvas, shape, rect);
            let (a, r, g, b) = am_core::color::argb_channels(layer.fill_color());
            let alpha = ((opacity * (a as f32 / 255.0)) * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8;
            paint.set_color(Color::from_argb(alpha, r, g, b));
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

    let (a, r, g, b) = am_core::color::argb_channels(layer.fill_color());
    let alpha = ((opacity * (a as f32 / 255.0)) * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    paint.set_color(Color::from_argb(alpha, r, g, b));
    match shape {
        "circle" | "oval" | "ellipse" => {
            canvas.draw_oval(rect, &paint);
        }
        "roundrect" | "roundedrect" | "round_rect" => {
            let radius = layer
                .prop("cornerRadius")
                .and_then(|v| v.first().copied())
                .unwrap_or(w.min(h) * 0.15);
            let rrect = RRect::new_rect_xy(rect, radius, radius);
            canvas.draw_rrect(rrect, &paint);
        }
        "triangle" => {
            let mut builder = skia_safe::PathBuilder::new();
            builder.move_to((0.0, -h * 0.5));
            builder.line_to((w * 0.5, h * 0.5));
            builder.line_to((-w * 0.5, h * 0.5));
            builder.close();
            let path = builder.detach();
            canvas.draw_path(&path, &paint);
        }
        _ => {
            canvas.draw_rect(rect, &paint);
        }
    }
}

fn clip_shape(canvas: &skia_safe::Canvas, shape: &str, rect: Rect) {
    match shape {
        "circle" | "oval" | "ellipse" => {
            let mut builder = skia_safe::PathBuilder::new();
            builder.add_oval(rect, skia_safe::PathDirection::CW, None);
            let path = builder.detach();
            canvas.clip_path(&path, None, true);
        }
        _ => {
            canvas.clip_rect(rect, None, true);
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

fn resolve_typeface(font_family: &str, font_attr: Option<&str>) -> Option<skia_safe::Typeface> {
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

fn draw_text_layer(
    canvas: &skia_safe::Canvas,
    layer: &Layer,
    opacity: f32,
    blend: Option<BlendMode>,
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
        .unwrap_or(48.0)
        .max(4.0);
    let wrap_width = layer
        .node
        .get("wrapWidth")
        .and_then(|v| v.parse::<f32>().ok())
        .or_else(|| layer.prop("wrapWidth").and_then(|v| v.first().copied()))
        .unwrap_or(0.0);
    let align = layer.node.get("align").unwrap_or("center");
    let family_owned = layer.prop_text("fontFamily");
    let font_family = layer
        .node
        .get("font")
        .and_then(|v| v.split('?').next())
        .or(family_owned.as_deref())
        .unwrap_or("sans-serif");
    let Some(typeface) = resolve_typeface(font_family, layer.node.get("font")) else {
        return;
    };
    let font = skia_safe::Font::from_typeface(typeface, size);

    let lines: Vec<String> = if wrap_width > 0.0 {
        wrap_text(&text, &font, wrap_width)
    } else {
        text.split('\n').map(str::to_string).collect()
    };

    let line_height = size * 1.2;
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
        canvas, layer, &lines, opacity, blend, &font, size, wrap_w, align, start_y,
    );

    for (i, line) in lines.iter().enumerate() {
        let y = start_y + i as f32 * line_height;
        let (x_offset, paint) =
            create_text_paint(layer, opacity, blend, line, &font, align, wrap_w);
        canvas.draw_str(line, (x_offset, y), &font, &paint);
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
) -> (f32, Paint) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    if let Some(blend) = blend {
        paint.set_blend_mode(blend);
    }
    let line_width = font.measure_str(line, None).0;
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
) {
    let border = layer.node.child("border");
    let shadow = layer.node.child("shadow");
    if border.is_none() && shadow.is_none() {
        return;
    }
    let line_height = size * 1.2;
    for (i, line) in lines.iter().enumerate() {
        let y = start_y + i as f32 * line_height;
        let line_width = font.measure_str(line, None).0;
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
            canvas.draw_str(line, (x, y + blur * 0.25), font, &paint);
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
            canvas.draw_str(line, (x, y), font, &paint);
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
