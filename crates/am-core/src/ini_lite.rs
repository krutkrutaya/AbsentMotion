//! Zero-dependency INI configuration parser and serializer.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IniDoc {
    sections: BTreeMap<String, BTreeMap<String, String>>,
}

impl IniDoc {
    pub fn parse(input: &str) -> Self {
        let mut doc = Self::default();
        let mut section = String::new();
        for raw_line in input.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line.strip_prefix('[') {
                if let Some(end) = rest.find(']') {
                    section = rest[..end].trim().to_string();
                    doc.sections.entry(section.clone()).or_default();
                }
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                doc.sections
                    .entry(section.clone())
                    .or_default()
                    .insert(k.trim().to_string(), v.trim().to_string());
            }
        }
        doc
    }

    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.sections.get(section)?.get(key).map(String::as_str)
    }

    pub fn get_bool(&self, section: &str, key: &str) -> Option<bool> {
        match self.get(section, key)?.to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => Some(true),
            "false" | "0" | "no" | "off" => Some(false),
            _ => None,
        }
    }

    pub fn set(
        &mut self,
        section: impl Into<String>,
        key: impl Into<String>,
        val: impl Into<String>,
    ) {
        self.sections
            .entry(section.into())
            .or_default()
            .insert(key.into(), val.into());
    }

    pub fn to_ini_string(&self) -> String {
        let mut out = String::new();
        for (sec, kvs) in &self.sections {
            if !sec.is_empty() {
                out.push_str(&format!("[{sec}]\n"));
            }
            for (k, v) in kvs {
                out.push_str(&format!("{k}={v}\n"));
            }
            out.push('\n');
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ini_roundtrip_and_typed_getters() {
        let mut doc = IniDoc::default();
        doc.set("render", "fps", "60");
        doc.set("render", "gpu", "true");
        let text = doc.to_ini_string();
        let parsed = IniDoc::parse(&text);
        assert_eq!(parsed.get("render", "fps"), Some("60"));
        assert_eq!(parsed.get_bool("render", "gpu"), Some(true));
    }
}
