//! AI pipeline definitions and execution provider selection.

use serde::{Deserialize, Serialize};

/// The 7 AI pipelines planned for the `compat` build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiPipeline {
    /// Background cutout / alpha matte (RVM — Robust Video Matting).
    Cutout,
    /// Super-resolution upscaling (Real-ESRGAN).
    Enhance,
    /// Video/audio denoising (DPDFN).
    Denoise,
    /// Frame interpolation (RIFE).
    Interpolate,
    /// Object removal / inpainting (LaMa).
    Remove,
    /// Automatic speech captions / SRT (faster-whisper).
    Captions,
    /// Video background matting / replacement.
    Matte,
}

impl AiPipeline {
    /// Return all 7 supported AI pipelines in canonical order.
    pub const ALL: [Self; 7] = [
        Self::Cutout,
        Self::Enhance,
        Self::Denoise,
        Self::Interpolate,
        Self::Remove,
        Self::Captions,
        Self::Matte,
    ];

    /// Short lowercase identifier.
    pub fn id(self) -> &'static str {
        match self {
            Self::Cutout => "cutout",
            Self::Enhance => "enhance",
            Self::Denoise => "denoise",
            Self::Interpolate => "interpolate",
            Self::Remove => "remove",
            Self::Captions => "captions",
            Self::Matte => "matte",
        }
    }

    /// Reference model architecture name.
    pub fn model_name(self) -> &'static str {
        match self {
            Self::Cutout => "RVM",
            Self::Enhance => "Real-ESRGAN",
            Self::Denoise => "DPDFN",
            Self::Interpolate => "RIFE",
            Self::Remove => "LaMa",
            Self::Captions => "faster-whisper",
            Self::Matte => "VideoBackground",
        }
    }
}

/// Hardware execution provider preference for ONNX Runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExecutionProvider {
    Cuda,
    DirectMl,
    CoreMl,
    Cpu,
}

/// Choose the fastest available execution provider, falling back to [`ExecutionProvider::Cpu`].
pub fn select_provider(available: &[ExecutionProvider]) -> ExecutionProvider {
    for preferred in [
        ExecutionProvider::Cuda,
        ExecutionProvider::CoreMl,
        ExecutionProvider::DirectMl,
    ] {
        if available.contains(&preferred) {
            return preferred;
        }
    }
    ExecutionProvider::Cpu
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_selection_prefers_gpu() {
        assert_eq!(
            select_provider(&[ExecutionProvider::Cpu, ExecutionProvider::DirectMl]),
            ExecutionProvider::DirectMl
        );
        assert_eq!(
            select_provider(&[ExecutionProvider::DirectMl, ExecutionProvider::Cuda]),
            ExecutionProvider::Cuda
        );
        assert_eq!(select_provider(&[]), ExecutionProvider::Cpu);
        assert_eq!(AiPipeline::ALL.len(), 7);
    }
}
