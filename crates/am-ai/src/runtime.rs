//! Runtime availability probe for the optional ONNX Runtime backend.

use crate::pipelines::ExecutionProvider;
use serde::{Deserialize, Serialize};

/// Snapshot of whether the AI runtime is compiled and dynamically available.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiRuntimeStatus {
    pub compat_enabled: bool,
    pub runtime_loaded: bool,
    pub providers: Vec<ExecutionProvider>,
    pub reason: String,
}

/// Probe current build/runtime AI capabilities honestly.
///
/// The `foss` build excludes ONNX Runtime entirely. The `compat` feature gates
/// dynamic loading; when `libonnxruntime` is not linked/loaded in this build,
/// `runtime_loaded` is reported as `false`.
pub fn probe_runtime() -> AiRuntimeStatus {
    #[cfg(feature = "compat")]
    {
        AiRuntimeStatus {
            compat_enabled: true,
            runtime_loaded: false,
            providers: vec![ExecutionProvider::Cpu],
            reason: "compat feature enabled; dynamic ONNX Runtime loader not yet attached".into(),
        }
    }
    #[cfg(not(feature = "compat"))]
    {
        AiRuntimeStatus {
            compat_enabled: false,
            runtime_loaded: false,
            providers: Vec::new(),
            reason: "foss build excludes AI runtime (enable feature `compat`)".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_reports_honest_status() {
        let status = probe_runtime();
        assert!(!status.runtime_loaded);
        assert!(!status.reason.is_empty());
    }
}
