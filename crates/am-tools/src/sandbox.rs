//! WASM tool manifest, capability policy, and binary header validation.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// WASM binary magic bytes (`\0asm`) and version 1 header.
pub const WASM_MAGIC_V1: [u8; 8] = [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];

/// Sandbox permission requested by a WASM tool plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    ReadFrame,
    WriteFrame,
    ReadAudio,
    ReadMetadata,
}

/// Resource limits enforced when instantiating a sandboxed tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxLimits {
    pub max_memory_bytes: usize,
    pub max_fuel: u64,
    pub max_timeout_ms: u64,
}

impl Default for SandboxLimits {
    fn default() -> Self {
        Self {
            max_memory_bytes: 64 * 1024 * 1024,
            max_fuel: 10_000_000,
            max_timeout_ms: 5_000,
        }
    }
}

/// Metadata describing an installable WASM tool plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub entry: String,
    pub capabilities: Vec<Capability>,
    pub limits: SandboxLimits,
}

/// Validate that `bytes` starts with the standard WASM v1 magic/version header.
pub fn is_valid_wasm_header(bytes: &[u8]) -> bool {
    bytes.len() >= WASM_MAGIC_V1.len() && bytes[..8] == WASM_MAGIC_V1
}

/// Registry of validated WASM tool manifests keyed by tool id.
#[derive(Debug, Default)]
pub struct ToolRegistry {
    tools: BTreeMap<String, ToolManifest>,
}

impl ToolRegistry {
    /// Create an empty tool registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a tool after validating its id, WASM header, and limits.
    pub fn register(&mut self, manifest: ToolManifest, wasm_bytes: &[u8]) -> Result<(), String> {
        if manifest.id.trim().is_empty() {
            return Err("tool id must not be empty".to_string());
        }
        if manifest.limits.max_memory_bytes == 0 || manifest.limits.max_fuel == 0 {
            return Err("sandbox limits must be non-zero".to_string());
        }
        if !is_valid_wasm_header(wasm_bytes) {
            return Err("invalid WASM v1 binary header".to_string());
        }
        self.tools.insert(manifest.id.clone(), manifest);
        Ok(())
    }

    /// Look up a registered tool by id.
    pub fn get(&self, id: &str) -> Option<&ToolManifest> {
        self.tools.get(id)
    }

    /// Number of registered tools.
    pub fn len(&self) -> usize {
        self.tools.len()
    }

    /// Whether no tools are registered.
    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_header_and_registry_validation() {
        let mut reg = ToolRegistry::new();
        let manifest = ToolManifest {
            id: "grain".into(),
            name: "Film Grain".into(),
            version: "1.0.0".into(),
            entry: "process".into(),
            capabilities: vec![Capability::ReadFrame, Capability::WriteFrame],
            limits: SandboxLimits::default(),
        };
        assert!(reg.register(manifest.clone(), b"bad").is_err());
        assert!(reg.register(manifest, &WASM_MAGIC_V1).is_ok());
        assert_eq!(reg.len(), 1);
        assert!(reg.get("grain").is_some());
    }
}
