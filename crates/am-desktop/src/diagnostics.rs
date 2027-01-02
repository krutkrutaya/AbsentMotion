//! Runtime host diagnostics summary for desktop troubleshooting and `--info`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostDiagnostics {
    pub os: &'static str,
    pub arch: &'static str,
    pub cpu_threads: usize,
    pub app_version: String,
    pub flavor: &'static str,
    pub has_ffmpeg: bool,
    pub has_yt_dlp: bool,
}

impl HostDiagnostics {
    pub fn collect(app_version: impl Into<String>, flavor: &'static str) -> Self {
        let cpu_threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        Self {
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
            cpu_threads,
            app_version: app_version.into(),
            flavor,
            has_ffmpeg: which_exists("ffmpeg"),
            has_yt_dlp: which_exists("yt-dlp"),
        }
    }

    pub fn format_plain(&self) -> String {
        format!(
            "AbsentMotion {} ({})\nOS/Arch: {}-{}\nCPU threads: {}\nffmpeg: {}\nyt-dlp: {}\n",
            self.app_version,
            self.flavor,
            self.os,
            self.arch,
            self.cpu_threads,
            if self.has_ffmpeg { "found" } else { "missing" },
            if self.has_yt_dlp { "found" } else { "missing" },
        )
    }
}

fn which_exists(binary: &str) -> bool {
    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };
    let exts: &[&str] = if cfg!(windows) {
        &[".exe", ".cmd", ".bat", ""]
    } else {
        &[""]
    };
    for dir in std::env::split_paths(&path_var) {
        for ext in exts {
            let candidate = dir.join(format!("{binary}{ext}"));
            if candidate.is_file() {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_valid_diagnostics() {
        let d = HostDiagnostics::collect("6.1.1", "foss");
        assert!(d.cpu_threads >= 1);
        assert!(d.format_plain().contains("AbsentMotion 6.1.1 (foss)"));
    }
}
