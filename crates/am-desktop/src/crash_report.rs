//! Local crash report formatting with breadcrumb ring buffer and home-directory redaction.

use std::collections::VecDeque;

pub const MAX_BREADCRUMBS: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreadcrumbLog {
    entries: VecDeque<String>,
}

impl Default for BreadcrumbLog {
    fn default() -> Self {
        Self::new()
    }
}

impl BreadcrumbLog {
    pub fn new() -> Self {
        Self {
            entries: VecDeque::with_capacity(MAX_BREADCRUMBS),
        }
    }

    pub fn record(&mut self, msg: impl Into<String>) {
        if self.entries.len() >= MAX_BREADCRUMBS {
            self.entries.pop_front();
        }
        self.entries.push_back(msg.into());
    }

    pub fn snapshot(&self) -> Vec<String> {
        self.entries.iter().cloned().collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrashReport {
    pub app_version: String,
    pub os: String,
    pub arch: String,
    pub uptime_secs: u64,
    pub message: String,
    pub location: Option<String>,
    pub breadcrumbs: Vec<String>,
}

impl CrashReport {
    pub fn capture(
        app_version: impl Into<String>,
        uptime_secs: u64,
        message: impl Into<String>,
        location: Option<String>,
        breadcrumbs: &BreadcrumbLog,
    ) -> Self {
        Self {
            app_version: app_version.into(),
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            uptime_secs,
            message: redact_paths(&message.into()),
            location: location.map(|l| redact_paths(&l)),
            breadcrumbs: breadcrumbs
                .snapshot()
                .into_iter()
                .map(|b| redact_paths(&b))
                .collect(),
        }
    }

    pub fn format_text(&self) -> String {
        let mut out = format!(
            "AbsentMotion Crash Report\nVersion: {}\nPlatform: {}-{}\nUptime: {}s\nError: {}\n",
            self.app_version, self.os, self.arch, self.uptime_secs, self.message
        );
        if let Some(loc) = &self.location {
            out.push_str(&format!("Location: {loc}\n"));
        }
        if !self.breadcrumbs.is_empty() {
            out.push_str("\nRecent actions:\n");
            for (i, b) in self.breadcrumbs.iter().enumerate() {
                out.push_str(&format!("  {}. {}\n", i + 1, b));
            }
        }
        out
    }
}

/// Replaces `/home/<user>` and `C:\Users\<user>` segments with `$HOME` to avoid leaking usernames.
pub fn redact_paths(input: &str) -> String {
    let mut s = input.to_string();
    for marker in ["/home/", "/Users/", "C:\\Users\\", "C:/Users/"] {
        while let Some(pos) = s.find(marker) {
            let after = pos + marker.len();
            let rest = &s[after..];
            let end = rest
                .find(|c: char| c == '/' || c == '\\' || c.is_whitespace())
                .unwrap_or(rest.len());
            if end == 0 {
                break;
            }
            let replacement = "$HOME";
            s.replace_range(pos..after + end, replacement);
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_user_home_paths() {
        assert_eq!(
            redact_paths("failed opening C:\\Users\\alice\\project.amproj"),
            "failed opening $HOME\\project.amproj"
        );
        assert_eq!(
            redact_paths("panic at /home/bob/work/file.rs:12"),
            "panic at $HOME/work/file.rs:12"
        );
    }

    #[test]
    fn ring_buffer_caps_breadcrumbs() {
        let mut log = BreadcrumbLog::new();
        for i in 0..(MAX_BREADCRUMBS + 10) {
            log.record(format!("step {i}"));
        }
        assert_eq!(log.snapshot().len(), MAX_BREADCRUMBS);
    }
}
