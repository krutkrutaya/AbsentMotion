//! Batch render filename templating and output queue summary helpers.

use std::collections::HashSet;

/// Formats an output filename using `{project}`, `{width}`, `{height}`, `{fps}`, `{ext}` tokens.
pub fn format_export_filename(
    template: &str,
    project: &str,
    width: u32,
    height: u32,
    fps: u32,
    ext: &str,
) -> String {
    let safe_proj: String = project
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let proj = if safe_proj.is_empty() {
        "project"
    } else {
        &safe_proj
    };
    template
        .replace("{project}", proj)
        .replace("{width}", &width.to_string())
        .replace("{height}", &height.to_string())
        .replace("{fps}", &fps.to_string())
        .replace("{ext}", ext.trim_start_matches('.'))
}

/// Appends `_2`, `_3`, ... when `desired` collides with an existing filename set.
pub fn deduplicate_filename(desired: &str, existing: &HashSet<String>) -> String {
    if !existing.contains(desired) {
        return desired.to_string();
    }
    let (stem, ext) = match desired.rsplit_once('.') {
        Some((s, e)) => (s, format!(".{e}")),
        None => (desired, String::new()),
    };
    for idx in 2..10_000 {
        let candidate = format!("{stem}_{idx}{ext}");
        if !existing.contains(&candidate) {
            return candidate;
        }
    }
    format!("{stem}_copy{ext}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_and_deduplicates_filenames() {
        let name = format_export_filename(
            "{project}_{width}x{height}_{fps}fps.{ext}",
            "My Edit!",
            1920,
            1080,
            60,
            "mp4",
        );
        assert_eq!(name, "My_Edit__1920x1080_60fps.mp4");
        let mut set = HashSet::new();
        set.insert(name.clone());
        assert_eq!(
            deduplicate_filename(&name, &set),
            "My_Edit__1920x1080_60fps_2.mp4"
        );
    }
}
