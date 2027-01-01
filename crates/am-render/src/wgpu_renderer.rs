use crate::FrameBuffer;
use am_core::Scene;
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Uniforms {
    data: [[f32; 4]; 4],
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShaderParams {
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub vignette: f32,
    pub blur: f32,
}

impl Default for ShaderParams {
    fn default() -> Self {
        Self {
            brightness: 1.0,
            contrast: 1.0,
            saturation: 1.0,
            vignette: 0.0,
            blur: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EffectPass {
    Blur {
        radius: f32,
    },
    Glow {
        radius: f32,
        strength: f32,
        threshold: f32,
    },
    Grade {
        brightness: f32,
        contrast: f32,
        saturation: f32,
        vignette: f32,
    },
    Chromatic {
        offset: f32,
    },
    Pixelate {
        size: f32,
    },
    Hue {
        degrees: f32,
    },
    Invert {
        amount: f32,
    },
}

pub fn effect_passes_from_scene(scene: &Scene, time_ms: i32) -> Vec<EffectPass> {
    let mut passes = Vec::new();
    for layer in scene.layers_at(time_ms) {
        if !layer.active_at(time_ms) || layer.hidden() {
            continue;
        }
        if matches!(layer.kind(), "audio" | "camera" | "light" | "nullobj") {
            continue;
        }
        for effect in layer.effects() {
            if effect.get("hidden") == Some("true") {
                continue;
            }
            let id = effect.get("id").unwrap_or("");
            match id {
                "blur"
                | "absent.blur"
                | "boxblur"
                | "absent.boxblur"
                | "gaussianblur"
                | "absent.gaussianblur" => {
                    let strength = layer.effect_prop(effect, "strength", 10.0).max(0.0);
                    let radius = (strength * 0.25).clamp(0.0, 96.0);
                    if radius > 0.05 {
                        passes.push(EffectPass::Blur { radius });
                    }
                }
                "softglow" | "absent.softglow" | "glow" | "absent.glow" | "deepglow"
                | "lightglow" => {
                    let blur = layer
                        .effect_prop_text(effect, "blur")
                        .or_else(|| layer.effect_prop_text(effect, "radius"))
                        .or_else(|| layer.effect_prop_text(effect, "diffusion"))
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(20.0);
                    let strength = layer
                        .effect_prop_text(effect, "intensity")
                        .or_else(|| layer.effect_prop_text(effect, "strength"))
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(0.6)
                        .clamp(0.0, 4.0);
                    let threshold = layer
                        .effect_prop(effect, "threshold", 0.35)
                        .clamp(0.0, 0.99);
                    let radius = (blur * 0.25).clamp(0.0, 96.0);
                    if strength > 0.01 && radius > 0.05 {
                        passes.push(EffectPass::Glow {
                            radius,
                            strength,
                            threshold,
                        });
                    }
                }
                "brightnesscontrast" | "absent.brightnesscontrast" => {
                    let brightness = 1.0 + layer.effect_prop(effect, "brightness", 0.1);
                    let contrast =
                        (1.0 + layer.effect_prop(effect, "contrast", 0.3)).clamp(0.0, 8.0);
                    passes.push(EffectPass::Grade {
                        brightness,
                        contrast,
                        saturation: 1.0,
                        vignette: 0.0,
                    });
                }
                "saturationvibrance" | "absent.saturationvibrance" => {
                    let saturation =
                        (1.0 + layer.effect_prop(effect, "saturation", 0.0)).clamp(0.0, 4.0);
                    passes.push(EffectPass::Grade {
                        brightness: 1.0,
                        contrast: 1.0,
                        saturation,
                        vignette: 0.0,
                    });
                }
                "vignette" | "absent.vignette" => {
                    let vignette = layer.effect_prop(effect, "strength", 0.8).clamp(0.0, 1.0);
                    passes.push(EffectPass::Grade {
                        brightness: 1.0,
                        contrast: 1.0,
                        saturation: 1.0,
                        vignette,
                    });
                }
                "hueshift" | "absent.hueshift" => {
                    let degrees = layer.effect_prop(effect, "hue", 0.0);
                    if degrees.abs() > 0.01 {
                        passes.push(EffectPass::Hue { degrees });
                    }
                }
                "huesaturation" | "absent.huesaturation" => {
                    let degrees = layer.effect_prop(effect, "hue", 0.0);
                    if degrees.abs() > 0.01 {
                        passes.push(EffectPass::Hue { degrees });
                    }
                    let saturation =
                        (1.0 + layer.effect_prop(effect, "saturation", 0.0)).clamp(0.0, 4.0);
                    if (saturation - 1.0).abs() > 0.001 {
                        passes.push(EffectPass::Grade {
                            brightness: 1.0,
                            contrast: 1.0,
                            saturation,
                            vignette: 0.0,
                        });
                    }
                }
                "invert" | "absent.invert" => {
                    let amount = layer.effect_prop(effect, "amount", 1.0).clamp(0.0, 1.0);
                    if amount > 0.001 {
                        passes.push(EffectPass::Invert { amount });
                    }
                }
                "pixelate" | "absent.pixelate" => {
                    let size = layer
                        .effect_prop_text(effect, "blockSize")
                        .or_else(|| layer.effect_prop_text(effect, "cellSize"))
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(20.0)
                        .clamp(1.0, 256.0);
                    if size > 1.01 {
                        passes.push(EffectPass::Pixelate { size });
                    }
                }
                "mosaic" | "absent.mosaic" => {
                    let size = layer
                        .effect_prop_text(effect, "cellSize")
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(20.0)
                        .clamp(1.0, 256.0);
                    if size > 1.01 {
                        passes.push(EffectPass::Pixelate { size });
                    }
                }
                "chromaticzoomblur"
                | "absent.chromaticzoomblur"
                | "chromaticaberration"
                | "absent.chromaticaberration" => {
                    let amount = layer
                        .effect_prop_text(effect, "aberration")
                        .or_else(|| layer.effect_prop_text(effect, "amount"))
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(0.0);
                    let offset = (amount * 20.0).clamp(0.0, 96.0);
                    if offset > 0.05 {
                        passes.push(EffectPass::Chromatic { offset });
                    }
                }
                _ => {}
            }
        }
    }
    passes
}

const COMMON_WGSL: &str = r#"
struct Uniforms {
    data: array<vec4<f32>, 4>,
};
@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var<uniform> u: Uniforms;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VsOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0)
    );
    var uvs = array<vec2<f32>, 3>(
        vec2<f32>(0.0, 1.0),
        vec2<f32>(2.0, 1.0),
        vec2<f32>(0.0, -1.0)
    );
    var out: VsOut;
    out.pos = vec4<f32>(positions[index], 0.0, 1.0);
    out.uv = uvs[index];
    return out;
}

fn sample_at(uv: vec2<f32>) -> vec4<f32> {
    return textureSample(tex, samp, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)));
}
"#;

const GRADE_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let c = sample_at(in.uv);
    var rgb = c.rgb;
    rgb = (rgb - vec3<f32>(0.5)) * u.data[0].y + vec3<f32>(0.5);
    let gray = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    rgb = mix(vec3<f32>(gray), rgb, u.data[0].z);
    rgb = rgb * u.data[0].x;
    let centered = in.uv - vec2<f32>(0.5, 0.5);
    let edge = 1.0 - u.data[0].w * dot(centered, centered) * 2.0;
    rgb = rgb * clamp(edge, 0.0, 1.0);
    return vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), c.a);
}
"#;

const BLUR_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let radius = max(u.data[1].x, 0.0);
    let dir = u.data[1].yz;
    let size = max(u.data[3].xy, vec2<f32>(1.0));
    let step = dir * radius / size;
    var sum = sample_at(in.uv) * 0.18;
    sum += sample_at(in.uv - step * 0.25) * 0.15;
    sum += sample_at(in.uv + step * 0.25) * 0.15;
    sum += sample_at(in.uv - step * 0.5) * 0.12;
    sum += sample_at(in.uv + step * 0.5) * 0.12;
    sum += sample_at(in.uv - step * 0.75) * 0.09;
    sum += sample_at(in.uv + step * 0.75) * 0.09;
    sum += sample_at(in.uv - step) * 0.05;
    sum += sample_at(in.uv + step) * 0.05;
    return sum;
}
"#;

const GLOW_FRAG: &str = r#"
fn bright(uv: vec2<f32>, threshold: f32) -> vec3<f32> {
    let s = sample_at(uv);
    return max(s.rgb - vec3<f32>(threshold), vec3<f32>(0.0));
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let original = sample_at(in.uv);
    let radius = max(u.data[2].x, 0.0);
    let strength = max(u.data[2].y, 0.0);
    let threshold = clamp(u.data[2].z, 0.0, 0.99);
    let size = max(u.data[3].xy, vec2<f32>(1.0));
    let s = vec2<f32>(radius, radius) / size;
    var sum = bright(in.uv, threshold);
    sum += bright(in.uv + vec2<f32>(-s.x, -s.y), threshold);
    sum += bright(in.uv + vec2<f32>(0.0, -s.y), threshold);
    sum += bright(in.uv + vec2<f32>(s.x, -s.y), threshold);
    sum += bright(in.uv + vec2<f32>(-s.x, 0.0), threshold);
    sum += bright(in.uv + vec2<f32>(s.x, 0.0), threshold);
    sum += bright(in.uv + vec2<f32>(-s.x, s.y), threshold);
    sum += bright(in.uv + vec2<f32>(0.0, s.y), threshold);
    sum += bright(in.uv + vec2<f32>(s.x, s.y), threshold);
    let glow = sum / 9.0;
    var rgb = original.rgb + glow * strength;
    return vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), original.a);
}
"#;

const CHROMATIC_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let offset = u.data[1].x;
    let size = max(u.data[3].xy, vec2<f32>(1.0));
    let shift = vec2<f32>(offset / size.x, 0.0);
    let r = sample_at(in.uv + shift).r;
    let g = sample_at(in.uv).g;
    let b = sample_at(in.uv - shift).b;
    let a = sample_at(in.uv).a;
    return vec4<f32>(r, g, b, a);
}
"#;

const PIXELATE_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let block = max(u.data[1].x, 1.0);
    let size = max(u.data[3].xy, vec2<f32>(1.0));
    let cell = floor(in.uv * size / block);
    let sample_uv = (cell * block + vec2<f32>(block * 0.5)) / size;
    return sample_at(sample_uv);
}
"#;

const HUE_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let c = sample_at(in.uv);
    let angle = u.data[1].x;
    let cs = cos(angle);
    let sn = sin(angle);
    let y = 0.299 * c.r + 0.587 * c.g + 0.114 * c.b;
    let i = 0.596 * c.r - 0.274 * c.g - 0.322 * c.b;
    let q = 0.211 * c.r - 0.523 * c.g + 0.312 * c.b;
    let ni = i * cs - q * sn;
    let nq = i * sn + q * cs;
    let r = y + 0.956 * ni + 0.621 * nq;
    let g = y - 0.272 * ni - 0.647 * nq;
    let b = y - 1.106 * ni + 1.703 * nq;
    return vec4<f32>(clamp(vec3<f32>(r, g, b), vec3<f32>(0.0), vec3<f32>(1.0)), c.a);
}
"#;

const INVERT_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let c = sample_at(in.uv);
    let amount = clamp(u.data[1].x, 0.0, 1.0);
    let rgb = mix(c.rgb, vec3<f32>(1.0) - c.rgb, amount);
    return vec4<f32>(rgb, c.a);
}
"#;

pub struct WgpuCanvas {
    device: wgpu::Device,
    queue: wgpu::Queue,
    grade_pipeline: wgpu::RenderPipeline,
    blur_pipeline: wgpu::RenderPipeline,
    glow_pipeline: wgpu::RenderPipeline,
    chromatic_pipeline: wgpu::RenderPipeline,
    pixelate_pipeline: wgpu::RenderPipeline,
    hue_pipeline: wgpu::RenderPipeline,
    invert_pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
}

impl WgpuCanvas {
    pub fn new() -> Result<Self, String> {
        pollster::block_on(Self::new_async())
    }

    async fn new_async() -> Result<Self, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::default());
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                compatible_surface: None,
                force_fallback_adapter: false,
            })
            .await
            .ok_or_else(|| "wgpu adapter unavailable".to_string())?;
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("am-render"),
                    ..Default::default()
                },
                None,
            )
            .await
            .map_err(|e| format!("wgpu device: {e}"))?;
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("am-canvas-bind-layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("am-canvas-pipeline-layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });
        let grade_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-grade-pipeline",
            &format!("{COMMON_WGSL}\n{GRADE_FRAG}"),
        );
        let blur_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-blur-pipeline",
            &format!("{COMMON_WGSL}\n{BLUR_FRAG}"),
        );
        let glow_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-glow-pipeline",
            &format!("{COMMON_WGSL}\n{GLOW_FRAG}"),
        );
        let chromatic_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-chromatic-pipeline",
            &format!("{COMMON_WGSL}\n{CHROMATIC_FRAG}"),
        );
        let pixelate_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-pixelate-pipeline",
            &format!("{COMMON_WGSL}\n{PIXELATE_FRAG}"),
        );
        let hue_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-hue-pipeline",
            &format!("{COMMON_WGSL}\n{HUE_FRAG}"),
        );
        let invert_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-invert-pipeline",
            &format!("{COMMON_WGSL}\n{INVERT_FRAG}"),
        );
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("am-canvas-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        Ok(Self {
            device,
            queue,
            grade_pipeline,
            blur_pipeline,
            glow_pipeline,
            chromatic_pipeline,
            pixelate_pipeline,
            hue_pipeline,
            invert_pipeline,
            bind_group_layout,
            sampler,
        })
    }

    pub fn apply(&self, input: &FrameBuffer, params: &ShaderParams) -> Result<FrameBuffer, String> {
        let mut passes = Vec::new();
        if params.blur > 0.0 {
            passes.push(EffectPass::Blur {
                radius: params.blur,
            });
        }
        passes.push(EffectPass::Grade {
            brightness: params.brightness,
            contrast: params.contrast,
            saturation: params.saturation,
            vignette: params.vignette,
        });
        self.apply_effect_chain(input, &passes)
    }

    pub fn apply_effect_chain(
        &self,
        input: &FrameBuffer,
        passes: &[EffectPass],
    ) -> Result<FrameBuffer, String> {
        if passes.is_empty() {
            return Ok(input.clone());
        }
        let width = input.width.max(1);
        let height = input.height.max(1);
        let texture_desc = |label: &'static str| wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        };
        let tex_a = self.device.create_texture(&texture_desc("am-effects-a"));
        let tex_b = self.device.create_texture(&texture_desc("am-effects-b"));
        self.queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &tex_a,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &input.rgba,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );

        let mut gpu_passes: Vec<(u8, Uniforms)> = Vec::new();
        for pass in passes {
            match pass {
                EffectPass::Blur { radius } => {
                    if *radius > 0.01 {
                        gpu_passes.push((
                            1,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [*radius, 1.0, 0.0, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                        gpu_passes.push((
                            1,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [*radius, 0.0, 1.0, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::Glow {
                    radius,
                    strength,
                    threshold,
                } => {
                    if *radius > 0.01 && *strength > 0.001 {
                        gpu_passes.push((
                            2,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [0.0; 4],
                                    [*radius, *strength, *threshold, 0.0],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::Grade {
                    brightness,
                    contrast,
                    saturation,
                    vignette,
                } => {
                    gpu_passes.push((
                        0,
                        Uniforms {
                            data: [
                                [*brightness, *contrast, *saturation, *vignette],
                                [0.0; 4],
                                [0.0; 4],
                                [width as f32, height as f32, 0.0, 0.0],
                            ],
                        },
                    ));
                }
                EffectPass::Chromatic { offset } => {
                    if *offset > 0.05 {
                        gpu_passes.push((
                            3,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [*offset, 0.0, 0.0, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::Pixelate { size } => {
                    if *size > 1.01 {
                        gpu_passes.push((
                            4,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [*size, 0.0, 0.0, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::Hue { degrees } => {
                    if degrees.abs() > 0.01 {
                        gpu_passes.push((
                            5,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [degrees.to_radians(), 0.0, 0.0, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::Invert { amount } => {
                    if *amount > 0.001 {
                        gpu_passes.push((
                            6,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [amount.clamp(0.0, 1.0), 0.0, 0.0, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
            }
        }
        if gpu_passes.is_empty() {
            return Ok(input.clone());
        }

        let mut src: &wgpu::Texture = &tex_a;
        let mut dst: &wgpu::Texture = &tex_b;
        let mut keep_alive = Vec::new();
        for (kind, uniforms) in &gpu_passes {
            let uniform_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("am-effects-uniforms"),
                size: std::mem::size_of::<Uniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.queue
                .write_buffer(&uniform_buffer, 0, bytemuck::bytes_of(uniforms));
            let src_view = src.create_view(&wgpu::TextureViewDescriptor::default());
            let dst_view = dst.create_view(&wgpu::TextureViewDescriptor::default());
            let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("am-effects-bind-group"),
                layout: &self.bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&src_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: uniform_buffer.as_entire_binding(),
                    },
                ],
            });
            let pipeline = match kind {
                0 => &self.grade_pipeline,
                1 => &self.blur_pipeline,
                2 => &self.glow_pipeline,
                3 => &self.chromatic_pipeline,
                4 => &self.pixelate_pipeline,
                5 => &self.hue_pipeline,
                _ => &self.invert_pipeline,
            };
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("am-effects-encoder"),
                });
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("am-effects-pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &dst_view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                pass.set_pipeline(pipeline);
                pass.set_bind_group(0, &bind_group, &[]);
                pass.draw(0..3, 0..1);
            }
            self.queue.submit(std::iter::once(encoder.finish()));
            keep_alive.push(uniform_buffer);
            std::mem::swap(&mut src, &mut dst);
        }

        let padded_row = ((width * 4 + 255) / 256) * 256;
        let output_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("am-effects-readback"),
            size: (padded_row * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("am-effects-copy"),
            });
        encoder.copy_texture_to_buffer(
            wgpu::ImageCopyTexture {
                texture: src,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::ImageCopyBuffer {
                buffer: &output_buffer,
                layout: wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(std::iter::once(encoder.finish()));

        let slice = output_buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        self.device.poll(wgpu::Maintain::Wait);
        rx.recv()
            .map_err(|e| format!("wgpu map channel: {e}"))?
            .map_err(|e| format!("wgpu map: {e}"))?;
        let mapped = slice.get_mapped_range();
        let mut rgba = vec![0u8; (width as usize) * (height as usize) * 4];
        for y in 0..height as usize {
            let src_start = y * padded_row as usize;
            let dst_start = y * width as usize * 4;
            rgba[dst_start..dst_start + width as usize * 4]
                .copy_from_slice(&mapped[src_start..src_start + width as usize * 4]);
        }
        drop(mapped);
        output_buffer.unmap();
        drop(keep_alive);
        Ok(FrameBuffer {
            width,
            height,
            rgba,
        })
    }
}

fn make_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    label: &str,
    source: &str,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: "vs_main",
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: "fs_main",
            targets: &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Rgba8Unorm,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use am_core::Scene;

    fn canvas() -> Option<WgpuCanvas> {
        match WgpuCanvas::new() {
            Ok(c) => Some(c),
            Err(e) => {
                eprintln!("wgpu adapter unavailable, skipping: {e}");
                None
            }
        }
    }

    #[test]
    fn shader_params_grading_changes_pixels() {
        let Some(canvas) = canvas() else { return };
        let mut input = FrameBuffer::new(8, 8);
        for y in 0..8 {
            for x in 0..8 {
                input.set_pixel(x, y, [100, 150, 200, 255]);
            }
        }
        let params = ShaderParams {
            brightness: 1.5,
            contrast: 1.0,
            saturation: 1.0,
            vignette: 0.0,
            blur: 0.0,
        };
        let out = canvas.apply(&input, &params).unwrap();
        let p = out.pixel(4, 4);
        assert!(p[0] > input.pixel(4, 4)[0], "grade did not brighten: {p:?}");
        let gray = ShaderParams {
            brightness: 1.0,
            contrast: 1.0,
            saturation: 0.0,
            vignette: 0.0,
            blur: 0.0,
        };
        let out = canvas.apply(&input, &gray).unwrap();
        let p = out.pixel(4, 4);
        assert!(
            (p[0] as i32 - p[1] as i32).abs() <= 2 && (p[1] as i32 - p[2] as i32).abs() <= 2,
            "desaturated pixel not gray: {p:?}"
        );
    }

    #[test]
    fn blur_effect_softens_a_hard_edge() {
        let Some(canvas) = canvas() else { return };
        let mut input = FrameBuffer::new(16, 16);
        for y in 0..16 {
            for x in 0..16 {
                if x < 8 {
                    input.set_pixel(x, y, [255, 0, 0, 255]);
                } else {
                    input.set_pixel(x, y, [0, 0, 0, 255]);
                }
            }
        }
        let out = canvas
            .apply_effect_chain(&input, &[EffectPass::Blur { radius: 3.0 }])
            .unwrap();
        let near = out.pixel(7, 8);
        assert!(
            near[0] > 10 && near[0] < 250,
            "edge pixel should be softened: {near:?}"
        );
        let far = out.pixel(0, 8);
        assert!(far[0] > 200, "far pixel should stay red: {far:?}");
    }

    #[test]
    fn glow_effect_adds_a_halo_around_bright_shapes() {
        let Some(canvas) = canvas() else { return };
        let mut input = FrameBuffer::new(32, 32);
        for y in 0..32 {
            for x in 0..32 {
                let inside = (10..22).contains(&x) && (10..22).contains(&y);
                input.set_pixel(
                    x,
                    y,
                    if inside {
                        [255, 255, 255, 255]
                    } else {
                        [0, 0, 0, 255]
                    },
                );
            }
        }
        let out = canvas
            .apply_effect_chain(
                &input,
                &[EffectPass::Glow {
                    radius: 4.0,
                    strength: 1.0,
                    threshold: 0.5,
                }],
            )
            .unwrap();
        let halo = out.pixel(23, 16);
        assert!(
            halo[0] > 5,
            "glow halo should brighten the pixel next to the shape: {halo:?}"
        );
        let inside = out.pixel(15, 15);
        assert!(
            inside[0] > 220,
            "shape itself should stay bright: {inside:?}"
        );
        let far = out.pixel(1, 1);
        assert!(far[0] < 10, "far pixel should stay dark: {far:?}");
    }

    #[test]
    fn scene_layer_effects_become_effect_passes() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="FX" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location value="50,50,0" /></transform>
    <fillColor value="#ffff0000" />
    <property name="size" type="vec2" value="50,50" />
    <effect id="blur"><property name="strength" value="40" /></effect>
    <effect id="brightnesscontrast"><property name="brightness" value="0.2" /><property name="contrast" value="0.5" /></effect>
    <effect id="vignette"><property name="strength" value="0.6" /></effect>
    <effect id="softglow"><property name="blur" value="20" /><property name="strength" value="0.5" /><property name="threshold" value="0.4" /></effect>
  </shape>
  <shape id="2" label="Hidden" startTime="0" endTime="1000" hidden="true" fillType="color" s=".rect">
    <fillColor value="#ff00ff00" />
    <effect id="blur"><property name="strength" value="20" /></effect>
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let passes = effect_passes_from_scene(&scene, 0);
        assert!(
            passes.contains(&EffectPass::Blur { radius: 10.0 }),
            "{passes:?}"
        );
        assert!(
            passes.contains(&EffectPass::Grade {
                brightness: 1.2,
                contrast: 1.5,
                saturation: 1.0,
                vignette: 0.0
            }),
            "{passes:?}"
        );
        assert!(
            passes.contains(&EffectPass::Grade {
                brightness: 1.0,
                contrast: 1.0,
                saturation: 1.0,
                vignette: 0.6
            }),
            "{passes:?}"
        );
        assert!(
            passes.contains(&EffectPass::Glow {
                radius: 5.0,
                strength: 0.5,
                threshold: 0.4
            }),
            "{passes:?}"
        );
        assert_eq!(
            passes
                .iter()
                .filter(|p| matches!(p, EffectPass::Blur { .. }))
                .count(),
            1
        );
    }

    #[test]
    fn pixelate_effect_makes_uniform_blocks() {
        let Some(canvas) = canvas() else { return };
        let mut input = FrameBuffer::new(8, 8);
        for y in 0..8 {
            for x in 0..8 {
                input.set_pixel(x, y, [x as u8 * 30, y as u8 * 30, 10, 255]);
            }
        }
        let out = canvas
            .apply_effect_chain(&input, &[EffectPass::Pixelate { size: 4.0 }])
            .unwrap();
        let a = out.pixel(0, 0);
        let b = out.pixel(3, 3);
        assert_eq!(a, b, "pixels inside a pixelate block should match");
        let c = out.pixel(4, 4);
        assert_ne!(a, c, "different pixelate blocks should differ");
    }

    #[test]
    fn invert_effect_flips_colors() {
        let Some(canvas) = canvas() else { return };
        let mut input = FrameBuffer::new(4, 4);
        for y in 0..4 {
            for x in 0..4 {
                input.set_pixel(x, y, [10, 20, 30, 255]);
            }
        }
        let out = canvas
            .apply_effect_chain(&input, &[EffectPass::Invert { amount: 1.0 }])
            .unwrap();
        let p = out.pixel(1, 1);
        assert!((p[0] as i32 - 245).abs() <= 2, "{p:?}");
        assert!((p[1] as i32 - 235).abs() <= 2, "{p:?}");
        assert!((p[2] as i32 - 225).abs() <= 2, "{p:?}");
        assert_eq!(p[3], 255);
        let half = canvas
            .apply_effect_chain(&input, &[EffectPass::Invert { amount: 0.5 }])
            .unwrap();
        let h = half.pixel(1, 1);
        assert!(h[0] > 100 && h[0] < 155, "{h:?}");
    }

    #[test]
    fn chromatic_effect_separates_color_channels() {
        let Some(canvas) = canvas() else { return };
        let mut input = FrameBuffer::new(32, 8);
        for y in 0..8 {
            for x in 0..32 {
                let inside = (12..20).contains(&x);
                input.set_pixel(
                    x,
                    y,
                    if inside {
                        [255, 255, 255, 255]
                    } else {
                        [0, 0, 0, 255]
                    },
                );
            }
        }
        let out = canvas
            .apply_effect_chain(&input, &[EffectPass::Chromatic { offset: 4.0 }])
            .unwrap();
        let edge = out.pixel(21, 4);
        assert!(
            (edge[0] as i32 - edge[2] as i32).abs() > 50,
            "channels should split at the edge: {edge:?}"
        );
        let inside = out.pixel(16, 4);
        assert!(
            inside[1] > 200,
            "green channel of the bar stays bright: {inside:?}"
        );
    }

    #[test]
    fn hue_effect_rotates_colors() {
        let Some(canvas) = canvas() else { return };
        let mut input = FrameBuffer::new(4, 4);
        for y in 0..4 {
            for x in 0..4 {
                input.set_pixel(x, y, [255, 0, 0, 255]);
            }
        }
        let out = canvas
            .apply_effect_chain(&input, &[EffectPass::Hue { degrees: 120.0 }])
            .unwrap();
        let p = out.pixel(1, 1);
        let diff = (p[0] as i32 - 255).abs() + p[1] as i32 + p[2] as i32;
        assert!(
            diff > 80,
            "hue rotation should change red noticeably: {p:?}"
        );
        assert_eq!(p[3], 255);
    }

    #[test]
    fn extra_scene_effects_map_to_gpu_passes() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="FX2" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <fillColor value="#ffff0000" />
    <effect id="pixelate"><property name="blockSize" value="12" /></effect>
    <effect id="hueshift"><property name="hue" value="90" /></effect>
    <effect id="invert"><property name="amount" value="0.5" /></effect>
    <effect id="chromaticzoomblur"><property name="aberration" value="1" /></effect>
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let passes = effect_passes_from_scene(&scene, 0);
        assert!(
            passes.contains(&EffectPass::Pixelate { size: 12.0 }),
            "{passes:?}"
        );
        assert!(
            passes.contains(&EffectPass::Hue { degrees: 90.0 }),
            "{passes:?}"
        );
        assert!(
            passes.contains(&EffectPass::Invert { amount: 0.5 }),
            "{passes:?}"
        );
        assert!(
            passes
                .iter()
                .any(|p| matches!(p, EffectPass::Chromatic { offset } if *offset > 10.0)),
            "{passes:?}"
        );
    }
}
