use crate::FrameBuffer;
use am_core::{Layer, Scene};
use skia_safe::{
    canvas::SrcRectConstraint, surfaces, Color, Data, FilterMode, Image, MipmapMode, Paint,
    PaintStyle, RRect, Rect, SamplingOptions, Surface,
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
    for layer in &layers {
        if !layer.active_at(time_ms) || layer.hidden() {
            continue;
        }
        if matches!(layer.kind(), "audio" | "camera" | "light" | "nullobj") {
            continue;
        }
        draw_layer(canvas, layer, options);
    }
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

fn draw_layer(canvas: &skia_safe::Canvas, layer: &Layer, options: &SkiaRenderOptions) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Fill);
    let opacity = layer.opacity();
    let sigma = layer.effect_blur_sigma();
    if sigma > 0.0 {
        if let Some(filter) =
            skia_safe::MaskFilter::blur(skia_safe::BlurStyle::Normal, sigma * 0.5, None)
        {
            paint.set_mask_filter(filter);
        }
    }
    if layer.kind() == "text" && options.draw_text {
        draw_text_layer(canvas, layer, opacity);
        return;
    }
    let [w, h] = layer.size();
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let loc = layer.location();
    let pivot = layer.pivot();
    let scale = layer.scale();
    let rotation = layer.rotation();
    let skew = layer.skew();
    canvas.save();
    canvas.translate((loc[0], loc[1]));
    if rotation != 0.0 {
        canvas.rotate(rotation, None);
    }
    if skew[0] != 0.0 || skew[1] != 0.0 {
        canvas.skew((skew[0].to_radians(), skew[1].to_radians()));
    }
    canvas.scale((scale[0], scale[1]));
    canvas.translate((-pivot[0], -pivot[1]));

    let rect = Rect::from_xywh(-w * 0.5, -h * 0.5, w, h);
    let shape = layer.shape();
    if layer.fill_type() == "media" {
        if let Some(rel) = layer.fill_image() {
            if let Some(image) = load_image(rel, options.base_dir.as_deref()) {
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
                canvas.restore();
                return;
            }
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
    canvas.restore();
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

fn load_image(rel: &str, base_dir: Option<&Path>) -> Option<Image> {
    let path = match base_dir {
        Some(base) if !Path::new(rel).is_absolute() => base.join(rel),
        _ => std::path::PathBuf::from(rel),
    };
    let bytes = std::fs::read(path).ok()?;
    Image::from_encoded(Data::new_copy(&bytes))
}

fn draw_text_layer(canvas: &skia_safe::Canvas, layer: &Layer, opacity: f32) {
    let text = layer.prop_text("text").unwrap_or_else(|| layer.label());
    if text.is_empty() {
        return;
    }
    let size = layer
        .prop("fontSize")
        .and_then(|v| v.first().copied())
        .unwrap_or(48.0)
        .max(4.0);
    let Some(typeface) = skia_safe::FontMgr::default()
        .match_family_style("sans-serif", skia_safe::FontStyle::default())
    else {
        return;
    };
    let font = skia_safe::Font::from_typeface(typeface, size);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    let (a, r, g, b) = am_core::color::argb_channels(layer.fill_color());
    let alpha = ((opacity * (a as f32 / 255.0)) * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    paint.set_color(Color::from_argb(alpha, r, g, b));
    let loc = layer.location();
    canvas.save();
    canvas.translate((loc[0], loc[1]));
    canvas.rotate(layer.rotation(), None);
    canvas.scale((layer.scale()[0], layer.scale()[1]));
    canvas.draw_str(&text, (-size * 0.5, size * 0.3), &font, &paint);
    canvas.restore();
}
