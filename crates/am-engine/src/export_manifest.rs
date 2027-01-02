//! Export manifest builder for recording rendered outputs, checksums, and timing metadata.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportArtifact {
    pub path: String,
    pub format: String,
    pub width: u32,
    pub height: u32,
    pub fps_num: u32,
    pub fps_den: u32,
    pub frame_count: u64,
    pub duration_ms: u64,
    pub byte_size: u64,
    pub fnv1a_64: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportManifest {
    pub project_title: String,
    pub engine_version: String,
    pub created_unix_ms: u64,
    pub artifacts: Vec<ExportArtifact>,
}

impl ExportManifest {
    pub fn new(project_title: impl Into<String>, created_unix_ms: u64) -> Self {
        Self {
            project_title: project_title.into(),
            engine_version: env!("CARGO_PKG_VERSION").to_string(),
            created_unix_ms,
            artifacts: Vec::new(),
        }
    }

    pub fn push(&mut self, artifact: ExportArtifact) {
        self.artifacts.push(artifact);
    }

    pub fn total_bytes(&self) -> u64 {
        self.artifacts
            .iter()
            .fold(0u64, |acc, a| acc.saturating_add(a.byte_size))
    }

    pub fn total_frames(&self) -> u64 {
        self.artifacts
            .iter()
            .fold(0u64, |acc, a| acc.saturating_add(a.frame_count))
    }

    /// Serialize manifest as deterministic compact JSON without external crates.
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        out.push_str("{\n");
        out.push_str(&format!(
            "  \"project_title\": \"{}\",\n",
            escape_json(&self.project_title)
        ));
        out.push_str(&format!(
            "  \"engine_version\": \"{}\",\n",
            escape_json(&self.engine_version)
        ));
        out.push_str(&format!(
            "  \"created_unix_ms\": {},\n",
            self.created_unix_ms
        ));
        out.push_str(&format!("  \"total_bytes\": {},\n", self.total_bytes()));
        out.push_str("  \"artifacts\": [\n");
        for (i, a) in self.artifacts.iter().enumerate() {
            let comma = if i + 1 < self.artifacts.len() {
                ","
            } else {
                ""
            };
            out.push_str(&format!(
                "    {{\"path\":\"{}\",\"format\":\"{}\",\"width\":{},\"height\":{},\"fps_num\":{},\"fps_den\":{},\"frame_count\":{},\"duration_ms\":{},\"byte_size\":{},\"fnv1a_64\":\"{:016x}\"}}{}\n",
                escape_json(&a.path),
                escape_json(&a.format),
                a.width,
                a.height,
                a.fps_num,
                a.fps_den,
                a.frame_count,
                a.duration_ms,
                a.byte_size,
                a.fnv1a_64,
                comma
            ));
        }
        out.push_str("  ]\n}\n");
        out
    }

    /// Format a human-readable summary table for CLI or logs.
    pub fn summary(&self) -> String {
        let mut s = format!(
            "ExportManifest: {} ({} artifacts, {} bytes)",
            self.project_title,
            self.artifacts.len(),
            self.total_bytes()
        );
        for a in &self.artifacts {
            s.push_str(&format!(
                "\n  - {} [{} {}x{} {}f {}ms {:016x}]",
                a.path, a.format, a.width, a.height, a.frame_count, a.duration_ms, a.fnv1a_64
            ));
        }
        s
    }
}

/// Compute 64-bit FNV-1a digest for artifact integrity checks.
pub fn fnv1a_64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in data {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_serializes_totals_and_escapes_paths() {
        let mut m = ExportManifest::new("Demo \"Cut\"", 1_700_000_000_000);
        m.push(ExportArtifact {
            path: "out\\clip.mp4".into(),
            format: "mp4".into(),
            width: 1920,
            height: 1080,
            fps_num: 60,
            fps_den: 1,
            frame_count: 180,
            duration_ms: 3000,
            byte_size: 4096,
            fnv1a_64: fnv1a_64(b"hello"),
        });
        let json = m.to_json();
        assert!(json.contains("Demo \\\"Cut\\\""));
        assert!(json.contains("out\\\\clip.mp4"));
        assert_eq!(m.total_bytes(), 4096);
        assert_eq!(m.total_frames(), 180);
    }
}
