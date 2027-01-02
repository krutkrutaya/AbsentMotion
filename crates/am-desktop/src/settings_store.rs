//! Typed desktop application preferences with safe bounds and key-value persistence.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopPreferences {
    pub language: String,
    pub theme_name: String,
    pub hardware_accel: bool,
    pub autosave_interval_sec: u32,
    pub max_undo_steps: u32,
    pub cache_budget_mb: u32,
    pub check_updates_on_start: bool,
    pub default_export_dir: String,
}

impl Default for DesktopPreferences {
    fn default() -> Self {
        Self {
            language: "en".into(),
            theme_name: "AbsentMotion".into(),
            hardware_accel: true,
            autosave_interval_sec: 120,
            max_undo_steps: 100,
            cache_budget_mb: 256,
            check_updates_on_start: true,
            default_export_dir: String::new(),
        }
    }
}

impl DesktopPreferences {
    pub fn sanitize(&mut self) {
        self.autosave_interval_sec = self.autosave_interval_sec.clamp(15, 3600);
        self.max_undo_steps = self.max_undo_steps.clamp(10, 500);
        self.cache_budget_mb = self.cache_budget_mb.clamp(32, 4096);
        if self.language.trim().is_empty() {
            self.language = "en".into();
        }
    }

    pub fn to_kv(&self) -> String {
        [
            format!("language={}", self.language),
            format!("theme_name={}", self.theme_name),
            format!("hardware_accel={}", self.hardware_accel),
            format!("autosave_interval_sec={}", self.autosave_interval_sec),
            format!("max_undo_steps={}", self.max_undo_steps),
            format!("cache_budget_mb={}", self.cache_budget_mb),
            format!("check_updates_on_start={}", self.check_updates_on_start),
            format!("default_export_dir={}", self.default_export_dir),
        ]
        .join("\n")
    }

    pub fn from_kv(input: &str) -> Self {
        let mut p = Self::default();
        for line in input.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((k, v)) = trimmed.split_once('=') else {
                continue;
            };
            match k.trim() {
                "language" => p.language = v.trim().to_string(),
                "theme_name" => p.theme_name = v.trim().to_string(),
                "hardware_accel" => p.hardware_accel = v.trim().eq_ignore_ascii_case("true"),
                "autosave_interval_sec" => {
                    if let Ok(n) = v.trim().parse::<u32>() {
                        p.autosave_interval_sec = n;
                    }
                }
                "max_undo_steps" => {
                    if let Ok(n) = v.trim().parse::<u32>() {
                        p.max_undo_steps = n;
                    }
                }
                "cache_budget_mb" => {
                    if let Ok(n) = v.trim().parse::<u32>() {
                        p.cache_budget_mb = n;
                    }
                }
                "check_updates_on_start" => {
                    p.check_updates_on_start = v.trim().eq_ignore_ascii_case("true");
                }
                "default_export_dir" => p.default_export_dir = v.trim().to_string(),
                _ => {}
            }
        }
        p.sanitize();
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_roundtrip_and_sanitize() {
        let mut p = DesktopPreferences {
            language: "ru".into(),
            autosave_interval_sec: 1,
            cache_budget_mb: 99_999,
            ..DesktopPreferences::default()
        };
        p.sanitize();
        assert_eq!(p.autosave_interval_sec, 15);
        assert_eq!(p.cache_budget_mb, 4096);
        let parsed = DesktopPreferences::from_kv(&p.to_kv());
        assert_eq!(parsed, p);
    }
}
