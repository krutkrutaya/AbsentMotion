//! AI model registry and cache path management (`build/mcp/models/`).

use crate::pipelines::AiPipeline;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Metadata descriptor for a downloadable ONNX model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelSpec {
    pub pipeline: AiPipeline,
    pub filename: String,
    pub approx_size_bytes: u64,
    pub sha256: Option<String>,
}

/// Registry of default model specifications keyed by [`AiPipeline`].
#[derive(Debug, Clone)]
pub struct ModelRegistry {
    cache_dir: PathBuf,
    models: Vec<ModelSpec>,
}

impl ModelRegistry {
    /// Create a registry rooted at `cache_dir` (e.g. `build/mcp/models`).
    pub fn new(cache_dir: impl Into<PathBuf>) -> Self {
        let models = AiPipeline::ALL
            .iter()
            .map(|&pipeline| ModelSpec {
                pipeline,
                filename: format!("{}.onnx", pipeline.id()),
                approx_size_bytes: 0,
                sha256: None,
            })
            .collect();
        Self {
            cache_dir: cache_dir.into(),
            models,
        }
    }

    /// Default registry under `build/mcp/models`.
    pub fn default_local() -> Self {
        Self::new("build/mcp/models")
    }

    /// Return all registered model descriptors.
    pub fn models(&self) -> &[ModelSpec] {
        &self.models
    }

    /// Look up the model spec for a specific pipeline.
    pub fn spec(&self, pipeline: AiPipeline) -> Option<&ModelSpec> {
        self.models.iter().find(|m| m.pipeline == pipeline)
    }

    /// Resolve the local cache path for a pipeline's ONNX model file.
    pub fn model_path(&self, pipeline: AiPipeline) -> PathBuf {
        let filename = self
            .spec(pipeline)
            .map(|m| m.filename.as_str())
            .unwrap_or("model.onnx");
        self.cache_dir.join(filename)
    }

    /// Root cache directory.
    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    /// Check whether the model file exists on disk.
    pub fn is_cached(&self, pipeline: AiPipeline) -> bool {
        self.model_path(pipeline).is_file()
    }
}

/// Validate that a hex SHA-256 string has 64 ASCII hexadecimal digits.
pub fn is_valid_sha256_hex(digest: &str) -> bool {
    let d = digest.trim();
    d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_paths_and_digest_validation() {
        let reg = ModelRegistry::new("build/mcp/models");
        assert_eq!(reg.models().len(), 7);
        assert!(reg.model_path(AiPipeline::Cutout).ends_with("cutout.onnx"));
        assert!(!is_valid_sha256_hex("abc"));
        assert!(is_valid_sha256_hex(&"0".repeat(64)));
    }
}
