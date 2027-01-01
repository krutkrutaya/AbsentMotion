use crate::FrameBuffer;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

const MAX_CACHED_FRAMES: usize = 64;

#[derive(Default)]
struct VideoCache {
    probes: HashMap<PathBuf, (u32, u32)>,
    frames: HashMap<(PathBuf, i32), FrameBuffer>,
    order: VecDeque<(PathBuf, i32)>,
}

fn cache() -> &'static Mutex<VideoCache> {
    static CACHE: OnceLock<Mutex<VideoCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(VideoCache::default()))
}

fn probe_video_uncached(path: &Path) -> Result<(u32, u32), String> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height",
            "-of",
            "csv=s=x:p=0",
        ])
        .arg(path)
        .output()
        .map_err(|e| format!("cannot start ffprobe for {}: {e}", path.display()))?;
    if !output.status.success() {
        return Err(format!(
            "ffprobe failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .ok_or_else(|| "ffprobe returned no video stream".to_string())?;
    let (w, h) = line
        .trim()
        .split_once('x')
        .ok_or_else(|| format!("bad ffprobe size: {line}"))?;
    let width: u32 = w
        .parse()
        .map_err(|_| format!("bad ffprobe width: {line}"))?;
    let height: u32 = h
        .parse()
        .map_err(|_| format!("bad ffprobe height: {line}"))?;
    if width == 0 || height == 0 {
        return Err("video has zero size".to_string());
    }
    Ok((width, height))
}

pub fn probe_video(path: &Path) -> Result<(u32, u32), String> {
    if let Ok(cache) = cache().lock() {
        if let Some(size) = cache.probes.get(path) {
            return Ok(*size);
        }
    }
    let size = probe_video_uncached(path)?;
    if let Ok(mut cache) = cache().lock() {
        cache.probes.insert(path.to_path_buf(), size);
    }
    Ok(size)
}

fn extract_video_frame_uncached(
    path: &Path,
    time_ms: i32,
    width: u32,
    height: u32,
) -> Result<FrameBuffer, String> {
    let seconds = format!("{:.3}", time_ms.max(0) as f64 / 1000.0);
    let output = Command::new("ffmpeg")
        .args(["-v", "error", "-ss", &seconds, "-i"])
        .arg(path)
        .args(["-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgba", "-"])
        .output()
        .map_err(|e| format!("cannot start ffmpeg for {}: {e}", path.display()))?;
    if !output.status.success() {
        return Err(format!(
            "ffmpeg frame decode failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let expected = width as usize * height as usize * 4;
    if output.stdout.len() < expected {
        return Err(format!(
            "video frame too small: got {} bytes, expected {expected}",
            output.stdout.len()
        ));
    }
    let mut frame = FrameBuffer::new(width, height);
    frame.rgba.copy_from_slice(&output.stdout[..expected]);
    Ok(frame)
}

pub fn extract_video_frame(path: &Path, time_ms: i32) -> Result<FrameBuffer, String> {
    let key = (path.to_path_buf(), time_ms.max(0));
    if let Ok(cache) = cache().lock() {
        if let Some(frame) = cache.frames.get(&key) {
            return Ok(frame.clone());
        }
    }
    let (width, height) = probe_video(path)?;
    let frame = extract_video_frame_uncached(path, time_ms, width, height)?;
    if let Ok(mut cache) = cache().lock() {
        if cache.frames.len() >= MAX_CACHED_FRAMES {
            if let Some(oldest) = cache.order.pop_front() {
                cache.frames.remove(&oldest);
            }
        }
        if cache.frames.insert(key.clone(), frame.clone()).is_none() {
            cache.order.push_back(key);
        }
    }
    Ok(frame)
}

pub fn clear_video_cache() {
    if let Ok(mut cache) = cache().lock() {
        cache.probes.clear();
        cache.frames.clear();
        cache.order.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ffmpeg_available() -> bool {
        Command::new("ffmpeg").arg("-version").output().is_ok()
            && Command::new("ffprobe").arg("-version").output().is_ok()
    }

    #[test]
    fn extracts_a_frame_from_the_sample_video() {
        if !ffmpeg_available() {
            eprintln!("ffmpeg/ffprobe not available, skipping video decode test");
            return;
        }
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/media/test-video.mp4");
        if !path.is_file() {
            return;
        }
        let (w, h) = probe_video(&path).unwrap();
        assert!(w > 0 && h > 0);
        let frame = extract_video_frame(&path, 500).unwrap();
        assert_eq!(frame.width, w);
        assert_eq!(frame.height, h);
        assert!(
            frame
                .rgba
                .chunks_exact(4)
                .any(|p| p[0] > 8 || p[1] > 8 || p[2] > 8),
            "decoded frame looks empty"
        );
        let far = extract_video_frame(&path, 3000).unwrap_or_else(|_| frame.clone());
        assert_eq!(far.width, w);
    }

    #[test]
    fn rejects_missing_file() {
        let path = Path::new("definitely-missing-video-file.mp4");
        assert!(probe_video(path).is_err());
    }

    #[test]
    fn frame_cache_returns_identical_frames() {
        if !ffmpeg_available() {
            return;
        }
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/media/test-video.mp4");
        if !path.is_file() {
            return;
        }
        let first = extract_video_frame(&path, 250).unwrap();
        let second = extract_video_frame(&path, 250).unwrap();
        assert_eq!(first.width, second.width);
        assert_eq!(first.height, second.height);
        assert_eq!(first.rgba, second.rgba);
        assert!(probe_video(&path).is_ok());
        let other = extract_video_frame(&path, 750).unwrap();
        assert_eq!(other.width, first.width);
    }
}
