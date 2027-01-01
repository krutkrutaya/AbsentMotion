use crate::FrameBuffer;
use am_core::Scene;
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Uniforms {
    data: [[f32; 4]; 4],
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
    Sepia {
        amount: f32,
    },
    Sharpen {
        amount: f32,
        radius: f32,
    },
    Threshold {
        level: f32,
        feather: f32,
        invert: bool,
    },
    Posterize {
        levels: f32,
        offset: f32,
    },
    RgbSplit {
        offset: f32,
        angle: f32,
    },
    Scanlines {
        spacing: f32,
        darkness: f32,
    },
    Temperature {
        tint: f32,
    },
    DirectionalBlur {
        length: f32,
        angle: f32,
        spread: f32,
    },
    RadialBlur {
        zoom: f32,
        center_x: f32,
        center_y: f32,
    },
    Twirl {
        strength: f32,
        radius: f32,
    },
    WaveWarp {
        amplitude: f32,
        wavelength: f32,
        angle: f32,
    },
    Glitch {
        intensity: f32,
        block_height: f32,
    },
    ChromaKey {
        key: [f32; 3],
        tolerance: f32,
        softness: f32,
    },
    Levels {
        in_black: f32,
        in_white: f32,
        gamma: f32,
        out_black: f32,
        out_white: f32,
    },
    Duotone {
        color1: [f32; 3],
        color2: [f32; 3],
        amount: f32,
    },
}

pub fn effect_passes_for_layer(layer: &am_core::Layer) -> Vec<EffectPass> {
    let mut passes = Vec::new();
    if matches!(layer.kind(), "audio" | "camera" | "light" | "nullobj") {
        return passes;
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
            "softglow" | "absent.softglow" | "glow" | "absent.glow" | "deepglow" | "lightglow" => {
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
                let contrast = (1.0 + layer.effect_prop(effect, "contrast", 0.3)).clamp(0.0, 8.0);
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
            "sepia" | "absent.sepia" => {
                let amount = layer.effect_prop(effect, "amount", 1.0).clamp(0.0, 1.0);
                if amount > 0.001 {
                    passes.push(EffectPass::Sepia { amount });
                }
            }
            "sharpen" | "absent.sharpen" => {
                let amount = layer
                    .effect_prop_text(effect, "sharpness")
                    .or_else(|| layer.effect_prop_text(effect, "amount"))
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(1.0)
                    .clamp(0.0, 4.0);
                let radius = layer.effect_prop(effect, "radius", 1.0).clamp(0.5, 16.0);
                if amount > 0.01 {
                    passes.push(EffectPass::Sharpen { amount, radius });
                }
            }
            "unsharpmask" | "absent.unsharpmask" => {
                let amount = layer.effect_prop(effect, "amount", 0.5).clamp(0.0, 4.0);
                let radius =
                    (layer.effect_prop(effect, "blurRadius", 0.02) * 200.0).clamp(1.0, 32.0);
                if amount > 0.01 {
                    passes.push(EffectPass::Sharpen { amount, radius });
                }
            }
            "threshold" | "absent.threshold" => {
                let level = layer.effect_prop(effect, "level", 0.4).clamp(0.0, 1.0);
                let feather = layer.effect_prop(effect, "feather", 0.0).clamp(0.0, 1.0);
                let invert = layer.prop_text("invert").as_deref() == Some("true");
                passes.push(EffectPass::Threshold {
                    level,
                    feather,
                    invert,
                });
            }
            "posterize" | "absent.posterize" => {
                let levels = layer.effect_prop(effect, "levels", 10.0).clamp(2.0, 64.0);
                let offset = layer.effect_prop(effect, "offset", 0.0).clamp(0.0, 1.0);
                passes.push(EffectPass::Posterize { levels, offset });
            }
            "rgbsplit" | "absent.rgbsplit" => {
                let strength = layer.effect_prop(effect, "strength", 0.15).clamp(0.0, 2.0);
                let offset = (strength * 60.0).clamp(0.0, 96.0);
                let angle = layer.effect_prop(effect, "angle", 0.0).to_radians();
                if offset > 0.05 {
                    passes.push(EffectPass::RgbSplit { offset, angle });
                }
            }
            "scanlines" | "absent.scanlines" => {
                let spacing = layer.effect_prop(effect, "spacing", 6.0).max(1.0);
                let darkness = layer.effect_prop(effect, "darkness", 0.4).clamp(0.0, 1.0);
                if darkness > 0.001 {
                    passes.push(EffectPass::Scanlines { spacing, darkness });
                }
            }
            "temperature" | "absent.temperature" => {
                let kelvin = layer.effect_prop(effect, "kelvin", 6500.0).max(1000.0);
                let strength = layer.effect_prop(effect, "strength", 1.0).clamp(0.0, 2.0);
                let tint = ((6500.0 - kelvin) / 6500.0).clamp(-1.0, 1.0) * strength;
                if tint.abs() > 0.001 {
                    passes.push(EffectPass::Temperature { tint });
                }
            }
            "exposure" | "absent.exposure" => {
                let stops = layer.effect_prop(effect, "stops", 0.7).clamp(-8.0, 8.0);
                let offset = layer.effect_prop(effect, "offset", 0.0);
                let brightness = (2.0f32.powf(stops) + offset).clamp(0.0, 16.0);
                passes.push(EffectPass::Grade {
                    brightness,
                    contrast: 1.0,
                    saturation: 1.0,
                    vignette: 0.0,
                });
            }
            "directionalblur" | "absent.directionalblur" | "smear" | "absent.smear" => {
                let length = layer
                    .effect_prop_text(effect, "length")
                    .or_else(|| layer.effect_prop_text(effect, "blurLength"))
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(20.0);
                let angle = layer
                    .effect_prop_text(effect, "angle")
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.0)
                    .to_radians();
                let spread = layer
                    .effect_prop_text(effect, "spread")
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.0);
                if length > 0.05 {
                    passes.push(EffectPass::DirectionalBlur {
                        length,
                        angle,
                        spread,
                    });
                }
            }
            "radialblur" | "absent.radialblur" => {
                let zoom = layer.effect_prop(effect, "zoom", 0.15).clamp(0.0, 1.0);
                let center = layer
                    .effect_prop_text(effect, "center")
                    .or_else(|| layer.effect_prop_text(effect, "origin"))
                    .and_then(|v| {
                        let parts: Vec<f32> =
                            v.split(',').filter_map(|p| p.trim().parse().ok()).collect();
                        if parts.len() >= 2 {
                            Some((parts[0], parts[1]))
                        } else {
                            None
                        }
                    })
                    .unwrap_or((0.5, 0.5));
                if zoom > 0.001 {
                    passes.push(EffectPass::RadialBlur {
                        zoom,
                        center_x: center.0,
                        center_y: center.1,
                    });
                }
            }
            "twirl" | "absent.twirl" => {
                let strength = layer
                    .effect_prop_text(effect, "strength")
                    .or_else(|| layer.effect_prop_text(effect, "amount"))
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.1);
                let radius = layer
                    .effect_prop_text(effect, "radius")
                    .or_else(|| layer.effect_prop_text(effect, "reach"))
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.3)
                    .clamp(0.01, 1.0);
                if strength.abs() > 0.001 && radius > 0.01 {
                    passes.push(EffectPass::Twirl { strength, radius });
                }
            }
            "wavewarp" | "absent.wavewarp" => {
                let amplitude = layer
                    .effect_prop_text(effect, "amplitude")
                    .or_else(|| layer.effect_prop_text(effect, "magnitude"))
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(4.0);
                let wavelength = layer
                    .effect_prop_text(effect, "wavelength")
                    .or_else(|| layer.effect_prop_text(effect, "spacing"))
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(20.0);
                let angle = layer
                    .effect_prop_text(effect, "angle")
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.0)
                    .to_radians();
                if amplitude > 0.01 && wavelength > 1.0 {
                    passes.push(EffectPass::WaveWarp {
                        amplitude,
                        wavelength,
                        angle,
                    });
                }
            }
            "glitch" | "absent.glitch" => {
                let intensity = layer.effect_prop(effect, "intensity", 0.5).clamp(0.0, 1.0);
                let block_height = layer
                    .effect_prop_text(effect, "blockHeight")
                    .or_else(|| layer.effect_prop_text(effect, "block_height"))
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(20.0);
                if intensity > 0.001 && block_height > 0.5 {
                    let _seed = layer.effect_prop(effect, "seed", 0.0);
                    passes.push(EffectPass::Glitch {
                        intensity,
                        block_height,
                    });
                }
            }
            "chromakey" | "absent.chromakey" | "absent.lumakey" => {
                let key_str = layer
                    .effect_prop_text(effect, "key")
                    .unwrap_or_else(|| "#ff00ff00".to_string());
                let key_rgb = parse_hex_color(&key_str).unwrap_or(0xFF00_FF00);
                let key = [
                    ((key_rgb >> 16) & 0xFF) as f32 / 255.0,
                    ((key_rgb >> 8) & 0xFF) as f32 / 255.0,
                    (key_rgb & 0xFF) as f32 / 255.0,
                ];
                let tolerance = layer.effect_prop(effect, "tolerance", 0.25).clamp(0.0, 1.0);
                let softness = layer.effect_prop(effect, "softness", 0.1).clamp(0.0, 1.0);
                passes.push(EffectPass::ChromaKey {
                    key,
                    tolerance,
                    softness,
                });
            }
            "levels" | "absent.levels" => {
                let in_black = layer.effect_prop(effect, "inBlack", 0.1).clamp(0.0, 0.9);
                let in_white = layer.effect_prop(effect, "inWhite", 0.85).clamp(0.1, 1.0);
                let gamma = layer.effect_prop(effect, "gamma", 1.0).clamp(0.1, 10.0);
                let out_black = layer.effect_prop(effect, "outBlack", 0.0).clamp(0.0, 1.0);
                let out_white = layer.effect_prop(effect, "outWhite", 1.0).clamp(0.0, 1.0);
                passes.push(EffectPass::Levels {
                    in_black,
                    in_white,
                    gamma,
                    out_black,
                    out_white,
                });
            }
            "duotone" | "absent.duotone" => {
                let c1_str = layer
                    .effect_prop_text(effect, "color1")
                    .unwrap_or_else(|| "#000000".to_string());
                let c2_str = layer
                    .effect_prop_text(effect, "color2")
                    .unwrap_or_else(|| "#ffffff".to_string());
                let c1 = parse_hex_color(&c1_str).unwrap_or(0xFF00_0000);
                let c2 = parse_hex_color(&c2_str).unwrap_or(0xFF_FFFFFF);
                let amount = layer.effect_prop(effect, "amount", 1.0).clamp(0.0, 1.0);
                let color1 = [
                    ((c1 >> 16) & 0xFF) as f32 / 255.0,
                    ((c1 >> 8) & 0xFF) as f32 / 255.0,
                    (c1 & 0xFF) as f32 / 255.0,
                ];
                let color2 = [
                    ((c2 >> 16) & 0xFF) as f32 / 255.0,
                    ((c2 >> 8) & 0xFF) as f32 / 255.0,
                    (c2 & 0xFF) as f32 / 255.0,
                ];
                passes.push(EffectPass::Duotone {
                    color1,
                    color2,
                    amount,
                });
            }
            _ => {}
        }
    }
    passes
}

pub fn effect_passes_from_scene(scene: &Scene, time_ms: i32) -> Vec<EffectPass> {
    let mut passes = Vec::new();
    for layer in scene.layers_at(time_ms) {
        if !layer.active_at(time_ms) || layer.hidden() {
            continue;
        }
        passes.extend(effect_passes_for_layer(&layer));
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

const SEPIA_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let c = sample_at(in.uv);
    let amount = clamp(u.data[1].x, 0.0, 1.0);
    let s = vec3<f32>(
        dot(c.rgb, vec3<f32>(0.393, 0.769, 0.189)),
        dot(c.rgb, vec3<f32>(0.349, 0.686, 0.168)),
        dot(c.rgb, vec3<f32>(0.272, 0.534, 0.131))
    );
    return vec4<f32>(clamp(mix(c.rgb, s, amount), vec3<f32>(0.0), vec3<f32>(1.0)), c.a);
}
"#;

const SHARPEN_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let c = sample_at(in.uv);
    let amount = clamp(u.data[1].x, 0.0, 4.0);
    let radius = max(u.data[1].y, 0.5);
    let size = max(u.data[3].xy, vec2<f32>(1.0));
    let step = vec2<f32>(radius / size.x, radius / size.y);
    let n = sample_at(in.uv + vec2<f32>(0.0, -step.y));
    let s = sample_at(in.uv + vec2<f32>(0.0, step.y));
    let w = sample_at(in.uv + vec2<f32>(-step.x, 0.0));
    let e = sample_at(in.uv + vec2<f32>(step.x, 0.0));
    let avg = (n.rgb + s.rgb + w.rgb + e.rgb) * 0.25;
    let sharp = c.rgb + (c.rgb - avg) * amount;
    return vec4<f32>(clamp(sharp, vec3<f32>(0.0), vec3<f32>(1.0)), c.a);
}
"#;

const THRESHOLD_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let c = sample_at(in.uv);
    let level = clamp(u.data[1].x, 0.0, 1.0);
    let feather = clamp(u.data[1].y, 0.0, 1.0);
    let invert = u.data[1].z;
    let luma = dot(c.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    let lo = level - feather * 0.5;
    let hi = level + feather * 0.5;
    var v = smoothstep(lo, max(hi, lo + 0.0001), luma);
    if invert > 0.5 {
        v = 1.0 - v;
    }
    return vec4<f32>(vec3<f32>(v), c.a);
}
"#;

const POSTERIZE_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let c = sample_at(in.uv);
    let levels = max(u.data[1].x, 2.0);
    let offset = clamp(u.data[1].y, 0.0, 0.99);
    let q = floor(c.rgb * (levels - 1.0) + 0.5 + offset) / (levels - 1.0);
    return vec4<f32>(clamp(q, vec3<f32>(0.0), vec3<f32>(1.0)), c.a);
}
"#;

const RGBSPLIT_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let offset = u.data[1].x;
    let angle = u.data[1].y;
    let size = max(u.data[3].xy, vec2<f32>(1.0));
    let dir = vec2<f32>(cos(angle), sin(angle)) * offset / size;
    let r = sample_at(in.uv + dir).r;
    let g = sample_at(in.uv).g;
    let b = sample_at(in.uv - dir).b;
    let a = sample_at(in.uv).a;
    return vec4<f32>(r, g, b, a);
}
"#;

const SCANLINES_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let c = sample_at(in.uv);
    let spacing = max(u.data[1].x, 1.0);
    let darkness = clamp(u.data[1].y, 0.0, 1.0);
    let height = max(u.data[3].y, 1.0);
    let pixel_y = in.uv.y * height;
    let line = step(0.5, fract(pixel_y / spacing));
    let factor = 1.0 - darkness * line;
    return vec4<f32>(c.rgb * clamp(factor, 0.0, 1.0), c.a);
}
"#;

const TEMPERATURE_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let c = sample_at(in.uv);
    let tint = clamp(u.data[1].x, -1.0, 1.0);
    let r = clamp(c.r + tint * 0.25, 0.0, 1.0);
    let g = c.g + tint * 0.05 * (1.0 - abs(tint));
    let b = clamp(c.b - tint * 0.25, 0.0, 1.0);
    return vec4<f32>(r, g, b, c.a);
}
"#;

const DIRECTIONALBLUR_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let length = u.data[1].x;
    let angle = u.data[1].y;
    let spread = u.data[1].z;
    let size = u.data[3].xy;
    if length <= 0.0 { return sample_at(in.uv); }
    let dir = vec2<f32>(cos(angle), sin(angle)) / size;
    let steps = 8u;
    var acc = vec4<f32>(0.0);
    for (var i = 0u; i < steps; i++) {
        let t = (f32(i) + 0.5) / (f32(steps));
        let offset = dir * length * t;
        if (spread > 0.0) {
            let spread_offset = vec2<f32>(spread * (f32(i) - (f32(steps)) * 0.5) / (f32(steps)), 0.0);
            acc += sample_at(in.uv + dir * length * t + spread_offset);
        } else {
            acc += sample_at(in.uv + offset);
        }
    }
    return sample_at(in.uv) + (acc - sample_at(in.uv) * f32(steps)) / f32(steps);
}
"#;

const RADIALBLUR_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let zoom = u.data[1].x;
    let cx = u.data[1].y;
    let cy = u.data[1].z;
    let center = vec2<f32>(cx, cy);
    if zoom == 0.0 { return sample_at(in.uv); }
    let steps = 8u;
    var acc = vec4<f32>(0.0);
    let uv = in.uv;
    for (var i = 0u; i < steps; i++) {
        let t = (f32(i) + 0.5) / (f32(steps));
        let scale = 1.0 + zoom * t;
        let sample_uv = center + (uv - center) * scale;
        if (any(sample_uv < vec2<f32>(0.0)) || any(sample_uv > vec2<f32>(1.0))) {
            continue;
        }
        acc += sample_at(sample_uv);
    }
    return sample_at(uv) + (acc - sample_at(uv) * f32(steps)) / f32(steps);
}
"#;

const TWIRL_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let strength = u.data[1].x;
    let radius = u.data[1].y;
    let center = vec2<f32>(0.5, 0.5);
    if strength == 0.0 { return sample_at(in.uv); }
    let delta = in.uv - center;
    let dist = length(delta);
    if (dist > radius) { return sample_at(in.uv); }
    let angle = strength * (1.0 - dist / radius);
    let s = sin(angle);
    let c = cos(angle);
    let rot = mat2x2<f32>(c, -s, s, c);
    let sample_uv = center + rot * delta;
    return sample_at(sample_uv);
}
"#;

const WAVEWARP_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let amplitude = u.data[1].x;
    let wavelength = u.data[1].y;
    let angle = u.data[1].z;
    if amplitude == 0.0 || wavelength == 0.0 { return sample_at(in.uv); }
    let dir = vec2<f32>(cos(angle), sin(angle));
    let perp = vec2<f32>(-dir.y, dir.x);
    let phase = dot(in.uv, dir) / wavelength;
    let offset = perp * sin(phase * 6.283185) * amplitude;
    return sample_at(in.uv + offset);
}
"#;

const GLITCH_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let intensity = u.data[1].x;
    let block_height = u.data[1].y;
    if intensity == 0.0 || block_height <= 0.0 { return sample_at(in.uv); }
    let uv = in.uv;
    let row = floor(uv.y / (block_height / u.data[3].y)) * block_height;
    let shift = fract(sin(row * 12.9898 + u.data[1].z * 100.0) * 43758.5453) * intensity * 0.2 - intensity * 0.1;
    return sample_at(vec2<f32>(clamp(uv.x + shift, 0.0, 1.0), uv.y));
}
"#;

const CHROMAKEY_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let key = vec3<f32>(u.data[1].x, u.data[1].y, u.data[1].z);
    let tolerance = u.data[1].w;
    let softness = u.data[2].x;
    let c = sample_at(in.uv);
    if (c.a == 0.0) { return vec4<f32>(0.0); }
    let rgb = c.rgb / c.a;
    let dist = length(rgb - key);
    let alpha = smoothstep(tolerance, tolerance + softness, dist);
    let out_alpha = c.a * alpha;
    return vec4<f32>(c.rgb * alpha, out_alpha);
}
"#;

const LEVELS_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let in_black = u.data[1].x;
    let in_white = u.data[1].y;
    let gamma = u.data[1].z;
    let out_black = u.data[1].w;
    let out_white = u.data[2].x;
    let c = sample_at(in.uv);
    if (c.a == 0.0) { return vec4<f32>(0.0); }
    let rgb = c.rgb / c.a;
    var out_rgb = (rgb - in_black) / max(in_white - in_black, 0.001);
    out_rgb = clamp(out_rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    out_rgb = pow(out_rgb, vec3<f32>(1.0 / gamma));
    out_rgb = out_rgb * (out_white - out_black) + out_black;
    return vec4<f32>(out_rgb * c.a, c.a);
}
"#;

const DUOTONE_FRAG: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let color1 = vec3<f32>(u.data[1].x, u.data[1].y, u.data[1].z);
    let amount = u.data[1].w;
    let color2 = vec3<f32>(u.data[2].x, u.data[2].y, u.data[2].z);
    let c = sample_at(in.uv);
    if (c.a == 0.0) { return vec4<f32>(0.0); }
    let luma = dot(c.rgb / c.a, vec3<f32>(0.2126, 0.7152, 0.0722));
    let duo = mix(color1, color2, luma);
    let mixed = mix(c.rgb / c.a, duo, u.data[1].w);
    return vec4<f32>(mixed * c.a, c.a);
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
    sepia_pipeline: wgpu::RenderPipeline,
    sharpen_pipeline: wgpu::RenderPipeline,
    threshold_pipeline: wgpu::RenderPipeline,
    posterize_pipeline: wgpu::RenderPipeline,
    rgbsplit_pipeline: wgpu::RenderPipeline,
    scanlines_pipeline: wgpu::RenderPipeline,
    temperature_pipeline: wgpu::RenderPipeline,
    directionalblur_pipeline: wgpu::RenderPipeline,
    radialblur_pipeline: wgpu::RenderPipeline,
    twirl_pipeline: wgpu::RenderPipeline,
    wavewarp_pipeline: wgpu::RenderPipeline,
    glitch_pipeline: wgpu::RenderPipeline,
    chromakey_pipeline: wgpu::RenderPipeline,
    levels_pipeline: wgpu::RenderPipeline,
    duotone_pipeline: wgpu::RenderPipeline,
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
        let sepia_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-sepia-pipeline",
            &format!("{COMMON_WGSL}\n{SEPIA_FRAG}"),
        );
        let sharpen_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-sharpen-pipeline",
            &format!("{COMMON_WGSL}\n{SHARPEN_FRAG}"),
        );
        let threshold_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-threshold-pipeline",
            &format!("{COMMON_WGSL}\n{THRESHOLD_FRAG}"),
        );
        let posterize_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-posterize-pipeline",
            &format!("{COMMON_WGSL}\n{POSTERIZE_FRAG}"),
        );
        let rgbsplit_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-rgbsplit-pipeline",
            &format!("{COMMON_WGSL}\n{RGBSPLIT_FRAG}"),
        );
        let scanlines_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-scanlines-pipeline",
            &format!("{COMMON_WGSL}\n{SCANLINES_FRAG}"),
        );
        let temperature_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-temperature-pipeline",
            &format!("{COMMON_WGSL}\n{TEMPERATURE_FRAG}"),
        );
        let directionalblur_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-directionalblur-pipeline",
            &format!("{COMMON_WGSL}\n{DIRECTIONALBLUR_FRAG}"),
        );
        let radialblur_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-radialblur-pipeline",
            &format!("{COMMON_WGSL}\n{RADIALBLUR_FRAG}"),
        );
        let twirl_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-twirl-pipeline",
            &format!("{COMMON_WGSL}\n{TWIRL_FRAG}"),
        );
        let wavewarp_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-wavewarp-pipeline",
            &format!("{COMMON_WGSL}\n{WAVEWARP_FRAG}"),
        );
        let glitch_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-glitch-pipeline",
            &format!("{COMMON_WGSL}\n{GLITCH_FRAG}"),
        );
        let chromakey_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-chromakey-pipeline",
            &format!("{COMMON_WGSL}\n{CHROMAKEY_FRAG}"),
        );
        let levels_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-levels-pipeline",
            &format!("{COMMON_WGSL}\n{LEVELS_FRAG}"),
        );
        let duotone_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            "am-duotone-pipeline",
            &format!("{COMMON_WGSL}\n{DUOTONE_FRAG}"),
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
            sepia_pipeline,
            sharpen_pipeline,
            threshold_pipeline,
            posterize_pipeline,
            rgbsplit_pipeline,
            scanlines_pipeline,
            temperature_pipeline,
            directionalblur_pipeline,
            radialblur_pipeline,
            twirl_pipeline,
            wavewarp_pipeline,
            glitch_pipeline,
            chromakey_pipeline,
            levels_pipeline,
            duotone_pipeline,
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
                EffectPass::Sepia { amount } => {
                    if *amount > 0.001 {
                        gpu_passes.push((
                            7,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [*amount, 0.0, 0.0, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::Sharpen { amount, radius } => {
                    if *amount > 0.01 {
                        gpu_passes.push((
                            8,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [*amount, *radius, 0.0, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::Threshold {
                    level,
                    feather,
                    invert,
                } => {
                    gpu_passes.push((
                        9,
                        Uniforms {
                            data: [
                                [1.0, 1.0, 1.0, 0.0],
                                [*level, *feather, if *invert { 1.0 } else { 0.0 }, 0.0],
                                [0.0; 4],
                                [width as f32, height as f32, 0.0, 0.0],
                            ],
                        },
                    ));
                }
                EffectPass::Posterize { levels, offset } => {
                    gpu_passes.push((
                        10,
                        Uniforms {
                            data: [
                                [1.0, 1.0, 1.0, 0.0],
                                [*levels, *offset, 0.0, 0.0],
                                [0.0; 4],
                                [width as f32, height as f32, 0.0, 0.0],
                            ],
                        },
                    ));
                }
                EffectPass::RgbSplit { offset, angle } => {
                    if *offset > 0.05 {
                        gpu_passes.push((
                            11,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [*offset, *angle, 0.0, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::Scanlines { spacing, darkness } => {
                    if *darkness > 0.001 {
                        gpu_passes.push((
                            12,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [*spacing, *darkness, 0.0, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::Temperature { tint } => {
                    if tint.abs() > 0.001 {
                        gpu_passes.push((
                            13,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [*tint, 0.0, 0.0, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::DirectionalBlur {
                    length,
                    angle,
                    spread,
                } => {
                    if *length > 0.05 {
                        gpu_passes.push((
                            14,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [*length, *angle, *spread, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::RadialBlur {
                    zoom,
                    center_x,
                    center_y,
                } => {
                    if *zoom > 0.001 {
                        gpu_passes.push((
                            15,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [*zoom, *center_x, *center_y, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::Twirl { strength, radius } => {
                    if strength.abs() > 0.001 && *radius > 0.01 {
                        gpu_passes.push((
                            16,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [*strength, *radius, 0.0, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::WaveWarp {
                    amplitude,
                    wavelength,
                    angle,
                } => {
                    if *amplitude > 0.01 && *wavelength > 1.0 {
                        gpu_passes.push((
                            17,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [*amplitude, *wavelength, *angle, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::Glitch {
                    intensity,
                    block_height,
                } => {
                    if *intensity > 0.001 && *block_height > 0.5 {
                        gpu_passes.push((
                            18,
                            Uniforms {
                                data: [
                                    [1.0, 1.0, 1.0, 0.0],
                                    [*intensity, *block_height, 0.0, 0.0],
                                    [0.0; 4],
                                    [width as f32, height as f32, 0.0, 0.0],
                                ],
                            },
                        ));
                    }
                }
                EffectPass::ChromaKey {
                    key,
                    tolerance,
                    softness,
                } => {
                    gpu_passes.push((
                        19,
                        Uniforms {
                            data: [
                                [1.0, 1.0, 1.0, 0.0],
                                [key[0], key[1], key[2], *tolerance],
                                [*softness, 0.0, 0.0, 0.0],
                                [width as f32, height as f32, 0.0, 0.0],
                            ],
                        },
                    ));
                }
                EffectPass::Levels {
                    in_black,
                    in_white,
                    gamma,
                    out_black,
                    out_white,
                } => {
                    gpu_passes.push((
                        20,
                        Uniforms {
                            data: [
                                [1.0, 1.0, 1.0, 0.0],
                                [*in_black, *in_white, *gamma, *out_black],
                                [*out_white, 0.0, 0.0, 0.0],
                                [width as f32, height as f32, 0.0, 0.0],
                            ],
                        },
                    ));
                }
                EffectPass::Duotone {
                    color1,
                    color2,
                    amount,
                } => {
                    gpu_passes.push((
                        21,
                        Uniforms {
                            data: [
                                [1.0, 1.0, 1.0, 0.0],
                                [color1[0], color1[1], color1[2], *amount],
                                [color2[0], color2[1], color2[2], 0.0],
                                [width as f32, height as f32, 0.0, 0.0],
                            ],
                        },
                    ));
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
                6 => &self.invert_pipeline,
                7 => &self.sepia_pipeline,
                8 => &self.sharpen_pipeline,
                9 => &self.threshold_pipeline,
                10 => &self.posterize_pipeline,
                11 => &self.rgbsplit_pipeline,
                12 => &self.scanlines_pipeline,
                13 => &self.temperature_pipeline,
                14 => &self.directionalblur_pipeline,
                15 => &self.radialblur_pipeline,
                16 => &self.twirl_pipeline,
                17 => &self.wavewarp_pipeline,
                18 => &self.glitch_pipeline,
                19 => &self.chromakey_pipeline,
                20 => &self.levels_pipeline,
                21 => &self.duotone_pipeline,
                _ => &self.temperature_pipeline,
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
pub(crate) fn test_canvas_lock() -> &'static std::sync::Mutex<()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use am_core::Scene;

    struct CanvasGuard {
        _guard: std::sync::MutexGuard<'static, ()>,
        canvas: WgpuCanvas,
    }

    impl std::ops::Deref for CanvasGuard {
        type Target = WgpuCanvas;
        fn deref(&self) -> &WgpuCanvas {
            &self.canvas
        }
    }

    fn canvas() -> Option<CanvasGuard> {
        let guard = test_canvas_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match WgpuCanvas::new() {
            Ok(canvas) => Some(CanvasGuard {
                _guard: guard,
                canvas,
            }),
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

    #[test]
    fn sepia_effect_warms_colors() {
        let Some(canvas) = canvas() else { return };
        let mut input = FrameBuffer::new(4, 4);
        for y in 0..4 {
            for x in 0..4 {
                input.set_pixel(x, y, [128, 128, 128, 255]);
            }
        }
        let out = canvas
            .apply_effect_chain(&input, &[EffectPass::Sepia { amount: 1.0 }])
            .unwrap();
        let p = out.pixel(1, 1);
        assert!(p[0] > p[2], "sepia should make gray warm (R > B): {p:?}");
        assert_eq!(p[3], 255);
    }

    #[test]
    fn sharpen_effect_increases_edge_contrast() {
        let Some(canvas) = canvas() else { return };
        let mut input = FrameBuffer::new(16, 4);
        for y in 0..4 {
            for x in 0..16 {
                let v = if x < 8 { 80 } else { 160 };
                input.set_pixel(x, y, [v, v, v, 255]);
            }
        }
        let out = canvas
            .apply_effect_chain(
                &input,
                &[EffectPass::Sharpen {
                    amount: 1.5,
                    radius: 1.0,
                }],
            )
            .unwrap();
        let dark_side = out.pixel(7, 1);
        let light_side = out.pixel(8, 1);
        assert!(
            dark_side[0] < 80,
            "dark side of the edge should get darker: {dark_side:?}"
        );
        assert!(
            light_side[0] > 160,
            "light side of the edge should get lighter: {light_side:?}"
        );
    }

    #[test]
    fn threshold_effect_splits_into_two_tones() {
        let Some(canvas) = canvas() else { return };
        let mut input = FrameBuffer::new(16, 4);
        for y in 0..4 {
            for x in 0..16 {
                let v = if x < 8 { 40 } else { 220 };
                input.set_pixel(x, y, [v, v, v, 255]);
            }
        }
        let out = canvas
            .apply_effect_chain(
                &input,
                &[EffectPass::Threshold {
                    level: 0.5,
                    feather: 0.0,
                    invert: false,
                }],
            )
            .unwrap();
        let dark = out.pixel(2, 2);
        let bright = out.pixel(12, 2);
        assert!(dark[0] < 10, "dark half should be black: {dark:?}");
        assert!(bright[0] > 245, "bright half should be white: {bright:?}");
        let inverted = canvas
            .apply_effect_chain(
                &input,
                &[EffectPass::Threshold {
                    level: 0.5,
                    feather: 0.0,
                    invert: true,
                }],
            )
            .unwrap();
        assert!(
            inverted.pixel(2, 2)[0] > 245,
            "inverted dark half should be white"
        );
    }

    #[test]
    fn posterize_effect_quantizes_colors() {
        let Some(canvas) = canvas() else { return };
        let mut input = FrameBuffer::new(8, 1);
        for x in 0..8 {
            let v = (x as u8) * 30;
            input.set_pixel(x, 0, [v, v, v, 255]);
        }
        let out = canvas
            .apply_effect_chain(
                &input,
                &[EffectPass::Posterize {
                    levels: 3.0,
                    offset: 0.0,
                }],
            )
            .unwrap();
        let mut values = std::collections::HashSet::new();
        for x in 0..8 {
            values.insert(out.pixel(x, 0)[0]);
        }
        assert!(
            values.len() <= 3,
            "posterize should produce at most 3 levels, got {values:?}"
        );
    }

    #[test]
    fn rgbsplit_effect_splits_channels_along_angle() {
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
            .apply_effect_chain(
                &input,
                &[EffectPass::RgbSplit {
                    offset: 4.0,
                    angle: 0.0,
                }],
            )
            .unwrap();
        let edge = out.pixel(21, 4);
        assert!(
            (edge[0] as i32 - edge[2] as i32).abs() > 50,
            "channels should split at the edge: {edge:?}"
        );
    }

    #[test]
    fn scanlines_effect_darkens_alternating_rows() {
        let Some(canvas) = canvas() else { return };
        let mut input = FrameBuffer::new(4, 16);
        for y in 0..16 {
            for x in 0..4 {
                input.set_pixel(x, y, [255, 255, 255, 255]);
            }
        }
        let out = canvas
            .apply_effect_chain(
                &input,
                &[EffectPass::Scanlines {
                    spacing: 4.0,
                    darkness: 0.8,
                }],
            )
            .unwrap();
        let rows: Vec<u8> = (0..16).map(|y| out.pixel(1, y)[0]).collect();
        let bright = rows.iter().copied().max().unwrap_or(0);
        let dark = rows.iter().copied().min().unwrap_or(255);
        assert!(
            bright > dark + 60,
            "scanlines should darken some rows: bright={bright} dark={dark} rows={rows:?}"
        );
    }

    #[test]
    fn temperature_effect_shifts_red_and_blue() {
        let Some(canvas) = canvas() else { return };
        let mut input = FrameBuffer::new(4, 4);
        for y in 0..4 {
            for x in 0..4 {
                input.set_pixel(x, y, [128, 128, 128, 255]);
            }
        }
        let warm = canvas
            .apply_effect_chain(&input, &[EffectPass::Temperature { tint: 0.8 }])
            .unwrap()
            .pixel(1, 1);
        let cool = canvas
            .apply_effect_chain(&input, &[EffectPass::Temperature { tint: -0.8 }])
            .unwrap()
            .pixel(1, 1);
        assert!(
            warm[0] > warm[2],
            "positive tint should be warm (R > B): {warm:?}"
        );
        assert!(
            cool[2] > cool[0],
            "negative tint should be cool (B > R): {cool:?}"
        );
    }

    #[test]
    fn extra3_scene_effects_map_to_gpu_passes() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="FX3" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <fillColor value="#ffff0000" />
    <effect id="sepia"><property name="amount" value="0.5" /></effect>
    <effect id="sharpen"><property name="sharpness" value="1.2" /><property name="radius" value="2" /></effect>
    <effect id="threshold"><property name="level" value="0.6" /><property name="feather" value="0.1" /></effect>
    <effect id="posterize"><property name="levels" value="5" /><property name="offset" value="0.1" /></effect>
    <effect id="rgbsplit"><property name="strength" value="0.5" /><property name="angle" value="90" /></effect>
    <effect id="scanlines"><property name="spacing" value="8" /><property name="darkness" value="0.5" /></effect>
    <effect id="temperature"><property name="kelvin" value="3200" /><property name="strength" value="1" /></effect>
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let passes = effect_passes_from_scene(&scene, 0);
        assert_eq!(
            passes,
            vec![
                EffectPass::Sepia { amount: 0.5 },
                EffectPass::Sharpen {
                    amount: 1.2,
                    radius: 2.0
                },
                EffectPass::Threshold {
                    level: 0.6,
                    feather: 0.1,
                    invert: false
                },
                EffectPass::Posterize {
                    levels: 5.0,
                    offset: 0.1
                },
                EffectPass::RgbSplit {
                    offset: 30.0,
                    angle: std::f32::consts::FRAC_PI_2
                },
                EffectPass::Scanlines {
                    spacing: 8.0,
                    darkness: 0.5
                },
                EffectPass::Temperature {
                    tint: (6500.0f32 - 3200.0) / 6500.0
                },
            ],
            "{passes:?}"
        );
    }

    #[test]
    fn new_effects_map_to_gpu_passes() {
        let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="NewFX" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <fillColor value="#ffff0000" />
    <effect id="directionalblur"><property name="length" value="30" /><property name="angle" value="45" /></effect>
    <effect id="radialblur"><property name="zoom" value="0.2" /><property name="center" value="0.5,0.5" /></effect>
    <effect id="twirl"><property name="strength" value="0.2" /><property name="radius" value="0.4" /></effect>
    <effect id="wavewarp"><property name="amplitude" value="5" /><property name="wavelength" value="25" /></effect>
    <effect id="glitch"><property name="intensity" value="0.6" /><property name="blockHeight" value="15" /></effect>
    <effect id="chromakey"><property name="key" value="#00ff00" /><property name="tolerance" value="0.3" /><property name="softness" value="0.2" /></effect>
    <effect id="levels"><property name="inBlack" value="0.1" /><property name="inWhite" value="0.9" /><property name="gamma" value="1.5" /></effect>
    <effect id="duotone"><property name="color1" value="#0000ff" /><property name="color2" value="#ffff00" /><property name="amount" value="0.8" /></effect>
  </shape>
</scene>
"##;
        let scene = Scene::parse(xml).unwrap();
        let passes = effect_passes_from_scene(&scene, 0);
        // Check all new effects are present (order may vary based on XML parsing)
        assert_eq!(passes.len(), 8);
        let types: Vec<_> = passes.iter().map(|p| format!("{:?}", p)).collect();
        let types_str = types.join(", ");
        println!("passes: {}", types_str);
        assert!(types_str.contains("DirectionalBlur"));
        assert!(types_str.contains("RadialBlur"));
        assert!(types_str.contains("Twirl"));
        assert!(types_str.contains("WaveWarp"));
        assert!(types_str.contains("Glitch"));
        assert!(types_str.contains("ChromaKey"));
        assert!(types_str.contains("Levels"));
        assert!(types_str.contains("Duotone"));
    }
}
