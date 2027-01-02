//! Plugin manifest parsing and safety validation for sandboxed `am-tools` extensions.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemVer {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
}

impl SemVer {
    pub fn parse(s: &str) -> Option<Self> {
        let mut parts = s.trim().trim_start_matches('v').split('.');
        let major = parts.next()?.parse::<u16>().ok()?;
        let minor = parts.next()?.parse::<u16>().ok()?;
        let patch = parts.next()?.parse::<u16>().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
        })
    }

    pub fn is_at_least(&self, min: &Self) -> bool {
        (self.major, self.minor, self.patch) >= (min.major, min.minor, min.patch)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: SemVer,
    pub entry: String,
    pub capabilities: Vec<String>,
}

impl PluginManifest {
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty()
            || !self
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
        {
            return Err("invalid plugin id".into());
        }
        if self.name.trim().is_empty() {
            return Err("plugin name must not be empty".into());
        }
        if self.entry.trim().is_empty()
            || self.entry.contains("..")
            || self.entry.starts_with('/')
            || self.entry.starts_with('\\')
            || self.entry.contains(':')
        {
            return Err("unsafe plugin entry path".into());
        }
        const ALLOWED: [&str; 4] = ["read_frame", "write_frame", "read_audio", "read_metadata"];
        for cap in &self.capabilities {
            if !ALLOWED.contains(&cap.as_str()) {
                return Err(format!("unknown capability: {cap}"));
            }
        }
        Ok(())
    }

    pub fn has_capability(&self, cap: &str) -> bool {
        self.capabilities.iter().any(|c| c == cap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_safe_manifest_and_rejects_traversal() {
        let ok = PluginManifest {
            id: "com.absent.blur_v2".into(),
            name: "Blur V2".into(),
            version: SemVer::parse("1.2.3").unwrap(),
            entry: "bin/blur.wasm".into(),
            capabilities: vec!["read_frame".into(), "write_frame".into()],
        };
        assert!(ok.validate().is_ok());
        assert!(ok.has_capability("read_frame"));

        let mut bad = ok;
        bad.entry = "../escape.wasm".into();
        assert!(bad.validate().is_err());
    }
}
