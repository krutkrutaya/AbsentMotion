//! Export queue — background export jobs with progress/cancel.
//!
//! Manages async export of PNG/GIF/MP4/WAV with progress reporting.

use am_core::Scene;
use am_render::HybridRenderer;
use crossbeam::channel::{bounded, Receiver, Sender};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ExportError {
    #[error("scene parse failed: {0}")]
    SceneParse(String),
    #[error("render failed: {0}")]
    Render(String),
    #[error("encode failed: {0}")]
    Encode(String),
    #[error("cancelled")]
    Cancelled,
    #[error("invalid config: {0}")]
    InvalidConfig(String),
}

/// Export format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Png,
    Gif,
    Mp4,
    Wav,
}

/// Export job status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportJobStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// Export job configuration.
#[derive(Debug, Clone)]
pub struct ExportJobConfig {
    pub scene_xml: String,
    pub format: ExportFormat,
    pub output_path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub start_time: i32,
    pub end_time: i32,
    pub use_gpu: bool,
    pub quality: u8,
    pub audio: bool,
    pub base_dir: Option<PathBuf>,
}

/// Export job with progress.
#[derive(Debug, Clone)]
pub struct ExportJob {
    pub id: u64,
    pub config: ExportJobConfig,
    pub status: ExportJobStatus,
    pub progress: f32,
    pub current_frame: u32,
    pub total_frames: u32,
    pub elapsed: Duration,
    pub error: Option<String>,
    pub started_at: Option<Instant>,
    pub completed_at: Option<Instant>,
}

impl ExportJob {
    fn new(id: u64, config: ExportJobConfig) -> Self {
        let fps = config.fps.max(1) as f32;
        let total = (((config.end_time - config.start_time) as f32 / 1000.0) * fps).ceil() as u32;
        Self {
            id,
            config,
            status: ExportJobStatus::Pending,
            progress: 0.0,
            current_frame: 0,
            total_frames: total.max(1),
            elapsed: Duration::ZERO,
            error: None,
            started_at: None,
            completed_at: None,
        }
    }
}

/// Export queue for background rendering.
pub struct ExportQueue {
    jobs: Arc<Mutex<Vec<ExportJob>>>,
    next_id: Arc<Mutex<u64>>,
    tx: Option<Sender<u64>>,
    worker_handle: Option<thread::JoinHandle<()>>,
}

impl std::fmt::Debug for ExportQueue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExportQueue")
            .field("jobs", &self.jobs.lock().map(|j| j.len()))
            .finish()
    }
}

impl ExportQueue {
    /// Create a new export queue.
    pub fn new() -> Self {
        let (tx, rx) = bounded::<u64>(32);
        let jobs = Arc::new(Mutex::new(Vec::new()));
        let next_id = Arc::new(Mutex::new(0u64));

        let jobs_clone = jobs.clone();
        let worker_handle = thread::Builder::new()
            .name("am-export-queue".to_string())
            .spawn(move || run_worker(jobs_clone, rx))
            .expect("spawn export worker");

        Self {
            jobs,
            next_id,
            tx: Some(tx),
            worker_handle: Some(worker_handle),
        }
    }

    /// Add a new export job.
    pub fn add(&self, mut config: ExportJobConfig) -> Result<u64, String> {
        if config.width == 0 || config.height == 0 {
            return Err("invalid dimensions".to_string());
        }
        if config.end_time <= config.start_time {
            return Err("end_time must be > start_time".to_string());
        }
        if config.fps == 0 {
            config.fps = 30;
        }
        if config.quality == 0 {
            config.quality = 85;
        }

        let id = {
            let mut n = self.next_id.lock().unwrap();
            *n += 1;
            *n
        };

        let job = ExportJob::new(id, config);
        self.jobs.lock().unwrap().push(job);

        let tx = self.tx.as_ref().ok_or("queue shut down")?;
        tx.send(id).map_err(|_| "worker dead".to_string())?;
        Ok(id)
    }

    /// Get all jobs.
    pub fn jobs(&self) -> Vec<ExportJob> {
        self.jobs.lock().unwrap().clone()
    }

    /// Get a job by ID.
    pub fn job(&self, id: u64) -> Option<ExportJob> {
        self.jobs
            .lock()
            .unwrap()
            .iter()
            .find(|j| j.id == id)
            .cloned()
    }

    /// Cancel a job.
    pub fn cancel(&self, id: u64) -> bool {
        let mut jobs = self.jobs.lock().unwrap();
        if let Some(job) = jobs.iter_mut().find(|j| j.id == id) {
            if matches!(
                job.status,
                ExportJobStatus::Pending | ExportJobStatus::Running
            ) {
                job.status = ExportJobStatus::Cancelled;
                return true;
            }
        }
        false
    }

    /// Clear completed/failed/cancelled jobs.
    pub fn clear_done(&self) {
        let mut jobs = self.jobs.lock().unwrap();
        jobs.retain(|j| {
            matches!(
                j.status,
                ExportJobStatus::Pending | ExportJobStatus::Running
            )
        });
    }

    /// Shutdown the queue (consumes self).
    pub fn shutdown(mut self) {
        self.tx.take(); // drops sender -> channel closes
        if let Some(h) = self.worker_handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for ExportQueue {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(h) = self.worker_handle.take() {
            let _ = h.join();
        }
    }
}

impl Default for ExportQueue {
    fn default() -> Self {
        Self::new()
    }
}

fn run_worker(jobs: Arc<Mutex<Vec<ExportJob>>>, rx: Receiver<u64>) {
    // Lazily created per backend preference so an idle queue never pays
    // wgpu adapter/device init (which is slow on CI / software Vulkan).
    let mut gpu_renderer: Option<HybridRenderer> = None;
    let mut cpu_renderer: Option<HybridRenderer> = None;

    loop {
        let id = match rx.recv() {
            Ok(id) => id,
            Err(_) => return, // channel closed
        };

        // Mark job running and snapshot config
        let config = {
            let mut jobs_guard = jobs.lock().unwrap();
            if let Some(job) = jobs_guard.iter_mut().find(|j| j.id == id) {
                if job.status == ExportJobStatus::Cancelled {
                    continue;
                }
                job.status = ExportJobStatus::Running;
                job.started_at = Some(Instant::now());
                Some(job.config.clone())
            } else {
                None
            }
        };

        let Some(config) = config else { continue };

        let renderer = if config.use_gpu {
            gpu_renderer.get_or_insert_with(|| HybridRenderer::new(true))
        } else {
            cpu_renderer.get_or_insert_with(|| HybridRenderer::new(false))
        };
        let result = run_export(renderer, &config, &jobs, id);

        {
            let mut jobs_guard = jobs.lock().unwrap();
            if let Some(job) = jobs_guard.iter_mut().find(|j| j.id == id) {
                if job.status == ExportJobStatus::Cancelled {
                    if matches!(result, Err(ExportError::Cancelled)) {
                        // leave as Cancelled
                    }
                } else {
                    match result {
                        Ok(()) => {
                            job.status = ExportJobStatus::Completed;
                            job.progress = 1.0;
                        }
                        Err(e) => {
                            job.status = ExportJobStatus::Failed;
                            job.error = Some(e.to_string());
                        }
                    }
                }
                job.completed_at = Some(Instant::now());
                if let Some(started) = job.started_at {
                    job.elapsed = job.completed_at.unwrap().duration_since(started);
                }
            }
        }
    }
}

fn is_cancelled(jobs: &Arc<Mutex<Vec<ExportJob>>>, id: u64) -> bool {
    jobs.lock()
        .unwrap()
        .iter()
        .find(|j| j.id == id)
        .map(|j| j.status == ExportJobStatus::Cancelled)
        .unwrap_or(true)
}

fn set_progress(jobs: &Arc<Mutex<Vec<ExportJob>>>, id: u64, frame: u32, total: u32) {
    let mut jobs_guard = jobs.lock().unwrap();
    if let Some(job) = jobs_guard.iter_mut().find(|j| j.id == id) {
        job.current_frame = frame;
        job.total_frames = total.max(1);
        job.progress = frame as f32 / total.max(1) as f32;
    }
}

fn run_export(
    renderer: &HybridRenderer,
    config: &ExportJobConfig,
    jobs: &Arc<Mutex<Vec<ExportJob>>>,
    id: u64,
) -> Result<(), ExportError> {
    let scene =
        Scene::parse(&config.scene_xml).map_err(|e| ExportError::SceneParse(e.to_string()))?;

    match config.format {
        ExportFormat::Png => {
            if is_cancelled(jobs, id) {
                return Err(ExportError::Cancelled);
            }
            let frame = renderer
                .render(
                    &scene,
                    config.start_time,
                    config.width,
                    config.height,
                    config.base_dir.as_deref(),
                )
                .map_err(|e| ExportError::Render(e.to_string()))?;
            frame
                .save_png(&config.output_path)
                .map_err(|e| ExportError::Encode(e.to_string()))?;
        }
        ExportFormat::Gif => export_gif(renderer, &scene, config, jobs, id)?,
        ExportFormat::Mp4 => export_mp4(renderer, &scene, config, jobs, id)?,
        ExportFormat::Wav => export_wav(&scene, config, jobs, id)?,
    }
    Ok(())
}

fn export_gif(
    renderer: &HybridRenderer,
    scene: &Scene,
    config: &ExportJobConfig,
    jobs: &Arc<Mutex<Vec<ExportJob>>>,
    id: u64,
) -> Result<(), ExportError> {
    use gif::{Encoder, Frame, Repeat};
    use std::fs::File;

    let duration_ms = (config.end_time - config.start_time).clamp(1, scene.total_time() as i32);
    let frame_duration_ms = 1000.0 / config.fps as f32;
    let total_frames = ((duration_ms as f32 / frame_duration_ms).ceil() as u32).max(1);

    let file = File::create(&config.output_path).map_err(|e| ExportError::Encode(e.to_string()))?;
    let mut encoder = Encoder::new(file, config.width as u16, config.height as u16, &[])
        .map_err(|e| ExportError::Encode(e.to_string()))?;
    encoder
        .set_repeat(Repeat::Infinite)
        .map_err(|e| ExportError::Encode(e.to_string()))?;

    let delay = ((100.0 / config.fps as f32).round() as u16).max(1);

    for i in 0..total_frames {
        if is_cancelled(jobs, id) {
            return Err(ExportError::Cancelled);
        }

        let t = config.start_time + (i as f32 * frame_duration_ms) as i32;
        let frame = renderer
            .render(
                scene,
                t,
                config.width,
                config.height,
                config.base_dir.as_deref(),
            )
            .map_err(|e| ExportError::Render(e.to_string()))?;

        let mut pixels = frame.rgba;
        for pixel in pixels.chunks_exact_mut(4) {
            if pixel[3] < 128 {
                pixel[0] = 0;
                pixel[1] = 0;
                pixel[2] = 0;
                pixel[3] = 0;
            }
        }
        let mut gif_frame =
            Frame::from_rgba_speed(config.width as u16, config.height as u16, &mut pixels, 10);
        gif_frame.delay = delay;
        encoder
            .write_frame(&gif_frame)
            .map_err(|e| ExportError::Encode(e.to_string()))?;

        set_progress(jobs, id, i + 1, total_frames);
    }
    Ok(())
}

fn export_mp4(
    renderer: &HybridRenderer,
    scene: &Scene,
    config: &ExportJobConfig,
    jobs: &Arc<Mutex<Vec<ExportJob>>>,
    id: u64,
) -> Result<(), ExportError> {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let duration_ms = (config.end_time - config.start_time).clamp(1, scene.total_time() as i32);
    let frame_duration_ms = 1000.0 / config.fps as f32;
    let total_frames = ((duration_ms as f32 / frame_duration_ms).ceil() as u32).max(1);

    let output = config.output_path.to_string_lossy().to_string();
    let mut ffmpeg = Command::new("ffmpeg")
        .args([
            "-y",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            &format!("{}x{}", config.width, config.height),
            "-r",
            &config.fps.to_string(),
            "-i",
            "-",
            "-c:v",
            "libx264",
            "-preset",
            "medium",
            "-crf",
            &config.quality.to_string(),
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
            &output,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| ExportError::Encode(format!("ffmpeg spawn: {}", e)))?;

    let mut stdin = ffmpeg
        .stdin
        .take()
        .ok_or_else(|| ExportError::Encode("no stdin".to_string()))?;

    for i in 0..total_frames {
        if is_cancelled(jobs, id) {
            let _ = ffmpeg.kill();
            return Err(ExportError::Cancelled);
        }

        let t = config.start_time + (i as f32 * frame_duration_ms) as i32;
        let frame = renderer
            .render(
                scene,
                t,
                config.width,
                config.height,
                config.base_dir.as_deref(),
            )
            .map_err(|e| ExportError::Render(e.to_string()))?;

        stdin
            .write_all(&frame.rgba)
            .map_err(|e| ExportError::Encode(e.to_string()))?;

        set_progress(jobs, id, i + 1, total_frames);
    }

    drop(stdin);
    let status = ffmpeg
        .wait()
        .map_err(|e| ExportError::Encode(e.to_string()))?;
    if !status.success() {
        return Err(ExportError::Encode(format!("ffmpeg exited: {}", status)));
    }
    Ok(())
}

fn export_wav(
    scene: &Scene,
    config: &ExportJobConfig,
    jobs: &Arc<Mutex<Vec<ExportJob>>>,
    id: u64,
) -> Result<(), ExportError> {
    let duration = (config.end_time - config.start_time).max(1) as u32;
    let wav = am_core::audio::mix_scene_audio(scene, config.base_dir.as_deref(), Some(duration))
        .map_err(|e| ExportError::Encode(e))?;
    set_progress(jobs, id, 1, 1);
    wav.save(&config.output_path)
        .map_err(|e| ExportError::Encode(e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_job_config_validation() {
        let queue = ExportQueue::new();

        let config = ExportJobConfig {
            scene_xml: "<scene></scene>".to_string(),
            format: ExportFormat::Png,
            output_path: PathBuf::from("test.png"),
            width: 0,
            height: 100,
            fps: 30,
            start_time: 0,
            end_time: 1000,
            use_gpu: false,
            quality: 85,
            audio: false,
            base_dir: None,
        };
        assert!(queue.add(config).is_err());

        let config = ExportJobConfig {
            scene_xml: "<scene></scene>".to_string(),
            format: ExportFormat::Png,
            output_path: PathBuf::from("test.png"),
            width: 100,
            height: 100,
            fps: 30,
            start_time: 1000,
            end_time: 0,
            use_gpu: false,
            quality: 85,
            audio: false,
            base_dir: None,
        };
        assert!(queue.add(config).is_err());
    }

    #[test]
    fn export_queue_add_and_list() {
        let queue = ExportQueue::new();
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("test.png");

        let scene_xml = r##"<?xml version="1.0" encoding="UTF-8" ?>
<scene title="Test" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <fillColor value="#ffff0000" />
  </shape>
</scene>
"##;

        let config = ExportJobConfig {
            scene_xml: scene_xml.to_string(),
            format: ExportFormat::Png,
            output_path: out.clone(),
            width: 100,
            height: 100,
            fps: 30,
            start_time: 0,
            end_time: 1000,
            use_gpu: false,
            quality: 85,
            audio: false,
            base_dir: None,
        };

        let id = queue.add(config).unwrap();
        assert_eq!(id, 1);

        let deadline = Instant::now() + Duration::from_secs(60);
        while Instant::now() < deadline {
            if let Some(job) = queue.job(id) {
                if job.status == ExportJobStatus::Completed {
                    assert!(out.is_file());
                    queue.shutdown();
                    return;
                }
                if job.status == ExportJobStatus::Failed {
                    panic!("export failed: {:?}", job.error);
                }
            }
            thread::sleep(Duration::from_millis(50));
        }
        queue.shutdown();
        panic!("export did not complete in time");
    }

    #[test]
    fn export_cancel() {
        let queue = ExportQueue::new();
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("test.mp4");

        let scene_xml = r##"<?xml version="1.0" encoding="UTF-8" ?>
<scene title="Test" width="100" height="100" bgcolor="#ff000000" totalTime="5000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="5000" fillType="color" s=".rect">
    <fillColor value="#ffff0000" />
  </shape>
</scene>
"##;

        let config = ExportJobConfig {
            scene_xml: scene_xml.to_string(),
            format: ExportFormat::Mp4,
            output_path: out.clone(),
            width: 100,
            height: 100,
            fps: 30,
            start_time: 0,
            end_time: 5000,
            use_gpu: false,
            quality: 85,
            audio: false,
            base_dir: None,
        };

        let id = queue.add(config).unwrap();
        let _ = queue.cancel(id);
        queue.shutdown();
    }
}
