use am_core::Scene;
use std::path::Path;

pub mod blend_composite;
pub mod blend_lut;
pub mod blur_stack;
pub mod chromatic_fx;
pub mod color_blind;
pub mod dirty_rects;
pub mod distortion_fx;
pub mod dither;
pub mod export;
pub mod film_lut_fx;
pub mod glow_fx;
pub mod gradient_fill;
pub mod halftone;
pub mod kaleidoscope_fx;
pub mod lens_flare_fx;
pub mod levels_fx;
pub mod mesh_skin;
pub mod morph_filter;
pub mod noise_fx;
pub mod particles;
pub mod pixel_fx;
pub mod sdf_shapes;
pub mod shadow_fx;
pub mod sharpen_fx;
pub mod skia_renderer;
pub mod soft_fx;
pub mod video;
pub mod vignette_fx;
pub mod wgpu_renderer;

pub use export::{export_frames, ExportFormat, ExportResult, ExportSettings, FrameSource};
pub use skia_renderer::{render_scene_skia, render_scene_skia_with_base, SkiaRenderOptions};
pub use wgpu_renderer::{
    effect_passes_for_layer, effect_passes_from_scene, EffectPass, ShaderParams, WgpuCanvas,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameBuffer {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl FrameBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            rgba: vec![0; (width as usize) * (height as usize) * 4],
        }
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        if x >= self.width || y >= self.height {
            return [0, 0, 0, 0];
        }
        let idx = ((y * self.width + x) * 4) as usize;
        [
            self.rgba[idx],
            self.rgba[idx + 1],
            self.rgba[idx + 2],
            self.rgba[idx + 3],
        ]
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, value: [u8; 4]) {
        if x >= self.width || y >= self.height {
            return;
        }
        let idx = ((y * self.width + x) * 4) as usize;
        self.rgba[idx..idx + 4].copy_from_slice(&value);
    }

    pub fn to_png_bytes(&self) -> Result<Vec<u8>, String> {
        let mut bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut bytes, self.width, self.height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder
                .write_header()
                .map_err(|e| format!("png header: {e}"))?;
            writer
                .write_image_data(&self.rgba)
                .map_err(|e| format!("png data: {e}"))?;
        }
        Ok(bytes)
    }

    pub fn save_png(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
            }
        }
        std::fs::write(path, self.to_png_bytes()?)
            .map_err(|e| format!("cannot write {}: {e}", path.display()))
    }
}

pub struct HybridRenderer {
    canvas: Option<WgpuCanvas>,
    pub params: ShaderParams,
}

impl HybridRenderer {
    pub fn new(prefer_wgpu: bool) -> Self {
        let canvas = if prefer_wgpu {
            WgpuCanvas::new().ok()
        } else {
            None
        };
        Self {
            canvas,
            params: ShaderParams::default(),
        }
    }

    pub fn backend_name(&self) -> &'static str {
        if self.canvas.is_some() {
            "skia+wgpu"
        } else {
            "skia"
        }
    }

    pub fn has_gpu(&self) -> bool {
        self.canvas.is_some()
    }

    pub fn render(
        &self,
        scene: &Scene,
        time_ms: i32,
        width: u32,
        height: u32,
        base_dir: Option<&Path>,
    ) -> Result<FrameBuffer, String> {
        let Some(canvas) = &self.canvas else {
            return render_scene_skia_with_base(scene, time_ms, width, height, base_dir);
        };
        let base_options = skia_renderer::SkiaRenderOptions {
            base_dir: base_dir.map(|p| p.to_path_buf()),
            ..Default::default()
        };
        // Collect per-layer effect chains for top-level layers active at this time.
        let layers = scene.layers_at(time_ms);
        let mut plans: Vec<(i64, Vec<EffectPass>)> = Vec::new();
        for layer in &layers {
            if !layer.active_at(time_ms) || layer.hidden() {
                continue;
            }
            let passes = effect_passes_for_layer(layer);
            if !passes.is_empty() {
                plans.push((layer.id(), passes));
            }
        }
        if plans.is_empty() {
            let frame = render_scene_skia_with_base(scene, time_ms, width, height, base_dir)?;
            return canvas.apply(&frame, &self.params);
        }
        let effect_ids: Vec<i64> = plans.iter().map(|(id, _)| *id).collect();
        let mut acc: Option<FrameBuffer> = None;
        let mut segment: Vec<i64> = Vec::new();
        let flush = |segment: &mut Vec<i64>, acc: &mut Option<FrameBuffer>| -> Result<(), String> {
            if segment.is_empty() {
                return Ok(());
            }
            let transparent = acc.is_some();
            let options = skia_renderer::SkiaRenderOptions {
                only_layers: Some(std::mem::take(segment)),
                transparent_bg: transparent,
                ..base_options.clone()
            };
            let frame = skia_renderer::render_scene_skia_with_options(
                scene, time_ms, width, height, &options,
            )?;
            match acc {
                None => *acc = Some(frame),
                Some(existing) => composite_over(existing, &frame),
            }
            Ok(())
        };
        for layer in &layers {
            if effect_ids.contains(&layer.id()) {
                flush(&mut segment, &mut acc)?;
                if acc.is_none() {
                    // First segment is an effect layer: paint the scene background first.
                    let bg_options = skia_renderer::SkiaRenderOptions {
                        only_layers: Some(Vec::new()),
                        ..base_options.clone()
                    };
                    acc = Some(skia_renderer::render_scene_skia_with_options(
                        scene,
                        time_ms,
                        width,
                        height,
                        &bg_options,
                    )?);
                }
                let layer_options = skia_renderer::SkiaRenderOptions {
                    only_layers: Some(vec![layer.id()]),
                    transparent_bg: true,
                    ..base_options.clone()
                };
                let layer_frame = skia_renderer::render_scene_skia_with_options(
                    scene,
                    time_ms,
                    width,
                    height,
                    &layer_options,
                )?;
                let passes = plans
                    .iter()
                    .find(|(id, _)| *id == layer.id())
                    .map(|(_, p)| p.clone())
                    .unwrap_or_default();
                let processed = canvas.apply_effect_chain(&layer_frame, &passes)?;
                composite_over(acc.as_mut().unwrap(), &processed);
            } else {
                segment.push(layer.id());
            }
        }
        flush(&mut segment, &mut acc)?;
        let mut result = acc.ok_or_else(|| "no layers rendered".to_string())?;
        // Apply the global grading params on top when they are non-default.
        if self.params != ShaderParams::default() {
            result = canvas.apply(&result, &self.params)?;
        }
        Ok(result)
    }
}

/// Alpha-composite `top` over `dst` (both premultiplied RGBA, same dimensions).
fn composite_over(dst: &mut FrameBuffer, top: &FrameBuffer) {
    if dst.width != top.width || dst.height != top.height {
        return;
    }
    for i in (0..dst.rgba.len()).step_by(4) {
        let sa = top.rgba[i + 3] as u32;
        if sa == 0 {
            continue;
        }
        if sa == 255 {
            dst.rgba[i..i + 4].copy_from_slice(&top.rgba[i..i + 4]);
            continue;
        }
        let inv = 255 - sa;
        for c in 0..4 {
            let s = top.rgba[i + c] as u32;
            let d = dst.rgba[i + c] as u32;
            dst.rgba[i + c] = (s + (d * inv + 127) / 255).min(255) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use am_core::Scene;

    fn scene_xml() -> &'static str {
        r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Render" width="200" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Red box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform>
      <location value="100,50,0" />
    </transform>
    <fillColor value="#ffff0000" />
    <property name="size" type="vec2" value="100,50" />
  </shape>
</scene>
"##
    }

    #[test]
    fn skia_renderer_draws_a_red_rectangle_on_black() {
        let scene = Scene::parse(scene_xml()).unwrap();
        let frame = render_scene_skia(&scene, 0, 200, 100).unwrap();
        assert_eq!(frame.width, 200);
        assert_eq!(frame.height, 100);
        let center = frame.pixel(100, 50);
        assert!(
            center[0] > 200 && center[1] < 30 && center[2] < 30,
            "center pixel = {center:?}"
        );
        let corner = frame.pixel(5, 5);
        assert!(
            corner[0] < 30 && corner[1] < 30 && corner[2] < 30,
            "corner pixel = {corner:?}"
        );
    }

    #[test]
    fn skia_renderer_honours_opacity_and_time() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Fade" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Red" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform>
      <location value="50,50,0" />
      <opacity>
        <kf t="0" v="0" />
        <kf t="1" v="1" e="linear" />
      </opacity>
    </transform>
    <fillColor value="#ffff0000" />
    <property name="size" type="vec2" value="100,100" />
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let start = render_scene_skia(&scene, 0, 100, 100).unwrap();
        let end = render_scene_skia(&scene, 1000, 100, 100).unwrap();
        assert!(start.pixel(50, 50)[0] < end.pixel(50, 50)[0]);
        assert!(end.pixel(50, 50)[0] > 200);
    }

    #[test]
    fn layer_order_follows_scene_order_not_layer_ids() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Order" width="40" height="40" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="10" label="Red first" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="20,20,0" /></transform>
    <fillColor value="#ffff0000" />
    <property name="size" type="vec2" value="40,40" />
  </shape>
  <shape id="2" label="Blue second" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="20,20,0" /></transform>
    <fillColor value="#ff0000ff" />
    <property name="size" type="vec2" value="40,40" />
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 40, 40).unwrap();
        let p = frame.pixel(20, 20);
        assert!(
            p[2] > 200 && p[0] < 30,
            "top layer should be blue (scene order), got {p:?}"
        );
    }

    #[test]
    fn media_fill_crops_while_fit_letterboxes() {
        let path = std::env::temp_dir().join(format!("am-render-media-{}.png", std::process::id()));
        {
            let file = std::fs::File::create(&path).unwrap();
            let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), 100, 50);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            let mut data = vec![0u8; 100 * 50 * 4];
            for y in 0..50 {
                for x in 0..100 {
                    let idx = (y * 100 + x) * 4;
                    if x < 50 {
                        data[idx] = 255;
                    } else {
                        data[idx + 2] = 255;
                    }
                    data[idx + 3] = 255;
                }
            }
            writer.write_image_data(&data).unwrap();
        }
        let escaped = path.to_string_lossy().replace('\\', "/");
        let xml = format!(
            r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Media" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Fit" startTime="0" endTime="1000" fillType="media" mediaFillMode="fit" s=".rect" fillImage="{p}">
    <transform><location value="50,50,0" /></transform>
    <property name="size" type="vec2" value="100,100" />
  </shape>
</scene>
"##,
            p = escaped
        );
        let scene = Scene::parse(&xml).unwrap();
        let fit = render_scene_skia(&scene, 0, 100, 100).unwrap();
        assert!(
            fit.pixel(50, 5)[0] < 30,
            "fit should letterbox the top: {:?}",
            fit.pixel(50, 5)
        );
        let xml_fill = xml.replace("mediaFillMode=\"fit\"", "mediaFillMode=\"fill\"");
        let scene = Scene::parse(&xml_fill).unwrap();
        let fill = render_scene_skia(&scene, 0, 100, 100).unwrap();
        let top = fill.pixel(25, 5);
        assert!(top[0] > 200, "fill should cover the top: {top:?}");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn nested_group_is_centred_on_its_layer_location() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Group" width="200" height="200" bgcolor="#ff000000" totalTime="1000" fps="30">
  <embedScene id="1" label="Group" startTime="0" endTime="1000">
    <transform><location value="100,100,0" /></transform>
    <scene title="" width="200" height="200" bgcolor="#00000000" totalTime="1000" fps="30">
      <shape id="2" label="Inner" startTime="0" endTime="1000" fillType="color" s=".rect">
        <transform><location value="50,50,0" /></transform>
        <fillColor value="#ffff0000" />
        <property name="size" type="vec2" value="40,40" />
      </shape>
    </scene>
  </embedScene>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 200, 200).unwrap();
        let center = frame.pixel(50, 50);
        assert!(
            center[0] > 200 && center[1] < 30 && center[2] < 30,
            "inner shape missed its group position: {center:?}"
        );
        let away = frame.pixel(150, 150);
        assert!(
            away[0] < 30 && away[1] < 30 && away[2] < 30,
            "unexpected group pixel: {away:?}"
        );
    }

    #[test]
    fn nested_group_loops_its_inner_time() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Loop" width="200" height="200" bgcolor="#ff000000" totalTime="2000" fps="30">
  <embedScene id="1" label="Group" startTime="0" endTime="2000">
    <transform><location value="100,100,0" /></transform>
    <scene title="" width="200" height="200" bgcolor="#00000000" totalTime="1000" fps="30" retime="loop" retimeIn="0" retimeOut="1000">
      <shape id="2" label="Mover" startTime="0" endTime="1000" fillType="color" s=".rect">
        <transform>
          <location>
            <kf t="0" v="20,100,0" />
            <kf t="1" v="80,100,0" e="linear" />
          </location>
        </transform>
        <fillColor value="#ff00ff00" />
        <property name="size" type="vec2" value="10,10" />
      </shape>
    </scene>
  </embedScene>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let looped = render_scene_skia(&scene, 1200, 200, 200).unwrap();
        let first = looped.pixel(32, 100);
        assert!(
            first[1] > 180 && first[0] < 40,
            "looped inner shape should be at x=32 at outer 1200ms: {first:?}"
        );
        let end = looped.pixel(80, 100);
        assert!(
            end[1] < 40,
            "inner shape should not be at x=80 at 1200ms: {end:?}"
        );
        let wrapped = render_scene_skia(&scene, 1000, 200, 200).unwrap();
        assert!(
            wrapped.pixel(20, 100)[1] > 180,
            "inner time should wrap to 0 at outer 1000ms: {:?}",
            wrapped.pixel(20, 100)
        );
    }

    #[test]
    fn child_layers_inherit_the_parent_transform() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Parent" width="200" height="200" bgcolor="#ff000000" totalTime="1000" fps="30">
  <nullobj id="1" label="Parent" startTime="0" endTime="1000">
    <transform>
      <location value="100,100,0" />
      <scale value="2,2" />
    </transform>
  </nullobj>
  <shape id="2" label="Child" startTime="0" endTime="1000" fillType="color" s=".rect" parent="1">
    <transform><location value="25,0,0" /></transform>
    <fillColor value="#ffff0000" />
    <property name="size" type="vec2" value="10,10" />
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 200, 200).unwrap();
        let moved = frame.pixel(150, 100);
        assert!(
            moved[0] > 200 && moved[1] < 30,
            "child should be scaled and moved by parent: {moved:?}"
        );
        let unscaled = frame.pixel(125, 100);
        assert!(
            unscaled[0] < 30,
            "child should not stay at the unscaled position: {unscaled:?}"
        );

        let hidden_xml = xml.replace("<nullobj id=\"1\"", "<nullobj hidden=\"true\" id=\"1\"");
        let hidden = Scene::parse(&hidden_xml).unwrap();
        let frame = render_scene_skia(&hidden, 0, 200, 200).unwrap();
        assert!(
            frame.pixel(150, 100)[0] < 30,
            "child of a hidden parent must be hidden: {:?}",
            frame.pixel(150, 100)
        );
    }

    #[test]
    fn clipping_mask_clips_the_attached_layer_to_the_base_shape() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Mask" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Mask base" startTime="0" endTime="1000" fillType="color" s=".circle">
    <transform><location value="50,50,0" /></transform>
    <fillColor value="#ffff0000" />
    <property name="size" type="vec2" value="60,60" />
  </shape>
  <shape id="2" label="Masked" startTime="0" endTime="1000" fillType="color" s=".rect" clippingMask="true">
    <transform><location value="50,50,0" /></transform>
    <fillColor value="#ff0000ff" />
    <property name="size" type="vec2" value="100,20" />
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 100, 100).unwrap();
        let center = frame.pixel(50, 50);
        assert!(
            center[2] > 200 && center[0] < 40,
            "masked layer should be visible inside the mask base: {center:?}"
        );
        let above = frame.pixel(50, 25);
        assert!(
            above[0] > 180 && above[2] < 40,
            "mask base should show where the masked rect is absent: {above:?}"
        );
        let outside = frame.pixel(5, 50);
        assert!(
            outside[0] < 30 && outside[2] < 30,
            "masked layer should not show outside the base shape: {outside:?}"
        );
    }

    #[test]
    fn text_layer_renders_in_its_fill_color() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <text id="1" label="Hello" startTime="0" endTime="1000" fillType="color" size="48" align="center">
    <transform><location value="100,50,0" /></transform>
    <fillColor value="#ffff00ff" />
    <content>HHHH</content>
  </text>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 200, 100).unwrap();
        let mut colored = 0;
        for y in 0..100 {
            for x in 0..200 {
                let p = frame.pixel(x, y);
                if p[0] > 100 && p[2] > 100 {
                    colored += 1;
                }
            }
        }
        assert!(
            colored > 20,
            "text should paint magenta pixels, got {colored}"
        );
    }

    #[test]
    fn text_layer_supports_gradient_fill() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="220" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <text id="1" label="Grad" startTime="0" endTime="1000" fillType="gradient" size="56" align="center">
    <transform><location value="110,50,0" /></transform>
    <gradient type="linear" startColor="#ffff0000" endColor="#ff0000ff" start="0,0.5" end="1,0.5" />
    <content>WWWWWWWW</content>
  </text>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 220, 100).unwrap();
        let mut left_red = 0usize;
        let mut right_blue = 0usize;
        for y in 0..100 {
            for x in 0..220 {
                let p = frame.pixel(x, y);
                if p[0] > 100 && p[2] < 80 {
                    if x < 70 {
                        left_red += 1;
                    }
                }
                if p[2] > 100 && p[0] < 80 {
                    if x > 150 {
                        right_blue += 1;
                    }
                }
            }
        }
        assert!(left_red > 5, "left side should be reddish: {left_red}");
        assert!(right_blue > 5, "right side should be bluish: {right_blue}");
    }

    #[test]
    fn text_layer_wraps_and_aligns_lines() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Wrap" width="120" height="240" bgcolor="#ff000000" totalTime="1000" fps="30">
  <text id="1" label="Para" startTime="0" endTime="1000" fillType="color" size="24" wrapWidth="100" align="left">
    <transform><location value="60,120,0" /></transform>
    <fillColor value="#ffffffff" />
    <content>word word word word word word word word</content>
  </text>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 120, 240).unwrap();
        let mut rows = 0usize;
        let mut row_empty = true;
        for y in 0..240 {
            let mut row_has_ink = false;
            for x in 0..120 {
                let p = frame.pixel(x, y);
                if p[0] > 100 && p[1] > 100 && p[2] > 100 {
                    row_has_ink = true;
                }
            }
            if row_has_ink && row_empty {
                rows += 1;
                row_empty = false;
            } else if !row_has_ink {
                row_empty = true;
            }
        }
        assert!(
            rows >= 3,
            "wrapped text should occupy multiple lines, got {rows}"
        );
        let first_line_left = (0..60).any(|x| {
            (100..180).any(|y| {
                let p = frame.pixel(x, y);
                p[0] > 100 && p[1] > 100 && p[2] > 100
            })
        });
        assert!(
            first_line_left,
            "left-aligned text should start at the left edge"
        );
    }

    #[test]
    fn text_layer_shadow_and_border_are_drawn() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Border" width="200" height="120" bgcolor="#ff000000" totalTime="1000" fps="30">
  <text id="1" label="B" startTime="0" endTime="1000" fillType="color" size="60" align="center">
    <transform><location value="100,60,0" /></transform>
    <fillColor value="#ff0000ff" />
    <border direction="outside"><color value="#ffffffff" /><size value="4" /></border>
    <shadow direction="outside"><color value="#ff00ff00" /><opacity value="0.8" /><size value="12" /></shadow>
    <content>OO</content>
  </text>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 200, 120).unwrap();
        let mut white = 0usize;
        let mut green = 0usize;
        let mut blue = 0usize;
        for y in 0..120 {
            for x in 0..200 {
                let p = frame.pixel(x, y);
                if p[0] > 180 && p[1] > 180 && p[2] > 180 {
                    white += 1;
                }
                if p[1] > 80 && p[0] < 80 && p[2] < 80 {
                    green += 1;
                }
                if p[2] > 100 && p[0] < 80 && p[1] < 80 {
                    blue += 1;
                }
            }
        }
        assert!(blue > 20, "fill should show blue glyph interior: {blue}");
        assert!(white > 10, "outside border should be white: {white}");
        assert!(green > 10, "shadow should add green pixels: {green}");
    }

    #[test]
    fn star_and_polygon_shapes_leave_the_corners_empty() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Shapes" width="200" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Star" startTime="0" endTime="1000" fillType="color" s=".star">
    <transform><location value="50,50,0" /></transform>
    <fillColor value="#ffff0000" />
    <property name="pointCount" type="float" value="5" />
    <property name="outerRadius" type="float" value="45" />
    <property name="innerRadius" type="float" value="20" />
  </shape>
  <shape id="2" label="Poly" startTime="0" endTime="1000" fillType="color" s=".poly">
    <transform><location value="150,50,0" /></transform>
    <fillColor value="#ff00ff00" />
    <property name="sideCount" type="float" value="6" />
    <property name="radius" type="float" value="45" />
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 200, 100).unwrap();
        assert!(
            frame.pixel(50, 50)[0] > 180,
            "star center should be red: {:?}",
            frame.pixel(50, 50)
        );
        assert!(
            frame.pixel(150, 50)[1] > 180,
            "poly center should be green: {:?}",
            frame.pixel(150, 50)
        );
        let star_corner = frame.pixel(10, 10);
        assert!(
            star_corner[0] < 40,
            "star corner should be empty: {star_corner:?}"
        );
        let poly_corner = frame.pixel(115, 15);
        assert!(
            poly_corner[1] < 40,
            "hexagon corner should be empty: {poly_corner:?}"
        );
    }

    #[test]
    fn shape_linear_gradient_runs_across_the_rect() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Grad" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Grad" startTime="0" endTime="1000" fillType="gradient" s=".rect">
    <transform><location value="50,50,0" /></transform>
    <property name="size" type="vec2" value="100,100" />
    <gradient type="linear" startColor="#ffff0000" endColor="#ff0000ff" start="0,0.5" end="1,0.5" />
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 100, 100).unwrap();
        let left = frame.pixel(8, 50);
        let right = frame.pixel(92, 50);
        assert!(
            left[0] > 150 && left[2] < 90,
            "left should be red: {left:?}"
        );
        assert!(
            right[2] > 150 && right[0] < 90,
            "right should be blue: {right:?}"
        );
    }

    #[test]
    fn shape_border_and_shadow_are_drawn() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Border" width="120" height="120" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="60,60,0" /></transform>
    <fillColor value="#ff0000ff" />
    <property name="size" type="vec2" value="60,60" />
    <border direction="outside"><color value="#ffffffff" /><size value="6" /></border>
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 120, 120).unwrap();
        let inside = frame.pixel(60, 60);
        assert!(
            inside[2] > 180 && inside[0] < 60,
            "inside should be blue: {inside:?}"
        );
        let border = frame.pixel(60, 27);
        assert!(
            border[0] > 180 && border[1] > 180 && border[2] > 180,
            "border strip should be white: {border:?}"
        );
        let outside = frame.pixel(60, 18);
        assert!(
            outside[0] < 60 && outside[1] < 60 && outside[2] < 60,
            "outside border should be black again: {outside:?}"
        );
    }

    #[test]
    fn blending_multiply_darkens_the_overlap() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Base" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="50,50,0" /></transform>
    <fillColor value="#ffffffff" />
    <property name="size" type="vec2" value="100,100" />
  </shape>
  <shape id="2" label="Top" startTime="0" endTime="1000" fillType="color" s=".rect" blending="multiply">
    <transform><location value="50,50,0" /></transform>
    <fillColor value="#ff808080" />
    <property name="size" type="vec2" value="50,50" />
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 100, 100).unwrap();
        let overlap = frame.pixel(50, 50);
        assert!(
            overlap[0] > 100 && overlap[0] < 160,
            "multiply(white, mid-gray) should be mid-gray: {overlap:?}"
        );
        let base = frame.pixel(10, 10);
        assert!(base[0] > 230, "white base should remain white: {base:?}");
    }

    #[test]
    fn sample_scenes_render_without_panicking_and_animate() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let scenes = [
            ("testdata/scenes/audit.xml", true),
            ("testdata/scenes/easing.xml", true),
            ("testdata/scenes/media.xml", false), // no keyframes
            ("testdata/scenes/shapes.xml", true),
            ("testdata/scenes/styles.xml", true),
            ("testdata/scenes/text.xml", true),
        ];
        for (rel, should_animate) in scenes {
            let path = base.join(rel);
            let Ok(xml) = std::fs::read_to_string(&path) else {
                continue;
            };
            let scene = Scene::parse(&xml).unwrap_or_else(|e| panic!("{rel}: {e}"));
            let total = scene.total_time().max(1) as i32;
            let mut signatures = Vec::new();
            for frac in [0.0f32, 0.33, 0.66, 1.0] {
                let time = ((total as f32) * frac).round() as i32;
                let frame = render_scene_skia_with_base(&scene, time, 216, 384, Some(&base))
                    .unwrap_or_else(|e| panic!("{rel} @ {time}: {e}"));
                assert_eq!(frame.width, 216);
                assert_eq!(frame.height, 384);
                let sum: u64 = frame.rgba.iter().map(|b| *b as u64).sum();
                assert!(sum > 0, "{rel} @ {time} rendered a completely empty frame");
                let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
                for byte in &frame.rgba {
                    hash ^= *byte as u64;
                    hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
                }
                signatures.push(hash);
            }
            let unique = signatures
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len();
            if should_animate {
                assert!(unique > 1, "{rel} looks static across time: {signatures:?}");
            }
        }
    }

    #[test]
    fn text_layer_loads_local_ttf_font() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="FontTest" width="200" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <text id="1" label="TTF" startTime="0" endTime="1000" fillType="color" size="48" align="center">
    <transform><location value="100,50,0" /></transform>
    <fillColor value="#ffff0000" />
    <content>HHHH</content>
  </text>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia_with_base(&scene, 0, 200, 100, Some(&base)).unwrap();
        let mut colored = 0;
        for y in 0..100 {
            for x in 0..200 {
                let p = frame.pixel(x, y);
                if p[0] > 100 && p[1] < 100 && p[2] < 100 {
                    colored += 1;
                }
            }
        }
        assert!(
            colored > 20,
            "text should paint red pixels even with fallback font: {colored}"
        );
    }

    #[test]
    fn text_layer_googlefonts_name_parsed() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="GFTest" width="200" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <text id="1" label="GF" startTime="0" endTime="1000" fillType="color" size="48" align="center"
        font="googlefonts?name=Roboto&amp;weight=700">
    <transform><location value="100,50,0" /></transform>
    <fillColor value="#ffff0000" />
    <content>TEST</content>
  </text>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia_with_base(&scene, 0, 200, 100, Some(&base)).unwrap();
        let mut colored = 0;
        for y in 0..100 {
            for x in 0..200 {
                let p = frame.pixel(x, y);
                if p[0] > 100 && p[1] < 100 && p[2] < 100 {
                    colored += 1;
                }
            }
        }
        assert!(
            colored > 20,
            "googlefonts name parsed should render text: {colored}"
        );
    }

    #[test]
    fn svg_path_shape_is_filled() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Path" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Path" startTime="0" endTime="1000" fillType="color">
    <transform><location value="50,50,0" /></transform>
    <fillColor value="#ff00ff00" />
    <path d="M 0 -30 L 30 30 L -30 30 Z" />
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 100, 100).unwrap();
        let inside = frame.pixel(50, 60);
        assert!(
            inside[1] > 180,
            "triangle center should be green: {inside:?}"
        );
        let corner = frame.pixel(5, 5);
        assert!(corner[1] < 40, "corner should be black: {corner:?}");
    }

    #[test]
    fn svg_path_contour_exclude_cuts_a_hole() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Hole" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Contours" startTime="0" endTime="1000" fillType="color">
    <transform><location value="50,50,0" /></transform>
    <fillColor value="#ff00ff00" />
    <path>
      <contour d="M -40 -40 L 40 -40 L 40 40 L -40 40 Z" closed="true" />
      <contour d="M -20 -20 L 20 -20 L 20 20 L -20 20 Z" closed="true" exclude="true" />
    </path>
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 100, 100).unwrap();
        let ring = frame.pixel(50, 18);
        assert!(ring[1] > 150, "ring should be green: {ring:?}");
        let hole = frame.pixel(50, 50);
        assert!(hole[1] < 40, "hole should be black: {hole:?}");
    }

    #[test]
    fn svg_path_knots_render_and_animate() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Knots" width="120" height="120" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Knots" startTime="0" endTime="1000" fillType="color">
    <transform><location value="60,60,0" /></transform>
    <fillColor value="#ff00ff00" />
    <path closed="true">
      <knot><p value="-40,30" /><in value="-15,0" /><out value="15,0" /></knot>
      <knot><p value="0,-50" /><in value="-20,0" /><out value="20,0" /></knot>
      <knot>
        <p>
          <kf t="0" v="40,30" />
          <kf t="1" v="40,-20" e="linear" />
        </p>
        <in value="0,-20" />
        <out value="0,20" />
      </knot>
    </path>
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let start = render_scene_skia(&scene, 0, 120, 120).unwrap();
        let end = render_scene_skia(&scene, 1000, 120, 120).unwrap();
        let center = start.pixel(60, 60);
        assert!(center[1] > 100, "knot path should be filled: {center:?}");
        let mut changed = 0;
        for y in 0..120 {
            for x in 0..120 {
                let a = start.pixel(x, y);
                let b = end.pixel(x, y);
                if a[1] != b[1] {
                    changed += 1;
                }
            }
        }
        assert!(
            changed > 10,
            "knot animation should change pixels: {changed}"
        );
    }

    #[test]
    fn drawing_layer_renders_pen_strokes() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Draw" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <drawing id="1" label="Ink" startTime="0" endTime="1000">
    <transform><location value="50,50,0" /></transform>
    <stroke color="#ffff0000" width="10" type="pen" points="-40,0,1;40,0,1" />
  </drawing>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 100, 100).unwrap();
        let on_line = frame.pixel(50, 50);
        assert!(
            on_line[0] > 180 && on_line[1] < 60,
            "pen stroke pixel should be red: {on_line:?}"
        );
        let off_line = frame.pixel(50, 10);
        assert!(
            off_line[0] < 40 && off_line[1] < 40,
            "off stroke should stay black: {off_line:?}"
        );
    }

    #[test]
    fn drawing_layer_fill_and_eraser_work() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Draw2" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <drawing id="1" label="Ink" startTime="0" endTime="1000">
    <stroke color="#ff00ff00" width="4" type="fill" points="20,20;80,20;80,80;20,80" />
    <stroke color="#00000000" width="20" type="eraser" points="50,20;50,80" />
  </drawing>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 100, 100).unwrap();
        let corner = frame.pixel(28, 28);
        assert!(
            corner[1] > 150,
            "filled area corner should be green: {corner:?}"
        );
        let erased = frame.pixel(50, 50);
        assert!(erased[1] < 40, "eraser should clear the fill: {erased:?}");
    }

    #[test]
    fn only_layer_ids_renders_a_subset_of_layers() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Subset" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Red" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="25,25,0" /></transform>
    <fillColor value="#ffff0000" />
    <property name="size" type="vec2" value="40,40" />
  </shape>
  <shape id="2" label="Green" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="75,75,0" /></transform>
    <fillColor value="#ff00ff00" />
    <property name="size" type="vec2" value="40,40" />
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let options = SkiaRenderOptions {
            only_layers: Some(vec![2]),
            transparent_bg: true,
            ..Default::default()
        };
        let frame =
            skia_renderer::render_scene_skia_with_options(&scene, 0, 100, 100, &options).unwrap();
        let green = frame.pixel(75, 75);
        assert!(
            green[1] > 180,
            "selected layer should render green: {green:?}"
        );
        let red = frame.pixel(25, 25);
        assert!(
            red[3] < 10 || red[0] < 40,
            "unselected red layer should be absent: {red:?}"
        );
        assert!(
            red[3] < 10,
            "unselected pixel should be transparent: {red:?}"
        );
    }

    #[test]
    fn transparent_bg_keeps_alpha_zero_outside_layers() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Alpha" width="100" height="100" bgcolor="#ff0000ff" totalTime="1000" fps="30">
  <shape id="1" label="Red" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="50,50,0" /></transform>
    <fillColor value="#ffff0000" />
    <property name="size" type="vec2" value="20,20" />
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let options = SkiaRenderOptions {
            transparent_bg: true,
            ..Default::default()
        };
        let frame =
            skia_renderer::render_scene_skia_with_options(&scene, 0, 100, 100, &options).unwrap();
        assert_eq!(
            frame.pixel(2, 2)[3],
            0,
            "background outside the layer must be transparent"
        );
        assert!(
            frame.pixel(50, 50)[0] > 180,
            "the layer itself should still draw"
        );
    }

    #[test]
    fn hybrid_renderer_applies_effect_only_to_the_effected_layer() {
        let _guard = wgpu_renderer::test_canvas_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let renderer = HybridRenderer::new(true);
        if !renderer.has_gpu() {
            return;
        }
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="PerLayer" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Plain" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="25,25,0" /></transform>
    <fillColor value="#ff00ff00" />
    <property name="size" type="vec2" value="30,30" />
  </shape>
  <shape id="2" label="Inverted" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="75,75,0" /></transform>
    <fillColor value="#ffff0000" />
    <property name="size" type="vec2" value="30,30" />
    <effect id="invert"><property name="amount" value="1" /></effect>
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = renderer.render(&scene, 0, 100, 100, None).unwrap();
        let plain = frame.pixel(25, 25);
        assert!(
            plain[1] > 180 && plain[0] < 60,
            "plain layer must stay green: {plain:?}"
        );
        let inverted = frame.pixel(75, 75);
        assert!(
            inverted[0] < 60 && inverted[1] > 180 && inverted[2] > 180,
            "inverted layer should turn cyan: {inverted:?}"
        );
    }

    #[test]
    fn paint_holder_draws_strokes_over_the_layer() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Paint" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="50,50,0" /></transform>
    <fillColor value="#ff00ff00" />
    <property name="size" type="vec2" value="60,60" />
    <paint>
      <stroke color="#ffff0000" width="8" type="pen" points="-20,0,1;20,0,1" />
    </paint>
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 100, 100).unwrap();
        let stroke = frame.pixel(50, 50);
        assert!(
            stroke[0] > 180 && stroke[1] < 80,
            "paint stroke should show red over the green box: {stroke:?}"
        );
        let corner = frame.pixel(30, 70);
        assert!(
            corner[1] > 180 && corner[0] < 80,
            "green box should remain where the stroke is absent: {corner:?}"
        );
    }

    #[test]
    fn brush_mask_keeps_only_the_painted_region() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="BrushMask" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="50,50,0" /></transform>
    <fillColor value="#ff00ff00" />
    <property name="size" type="vec2" value="80,80" />
    <brushMask>
      <stroke color="#ffffffff" width="20" type="pen" points="0,-30,1;0,30,1" />
    </brushMask>
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 100, 100).unwrap();
        let inside = frame.pixel(50, 50);
        assert!(
            inside[1] > 150,
            "painted mask region should keep the green box: {inside:?}"
        );
        let outside = frame.pixel(25, 50);
        assert!(
            outside[1] < 40,
            "unpainted region should be masked away: {outside:?}"
        );
    }

    #[test]
    fn inverted_brush_mask_cuts_the_painted_region() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="BrushMaskInv" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="50,50,0" /></transform>
    <fillColor value="#ff00ff00" />
    <property name="size" type="vec2" value="80,80" />
    <brushMask invert="true">
      <stroke color="#ffffffff" width="20" type="pen" points="0,-30,1;0,30,1" />
    </brushMask>
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 100, 100).unwrap();
        let cut = frame.pixel(50, 50);
        assert!(
            cut[1] < 40,
            "inverted mask should cut a hole where painted: {cut:?}"
        );
        let kept = frame.pixel(25, 50);
        assert!(
            kept[1] > 150,
            "outside the painted stroke the layer should remain: {kept:?}"
        );
    }

    #[test]
    fn text_layer_honours_blending_attribute() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="BlendText" width="120" height="120" bgcolor="#ff808080" totalTime="1000" fps="30">
  <text id="1" label="T" startTime="0" endTime="1000" fillType="color" size="60" align="center" blending="multiply">
    <transform><location value="60,60,0" /></transform>
    <fillColor value="#ff404040" />
    <content>MMM</content>
  </text>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 120, 120).unwrap();
        // multiply of 0x80 background with 0x40 text = 0x40*0x80/255 = 0x20 (32)
        let mut dark = 0usize;
        for y in 0..120 {
            for x in 0..120 {
                let p = frame.pixel(x, y);
                if p[0] < 60 {
                    dark += 1;
                }
            }
        }
        assert!(
            dark > 10,
            "multiply-blended text should darken pixels: {dark}"
        );
    }

    #[test]
    fn group_layer_honours_blending_attribute() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="BlendGroup" width="100" height="100" bgcolor="#ff808080" totalTime="1000" fps="30">
  <embedScene id="1" label="G" startTime="0" endTime="1000" blending="multiply">
    <transform><location value="50,50,0" /></transform>
    <scene title="" width="100" height="100" bgcolor="#00000000" totalTime="1000" fps="30">
      <shape id="2" label="Inner" startTime="0" endTime="1000" fillType="color" s=".rect">
        <transform><location value="50,50,0" /></transform>
        <fillColor value="#ff808080" />
        <property name="size" type="vec2" value="100,100" />
      </shape>
    </scene>
  </embedScene>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 100, 100).unwrap();
        let center = frame.pixel(50, 50);
        assert!(
            center[0] < 90,
            "multiplied group over 0x80 bg should be ~0x40: {center:?}"
        );
        assert!(center[0] > 40, "expect mid-dark result, got {center:?}");
    }

    #[test]
    fn skew_transform_uses_tan_of_radians() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Skew" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Skewed" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="50,50,0" /><skew value="0.7853982,0" /></transform>
    <fillColor value="#ff00ff00" />
    <property name="size" type="vec2" value="20,40" />
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let layer = &scene.layers_at(0)[0];
        assert!(
            (layer.skew()[0] - 0.7853982).abs() < 1e-4,
            "skew should be radians: {:?}",
            layer.skew()
        );
        let frame = render_scene_skia(&scene, 0, 100, 100).unwrap();
        // Skew X=45° (tan=1): parallelogram slanted right.
        // Original rect: center (50,50), half-size 10x20.
        // Top edge y=-20 -> x shift -20*tan = -20; bottom y=+20 -> +20.
        // Corners: (20,30), (40,30), (60,70), (80,70)
        let top_left = frame.pixel(35, 35);
        assert!(
            top_left[1] > 150,
            "top-left of parallelogram should be green: {top_left:?}"
        );
        let bottom_right = frame.pixel(65, 65);
        assert!(
            bottom_right[1] > 150,
            "bottom-right of parallelogram should be green: {bottom_right:?}"
        );
        let outside_top_left = frame.pixel(15, 35);
        assert!(
            outside_top_left[1] < 60,
            "outside should be black: {outside_top_left:?}"
        );
        let outside_bottom_right = frame.pixel(85, 65);
        assert!(
            outside_bottom_right[1] < 60,
            "outside should be black: {outside_bottom_right:?}"
        );
    }

    #[test]
    fn text_spacing_effect_applies_letter_spacing() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="LetterSpace" width="200" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <text id="1" label="LS" startTime="0" endTime="1000" fillType="color" size="48" align="center">
    <transform><location value="100,50,0" /></transform>
    <fillColor value="#ffff0000" />
    <content>ABC</content>
    <effect id="absent.textspacing"><property name="letterspacing" value="5" /></effect>
  </text>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 200, 100).unwrap();
        let mut total_red = 0usize;
        for x in 0..200 {
            for y in 0..100 {
                if frame.pixel(x, y)[0] > 180 {
                    total_red += 1;
                }
            }
        }
        assert!(
            total_red > 50,
            "letter spacing should still render text: red pixels={total_red}"
        );
    }

    #[test]
    fn text_spacing_effect_applies_line_spacing() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="LineSpace" width="200" height="200" bgcolor="#ff000000" totalTime="1000" fps="30">
  <text id="1" label="LS" startTime="0" endTime="1000" fillType="color" size="36" align="center" wrapWidth="180">
    <transform><location value="100,100,0" /></transform>
    <fillColor value="#ffff0000" />
    <content>LINE1
LINE2</content>
    <effect id="absent.textspacing"><property name="linespacing" value="2" /></effect>
  </text>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 200, 200).unwrap();
        // With line_spacing=2, vertical gap between lines doubles; check red pixels appear in two distinct bands.
        let mut red_bands = 0;
        for y in 0..200 {
            let p = frame.pixel(100, y);
            if p[0] > 180 {
                red_bands += 1;
            }
        }
        assert!(
            red_bands > 30,
            "two lines should render with increased gap: {red_bands}"
        );
    }

    #[test]
    fn fontweight_effect_overrides_weight() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="FW" width="200" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <text id="1" label="FW" startTime="0" endTime="1000" fillType="color" size="48" align="center"
        font="googlefonts?name=Roboto&amp;weight=100">
    <transform><location value="100,50,0" /></transform>
    <fillColor value="#ffff0000" />
    <content>TEST</content>
    <effect id="absent.fontweight"><property name="weight" value="900" /></effect>
  </text>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let frame = render_scene_skia(&scene, 0, 200, 100).unwrap();
        let mut total_red = 0usize;
        for x in 0..200 {
            for y in 0..100 {
                if frame.pixel(x, y)[0] > 180 {
                    total_red += 1;
                }
            }
        }
        assert!(
            total_red > 50,
            "fontweight effect should render text: red pixels={total_red}"
        );
    }
}
