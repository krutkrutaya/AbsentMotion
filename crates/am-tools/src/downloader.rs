//! Safe `yt-dlp` command-line argument builder for video downloads.

use std::path::PathBuf;

/// Requested maximum output resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VideoQuality {
    P720,
    #[default]
    P1080,
    P2160,
    AudioOnly,
}

impl VideoQuality {
    /// Return the `yt-dlp` `-f` format selector string.
    pub fn format_selector(self) -> &'static str {
        match self {
            Self::P720 => "bestvideo[height<=720]+bestaudio/best[height<=720]",
            Self::P1080 => "bestvideo[height<=1080]+bestaudio/best[height<=1080]",
            Self::P2160 => "bestvideo[height<=2160]+bestaudio/best[height<=2160]",
            Self::AudioOnly => "bestaudio/best",
        }
    }
}

/// Download request parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadRequest {
    pub url: String,
    pub output_dir: PathBuf,
    pub quality: VideoQuality,
}

/// Validate that a download URL uses `http://` or `https://`.
pub fn validate_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("url must not be empty".to_string());
    }
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err("only http:// and https:// URLs are allowed".to_string());
    }
    if trimmed.chars().any(char::is_control) {
        return Err("url must not contain control characters".to_string());
    }
    Ok(())
}

/// Build an argv list for `yt-dlp` without invoking a shell.
pub fn build_yt_dlp_args(req: &DownloadRequest) -> Result<Vec<String>, String> {
    validate_url(&req.url)?;
    let template = req
        .output_dir
        .join("%(title)s-%(id)s.%(ext)s")
        .to_string_lossy()
        .to_string();
    Ok(vec![
        "--no-playlist".to_string(),
        "-f".to_string(),
        req.quality.format_selector().to_string(),
        "-o".to_string(),
        template,
        "--".to_string(),
        req.url.trim().to_string(),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_validation_and_args() {
        assert!(validate_url("file:///etc/passwd").is_err());
        assert!(validate_url("https://example.com/watch?v=1").is_ok());

        let args = build_yt_dlp_args(&DownloadRequest {
            url: "https://example.com/v".into(),
            output_dir: PathBuf::from("downloads"),
            quality: VideoQuality::P720,
        })
        .unwrap();
        assert!(args.contains(&"--".to_string()));
        assert_eq!(
            args.last().map(String::as_str),
            Some("https://example.com/v")
        );
    }
}
