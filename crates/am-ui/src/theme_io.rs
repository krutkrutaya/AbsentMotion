//! Theme preset serialization/deserialization using safe ARGB hex validation.

use crate::theme::{Argb, ThemePalette};

pub fn export_theme_kv(name: &str, palette: &ThemePalette) -> String {
    let fmt = |c: Argb| format!("#{:08x}", c.0);
    [
        format!("name={}", name.trim()),
        format!("top_bar={}", fmt(palette.top_bar)),
        format!("preview_bg={}", fmt(palette.preview_bg)),
        format!("timeline_bg={}", fmt(palette.timeline_bg)),
        format!("panel={}", fmt(palette.panel)),
        format!("panel_inset={}", fmt(palette.panel_inset)),
        format!("line={}", fmt(palette.line)),
        format!("on_dark={}", fmt(palette.on_dark)),
        format!("on_dark_dim={}", fmt(palette.on_dark_dim)),
        format!("accent={}", fmt(palette.accent)),
        format!("warning={}", fmt(palette.warning)),
        format!("home_bg={}", fmt(palette.home_bg)),
        format!("home_card={}", fmt(palette.home_card)),
        format!("home_ink={}", fmt(palette.home_ink)),
    ]
    .join("\n")
}

pub fn import_theme_kv(input: &str) -> (String, ThemePalette) {
    let mut name = "Custom".to_string();
    let mut p = ThemePalette::DARK;
    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        if key == "name" && !val.is_empty() {
            name = val.to_string();
            continue;
        }
        let Some(argb) = Argb::parse_hex(val) else {
            continue;
        };
        match key {
            "top_bar" => p.top_bar = argb,
            "preview_bg" => p.preview_bg = argb,
            "timeline_bg" => p.timeline_bg = argb,
            "panel" => p.panel = argb,
            "panel_inset" => p.panel_inset = argb,
            "line" => p.line = argb,
            "on_dark" => p.on_dark = argb,
            "on_dark_dim" => p.on_dark_dim = argb,
            "accent" => p.accent = argb,
            "warning" => p.warning = argb,
            "home_bg" => p.home_bg = argb,
            "home_card" => p.home_card = argb,
            "home_ink" => p.home_ink = argb,
            _ => {}
        }
    }
    (name, p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_kv_roundtrip() {
        let base = ThemePalette::DARK;
        let text = export_theme_kv("Midnight", &base);
        let (name, loaded) = import_theme_kv(&text);
        assert_eq!(name, "Midnight");
        assert_eq!(loaded.accent, base.accent);
        assert_eq!(loaded.preview_bg, base.preview_bg);
        assert_eq!(loaded.panel, base.panel);
    }
}
