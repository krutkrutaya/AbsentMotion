use crate::FrameBuffer;
use std::path::Path;
use std::process::Command;

#[derive(Clone, Debug, PartialEq)]
pub enum ExportFormat {
    Png,
    Gif,
    Mp4,
    Wav,
}

impl ExportFormat {
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_lowercase().as_str() {
            "png" | "frame" => Some(Self::Png),
            "gif" => Some(Self::Gif),
            "mp4" | "mov" | "webm" | "video" => Some(Self::Mp4),
            "wav" | "audio" => Some(Self::Wav),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ExportSettings {
    pub format: ExportFormat,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub start_ms: i32,
    pub end_ms: i32,
}

#[derive(Clone, Debug, Default)]
pub struct ExportResult {
    pub path: String,
    pub frames: u32,
    pub width: u32,
    pub height: u32,
}

pub trait FrameSource {
    fn render(&mut self, time_ms: i32, width: u32, height: u32) -> Result<FrameBuffer, String>;
}

pub fn export_frames(
    source: &mut dyn FrameSource,
    settings: &ExportSettings,
    out: &Path,
) -> Result<ExportResult, String> {
    if settings.width == 0 || settings.height == 0 {
        return Err("export size must be positive".to_string());
    }
    if settings.fps == 0 {
        return Err("export fps must be positive".to_string());
    }
    if settings.end_ms <= settings.start_ms {
        return Err("export end must be after start".to_string());
    }
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
    }
    match settings.format {
        ExportFormat::Png => {
            let frame = source.render(settings.start_ms, settings.width, settings.height)?;
            frame.save_png(out)?;
            Ok(ExportResult {
                path: out.display().to_string(),
                frames: 1,
                width: settings.width,
                height: settings.height,
            })
        }
        ExportFormat::Gif => export_gif(source, settings, out),
        ExportFormat::Mp4 => export_mp4(source, settings, out),
        ExportFormat::Wav => Err("wav export is audio-only; use mix_scene_audio".to_string()),
    }
}

fn frame_times(settings: &ExportSettings) -> Vec<i32> {
    let step = 1000.0 / settings.fps as f32;
    let mut times = Vec::new();
    let mut time = settings.start_ms as f32;
    while time < settings.end_ms as f32 && times.len() < 100_000 {
        times.push(time.round() as i32);
        time += step;
    }
    if times.is_empty() {
        times.push(settings.start_ms);
    }
    times
}

fn export_gif(
    source: &mut dyn FrameSource,
    settings: &ExportSettings,
    out: &Path,
) -> Result<ExportResult, String> {
    let times = frame_times(settings);
    let file =
        std::fs::File::create(out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    let mut encoder = gif::Encoder::new(
        std::io::BufWriter::new(file),
        settings.width as u16,
        settings.height as u16,
        &[],
    )
    .map_err(|e| format!("gif encoder: {e}"))?;
    encoder
        .set_repeat(gif::Repeat::Infinite)
        .map_err(|e| format!("gif repeat: {e}"))?;
    let delay = ((100.0 / settings.fps as f32).round() as u16).max(1);
    for time in &times {
        let frame = source.render(*time, settings.width, settings.height)?;
        let mut pixels = frame.rgba;
        for pixel in pixels.chunks_exact_mut(4) {
            if pixel[3] < 128 {
                pixel[0] = 0;
                pixel[1] = 0;
                pixel[2] = 0;
                pixel[3] = 0;
            }
        }
        let mut gif_frame = gif::Frame::from_rgba_speed(
            settings.width as u16,
            settings.height as u16,
            &mut pixels,
            10,
        );
        gif_frame.delay = delay;
        encoder
            .write_frame(&gif_frame)
            .map_err(|e| format!("gif frame: {e}"))?;
    }
    Ok(ExportResult {
        path: out.display().to_string(),
        frames: times.len() as u32,
        width: settings.width,
        height: settings.height,
    })
}

fn export_mp4(
    source: &mut dyn FrameSource,
    settings: &ExportSettings,
    out: &Path,
) -> Result<ExportResult, String> {
    let times = frame_times(settings);
    let mut child = Command::new("ffmpeg")
        .args([
            "-y",
            "-v",
            "error",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            &format!("{}x{}", settings.width, settings.height),
            "-r",
            &settings.fps.to_string(),
            "-i",
            "-",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
        ])
        .arg(out)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start ffmpeg (needed for MP4 export): {e}"))?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| "ffmpeg stdin unavailable".to_string())?;
    let mut write_error = None;
    for time in &times {
        let frame = source.render(*time, settings.width, settings.height)?;
        if let Err(e) = std::io::Write::write_all(&mut stdin, &frame.rgba) {
            write_error = Some(format!("ffmpeg input: {e}"));
            break;
        }
    }
    drop(stdin);
    let output = child
        .wait_with_output()
        .map_err(|e| format!("ffmpeg wait: {e}"))?;
    if let Some(error) = write_error {
        return Err(error);
    }
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("ffmpeg failed: {}", stderr.trim()));
    }
    Ok(ExportResult {
        path: out.display().to_string(),
        frames: times.len() as u32,
        width: settings.width,
        height: settings.height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct SolidSource {
        color: [u8; 4],
        calls: u32,
    }

    impl FrameSource for SolidSource {
        fn render(
            &mut self,
            _time_ms: i32,
            width: u32,
            height: u32,
        ) -> Result<FrameBuffer, String> {
            self.calls += 1;
            let mut frame = FrameBuffer::new(width, height);
            for y in 0..height {
                for x in 0..width {
                    frame.set_pixel(x, y, self.color);
                }
            }
            Ok(frame)
        }
    }

    fn temp_dir() -> std::path::PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("am-export-test-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn png_export_writes_one_frame() {
        let dir = temp_dir();
        let out = dir.join("frame.png");
        let mut source = SolidSource {
            color: [255, 0, 0, 255],
            calls: 0,
        };
        let settings = ExportSettings {
            format: ExportFormat::Png,
            width: 16,
            height: 16,
            fps: 30,
            start_ms: 0,
            end_ms: 500,
        };
        let result = export_frames(&mut source, &settings, &out).unwrap();
        assert_eq!(result.frames, 1);
        assert_eq!(source.calls, 1);
        assert!(out.is_file());
        let data = std::fs::read(&out).unwrap();
        assert_eq!(&data[..8], b"\x89PNG\r\n\x1a\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn gif_export_writes_expected_frames() {
        let dir = temp_dir();
        let out = dir.join("anim.gif");
        let mut source = SolidSource {
            color: [0, 255, 0, 255],
            calls: 0,
        };
        let settings = ExportSettings {
            format: ExportFormat::Gif,
            width: 8,
            height: 8,
            fps: 10,
            start_ms: 0,
            end_ms: 500,
        };
        let result = export_frames(&mut source, &settings, &out).unwrap();
        assert_eq!(result.frames, 5);
        assert_eq!(source.calls, 5);
        let data = std::fs::read(&out).unwrap();
        assert_eq!(&data[..6], b"GIF89a");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mp4_export_uses_ffmpeg_and_writes_a_video() {
        if std::process::Command::new("ffmpeg")
            .arg("-version")
            .output()
            .is_err()
        {
            eprintln!("ffmpeg not available, skipping mp4 export test");
            return;
        }
        let dir = temp_dir();
        let out = dir.join("clip.mp4");
        let mut source = SolidSource {
            color: [0, 0, 255, 255],
            calls: 0,
        };
        let settings = ExportSettings {
            format: ExportFormat::Mp4,
            width: 32,
            height: 24,
            fps: 10,
            start_ms: 0,
            end_ms: 400,
        };
        let result = export_frames(&mut source, &settings, &out).unwrap();
        assert_eq!(result.frames, 4);
        assert_eq!(source.calls, 4);
        let data = std::fs::read(&out).unwrap();
        assert!(data.len() > 100, "mp4 output too small: {}", data.len());
        assert!(data.windows(4).any(|w| w == b"ftyp"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_rejects_bad_settings() {
        let dir = temp_dir();
        let mut source = SolidSource {
            color: [255, 255, 255, 255],
            calls: 0,
        };
        let bad = ExportSettings {
            format: ExportFormat::Png,
            width: 0,
            height: 10,
            fps: 30,
            start_ms: 0,
            end_ms: 100,
        };
        assert!(export_frames(&mut source, &bad, &dir.join("x.png")).is_err());
        let bad = ExportSettings {
            format: ExportFormat::Png,
            width: 10,
            height: 10,
            fps: 30,
            start_ms: 100,
            end_ms: 100,
        };
        assert!(export_frames(&mut source, &bad, &dir.join("x.png")).is_err());
        assert_eq!(ExportFormat::parse("mp4"), Some(ExportFormat::Mp4));
        assert_eq!(ExportFormat::parse("gif"), Some(ExportFormat::Gif));
        assert_eq!(ExportFormat::parse("avi"), None);
        assert_eq!(ExportFormat::parse("wav"), Some(ExportFormat::Wav));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
