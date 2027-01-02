//! Automatic video proxy resolution planner and FFmpeg transcode command builder.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxyQuality {
    Quarter,
    Half,
    Hd720,
    None,
}

impl ProxyQuality {
    pub fn label(self) -> &'static str {
        match self {
            Self::Quarter => "Quarter (fast scrub)",
            Self::Half => "Half (balanced)",
            Self::Hd720 => "720p (sharp preview)",
            Self::None => "Original (no proxy)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxyTranscodeSpec {
    pub source_path: String,
    pub output_path: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

impl ProxyTranscodeSpec {
    /// Decides whether source media warrants a proxy and returns the scaled even dimensions.
    pub fn plan(
        source_path: &str,
        output_path: &str,
        src_w: u32,
        src_h: u32,
        fps: u32,
        quality: ProxyQuality,
        compat_profile: bool,
    ) -> Option<Self> {
        if quality == ProxyQuality::None || src_w == 0 || src_h == 0 {
            return None;
        }
        let max_dim = match quality {
            ProxyQuality::Quarter => src_w.max(src_h) / 4,
            ProxyQuality::Half => src_w.max(src_h) / 2,
            ProxyQuality::Hd720 => 1280,
            ProxyQuality::None => return None,
        }
        .min(if compat_profile { 960 } else { 1920 })
        .max(256);

        if src_w.max(src_h) <= max_dim {
            return None;
        }
        let scale = max_dim as f64 / src_w.max(src_h) as f64;
        let w = (((src_w as f64 * scale).round() as u32).max(16)) & !1;
        let h = (((src_h as f64 * scale).round() as u32).max(16)) & !1;

        Some(Self {
            source_path: source_path.to_string(),
            output_path: output_path.to_string(),
            width: w,
            height: h,
            fps: fps.clamp(1, 60),
        })
    }

    /// Builds a fast intra-friendly H.264 FFmpeg command line for smooth scrubbing.
    pub fn build_ffmpeg_args(&self) -> Vec<String> {
        vec![
            "-y".into(),
            "-i".into(),
            self.source_path.clone(),
            "-vf".into(),
            format!("scale={}:{}", self.width, self.height),
            "-r".into(),
            self.fps.to_string(),
            "-c:v".into(),
            "libx264".into(),
            "-preset".into(),
            "ultrafast".into(),
            "-g".into(),
            "15".into(),
            "-crf".into(),
            "26".into(),
            "-pix_fmt".into(),
            "yuv420p".into(),
            "-c:a".into(),
            "aac".into(),
            "-b:a".into(),
            "128k".into(),
            self.output_path.clone(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_4k_proxy_and_skips_small_video() {
        let spec = ProxyTranscodeSpec::plan(
            "in.mp4",
            "proxy.mp4",
            3840,
            2160,
            60,
            ProxyQuality::Half,
            false,
        )
        .unwrap();
        assert_eq!(spec.width, 1920);
        assert_eq!(spec.height, 1080);
        assert!(spec.build_ffmpeg_args().contains(&"ultrafast".to_string()));
        assert!(ProxyTranscodeSpec::plan(
            "s.mp4",
            "p.mp4",
            640,
            360,
            30,
            ProxyQuality::Hd720,
            false
        )
        .is_none());
    }
}
