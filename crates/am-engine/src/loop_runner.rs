//! Render loop — fixed timestep, coalescing, stats.
//!
//! Runs a render loop at target FPS, coalesces rapid edits into single renders,
//! and provides frame timing statistics.

use am_core::Scene;
use crossbeam::channel::{bounded, Receiver, Sender, TryRecvError};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// Command sent to the render loop.
#[derive(Debug)]
pub enum RenderCommand {
    /// Render a frame immediately (bypass coalescing).
    RenderNow {
        scene: Arc<Scene>,
        time_ms: i32,
        width: u32,
        height: u32,
        base_dir: Option<PathBuf>,
        respond: Sender<Result<am_render::FrameBuffer, String>>,
    },
    /// Schedule a render (coalesced with other pending renders).
    Schedule {
        scene: Arc<Scene>,
        time_ms: i32,
        width: u32,
        height: u32,
        base_dir: Option<PathBuf>,
    },
    /// Update current scene (triggers reschedule).
    UpdateScene { scene: Arc<Scene> },
    /// Update current time.
    UpdateTime { time_ms: i32 },
    /// Shutdown the loop.
    Shutdown,
}

/// Statistics for the render loop.
#[derive(Debug, Clone, Default)]
pub struct RenderLoopStats {
    pub frames_rendered: u64,
    pub frames_dropped: u64,
    pub avg_frame_time_ms: f64,
    pub last_frame_time_ms: f64,
    pub queue_depth: usize,
}

/// Render loop with fixed timestep and coalescing.
#[derive(Debug)]
pub struct RenderLoop {
    tx: Sender<RenderCommand>,
    stats: Arc<Mutex<RenderLoopStats>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl RenderLoop {
    /// Create a new render loop at target FPS.
    pub fn new(target_fps: u32) -> Self {
        Self::with_queue(target_fps, 64)
    }

    /// Create with custom queue size.
    pub fn with_queue(target_fps: u32, queue_size: usize) -> Self {
        let (tx, rx) = bounded(queue_size);
        let stats = Arc::new(Mutex::new(RenderLoopStats::default()));
        let stats_clone = stats.clone();

        let handle = thread::Builder::new()
            .name("am-render-loop".to_string())
            .spawn(move || {
                run_loop(rx, target_fps, stats_clone);
            })
            .expect("spawn render loop");

        Self {
            tx,
            stats,
            handle: Some(handle),
        }
    }

    /// Request an immediate render with response.
    pub fn render_now(
        &self,
        scene: Arc<Scene>,
        time_ms: i32,
        width: u32,
        height: u32,
        base_dir: Option<PathBuf>,
    ) -> Result<am_render::FrameBuffer, String> {
        let (tx, rx) = bounded(1);
        self.tx
            .send(RenderCommand::RenderNow {
                scene,
                time_ms,
                width,
                height,
                base_dir,
                respond: tx,
            })
            .map_err(|_| "render loop dead".to_string())?;
        rx.recv().map_err(|_| "no response".to_string())?
    }

    /// Schedule a render (coalesced).
    pub fn schedule(
        &self,
        scene: Arc<Scene>,
        time_ms: i32,
        width: u32,
        height: u32,
        base_dir: Option<PathBuf>,
    ) {
        let _ = self.tx.send(RenderCommand::Schedule {
            scene,
            time_ms,
            width,
            height,
            base_dir,
        });
    }

    /// Update scene (triggers reschedule).
    pub fn update_scene(&self, scene: Arc<Scene>) {
        let _ = self.tx.send(RenderCommand::UpdateScene { scene });
    }

    /// Update time.
    pub fn update_time(&self, time_ms: i32) {
        let _ = self.tx.send(RenderCommand::UpdateTime { time_ms });
    }

    /// Get current stats.
    pub fn stats(&self) -> RenderLoopStats {
        self.stats.lock().unwrap().clone()
    }

    /// Shutdown the loop.
    pub fn shutdown(mut self) {
        let _ = self.tx.send(RenderCommand::Shutdown);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for RenderLoop {
    fn drop(&mut self) {
        let _ = self.tx.send(RenderCommand::Shutdown);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn run_loop(rx: Receiver<RenderCommand>, target_fps: u32, stats: Arc<Mutex<RenderLoopStats>>) {
    let frame_duration = Duration::from_millis(1000 / target_fps.max(1) as u64);
    let renderer = am_render::HybridRenderer::new(true);

    let mut current_scene: Option<Arc<am_core::Scene>> = None;
    let mut current_time = 0i32;
    let mut current_width = 1920u32;
    let mut current_height = 1080u32;
    let mut current_base_dir: Option<PathBuf> = None;

    let mut pending_render = false;
    let mut next_frame_time = Instant::now();

    loop {
        let now = Instant::now();
        let sleep_time = next_frame_time.saturating_duration_since(now);

        // Process commands (non-blocking)
        loop {
            match rx.try_recv() {
                Ok(RenderCommand::RenderNow {
                    scene,
                    time_ms,
                    width,
                    height,
                    base_dir,
                    respond,
                }) => {
                    current_scene = Some(scene);
                    current_time = time_ms;
                    current_width = width;
                    current_height = height;
                    current_base_dir = base_dir;

                    let frame_start = Instant::now();
                    let frame = if let Some(scene) = &current_scene {
                        renderer.render(
                            scene,
                            current_time,
                            current_width,
                            current_height,
                            current_base_dir.as_deref(),
                        )
                    } else {
                        Err("no scene".to_string())
                    };
                    {
                        let mut s = stats.lock().unwrap();
                        if frame.is_ok() {
                            let frame_time = frame_start.elapsed().as_secs_f64() * 1000.0;
                            s.frames_rendered += 1;
                            s.last_frame_time_ms = frame_time;
                            s.avg_frame_time_ms = s.avg_frame_time_ms * 0.9 + frame_time * 0.1;
                        } else {
                            s.frames_dropped += 1;
                        }
                    }
                    let _ = respond.send(frame);
                }
                Ok(RenderCommand::Schedule {
                    scene,
                    time_ms,
                    width,
                    height,
                    base_dir,
                }) => {
                    current_scene = Some(scene);
                    current_time = time_ms;
                    current_width = width;
                    current_height = height;
                    current_base_dir = base_dir;
                    pending_render = true;
                }
                Ok(RenderCommand::UpdateScene { scene }) => {
                    current_scene = Some(scene);
                    pending_render = true;
                }
                Ok(RenderCommand::UpdateTime { time_ms }) => {
                    current_time = time_ms;
                    pending_render = true;
                }
                Ok(RenderCommand::Shutdown) => {
                    return;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }

        // Perform render if pending and we have a scene
        if pending_render {
            if let Some(scene) = &current_scene {
                let frame_start = Instant::now();
                match renderer.render(
                    scene,
                    current_time,
                    current_width,
                    current_height,
                    current_base_dir.as_deref(),
                ) {
                    Ok(_frame) => {
                        let frame_time = frame_start.elapsed().as_secs_f64() * 1000.0;
                        let mut s = stats.lock().unwrap();
                        s.frames_rendered += 1;
                        s.last_frame_time_ms = frame_time;
                        s.avg_frame_time_ms = s.avg_frame_time_ms * 0.9 + frame_time * 0.1;
                    }
                    Err(e) => {
                        let mut s = stats.lock().unwrap();
                        s.frames_dropped += 1;
                        tracing::warn!("render failed: {}", e);
                    }
                }
            }
            pending_render = false;
        }

        // Update queue depth stat
        {
            let mut s = stats.lock().unwrap();
            s.queue_depth = rx.len();
        }

        // Sleep until next frame
        if sleep_time > Duration::ZERO {
            thread::sleep(sleep_time);
        }

        next_frame_time += frame_duration;

        // Catch up if we fell behind
        while next_frame_time <= Instant::now() {
            next_frame_time += frame_duration;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use am_core::Scene;

    #[test]
    fn render_loop_basic() {
        let loop_ = RenderLoop::new(30);
        let scene = Arc::new(Scene::new("LoopTest", 100, 100, 30, 1000, 0xFF000000));

        let frame = loop_.render_now(scene, 0, 100, 100, None).unwrap();

        assert_eq!(frame.width, 100);
        assert_eq!(frame.height, 100);

        let stats = loop_.stats();
        assert!(stats.frames_rendered >= 1 || stats.frames_dropped >= 1);

        loop_.shutdown();
    }

    #[test]
    fn render_loop_schedule() {
        let loop_ = RenderLoop::with_queue(60, 16);
        let scene = Arc::new(Scene::new("LoopTest", 100, 100, 30, 1000, 0xFF000000));

        for i in 0..10 {
            loop_.schedule(scene.clone(), i * 100, 100, 100, None);
        }

        let deadline = Instant::now() + std::time::Duration::from_secs(5);
        while loop_.stats().frames_rendered == 0 && Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }

        let stats = loop_.stats();
        assert!(stats.frames_rendered > 0);

        loop_.shutdown();
    }
}
