//! Playback engine — timeline clock with play/pause/seek/loop.
//!
//! Manages the logical playback state independent of rendering.

use am_core::Scene;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Playback state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Stopped,
    Playing,
    Paused,
}

/// Loop mode for playback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopMode {
    Off,
    Loop,
    PingPong,
}

/// Playback controller — manages time, speed, loop mode.
#[derive(Debug)]
pub struct Playback {
    scene: Arc<Scene>,
    state: Mutex<PlaybackState>,
    time_ms: Mutex<i32>,
    speed: Mutex<f32>,
    loop_mode: Mutex<LoopMode>,
    loop_start: Mutex<i32>,
    loop_end: Mutex<i32>,
    last_update: Mutex<Option<Instant>>,
}

impl Playback {
    /// Create a new playback controller for a scene.
    pub fn new(scene: Arc<Scene>) -> Self {
        let total = scene.total_time().max(1) as i32;
        Self {
            scene,
            state: Mutex::new(PlaybackState::Stopped),
            time_ms: Mutex::new(0),
            speed: Mutex::new(1.0),
            loop_mode: Mutex::new(LoopMode::Off),
            loop_start: Mutex::new(0),
            loop_end: Mutex::new(total),
            last_update: Mutex::new(None),
        }
    }

    /// Get current state.
    pub fn state(&self) -> PlaybackState {
        *self.state.lock().unwrap()
    }

    /// Get current time in ms.
    pub fn time_ms(&self) -> i32 {
        *self.time_ms.lock().unwrap()
    }

    /// Get playback speed multiplier.
    pub fn speed(&self) -> f32 {
        *self.speed.lock().unwrap()
    }

    /// Get loop mode.
    pub fn loop_mode(&self) -> LoopMode {
        *self.loop_mode.lock().unwrap()
    }

    /// Get loop range (start, end) in ms.
    pub fn loop_range(&self) -> (i32, i32) {
        let start = *self.loop_start.lock().unwrap();
        let end = *self.loop_end.lock().unwrap();
        (start, end)
    }

    /// Total scene duration.
    pub fn total_time(&self) -> i32 {
        self.scene.total_time().max(1) as i32
    }

    /// Set playback state.
    pub fn set_state(&self, state: PlaybackState) {
        *self.state.lock().unwrap() = state;
        if state == PlaybackState::Playing {
            *self.last_update.lock().unwrap() = Some(Instant::now());
        }
    }

    /// Toggle play/pause.
    pub fn toggle_play(&self) {
        let mut state = self.state.lock().unwrap();
        *state = match *state {
            PlaybackState::Playing => PlaybackState::Paused,
            PlaybackState::Paused | PlaybackState::Stopped => PlaybackState::Playing,
        };
        if *state == PlaybackState::Playing {
            *self.last_update.lock().unwrap() = Some(Instant::now());
        }
    }

    /// Set playback speed (0.0 to 10.0).
    pub fn set_speed(&self, speed: f32) {
        let speed = speed.clamp(0.0, 10.0);
        *self.speed.lock().unwrap() = speed;
    }

    /// Set loop mode.
    pub fn set_loop_mode(&self, mode: LoopMode) {
        *self.loop_mode.lock().unwrap() = mode;
    }

    /// Set loop range.
    pub fn set_loop_range(&self, start_ms: i32, end_ms: i32) {
        let total = self.total_time();
        *self.loop_start.lock().unwrap() = start_ms.clamp(0, total);
        *self.loop_end.lock().unwrap() = end_ms.clamp(0, total);
    }

    /// Seek to time (clamps to scene duration).
    pub fn seek(&self, time_ms: i32) {
        let total = self.total_time();
        let clamped = time_ms.clamp(0, total);
        *self.time_ms.lock().unwrap() = clamped;
    }

    /// Seek to frame index.
    pub fn seek_frame(&self, frame: u32) {
        let fps = self.scene.fps().max(1) as f32;
        let time_ms = (frame as f32 * 1000.0 / fps) as i32;
        self.seek(time_ms);
    }

    /// Advance time by delta (respects speed, loop mode).
    /// Returns the new time_ms.
    pub fn advance(&self, delta: Duration) -> i32 {
        let speed = *self.speed.lock().unwrap();
        let state = *self.state.lock().unwrap();

        if state != PlaybackState::Playing || speed == 0.0 {
            return *self.time_ms.lock().unwrap();
        }

        let elapsed_ms = (delta.as_secs_f32() * 1000.0 * speed) as i32;
        let mut time = *self.time_ms.lock().unwrap() + elapsed_ms;

        let total = self.total_time();
        let mode = *self.loop_mode.lock().unwrap();
        let (loop_start, loop_end) = self.loop_range();

        // Apply loop logic
        match mode {
            LoopMode::Off => {
                time = time.clamp(0, total);
            }
            LoopMode::Loop => {
                let range = loop_end - loop_start;
                if range > 0 {
                    while time >= loop_end {
                        time = loop_start + (time - loop_end) % range;
                    }
                    while time < loop_start {
                        time = loop_end - (loop_start - time) % range;
                    }
                } else {
                    time = time.clamp(loop_start, loop_end);
                }
            }
            LoopMode::PingPong => {
                let range = loop_end - loop_start;
                if range > 0 {
                    let mut pos = (time - loop_start) % (2 * range);
                    if pos < 0 {
                        pos += 2 * range;
                    }
                    if pos >= range {
                        pos = 2 * range - pos;
                    }
                    time = loop_start + pos;
                } else {
                    time = loop_start;
                }
            }
        }

        let new_time = time.clamp(0, total);
        *self.time_ms.lock().unwrap() = new_time;
        *self.last_update.lock().unwrap() = Some(Instant::now());
        new_time
    }

    /// Update time from external source (e.g., render loop).
    pub fn set_time(&self, time_ms: i32) {
        *self.time_ms.lock().unwrap() = time_ms.clamp(0, self.total_time());
    }

    /// Get current frame index at scene FPS.
    pub fn current_frame(&self) -> u32 {
        let fps = self.scene.fps().max(1) as f32;
        ((self.time_ms() as f32 / 1000.0) * fps) as u32
    }

    /// Get normalized progress (0.0–1.0).
    pub fn progress(&self) -> f32 {
        let total = self.total_time() as f32;
        if total == 0.0 {
            0.0
        } else {
            self.time_ms() as f32 / total
        }
    }

    /// Reset to beginning.
    pub fn reset(&self) {
        *self.time_ms.lock().unwrap() = 0;
        *self.state.lock().unwrap() = PlaybackState::Stopped;
        *self.last_update.lock().unwrap() = None;
    }
}

impl Default for Playback {
    fn default() -> Self {
        let scene = Arc::new(Scene::new("Default", 1920, 1080, 30, 10000, 0xFF000000));
        Self::new(scene)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use am_core::Scene;

    fn make_scene() -> Arc<Scene> {
        Arc::new(Scene::new("Default", 1920, 1080, 30, 10000, 0xFF000000))
    }

    #[test]
    fn playback_basic() {
        let scene = make_scene();
        let pb = Playback::new(scene);

        assert_eq!(pb.state(), PlaybackState::Stopped);
        assert_eq!(pb.time_ms(), 0);

        pb.set_state(PlaybackState::Playing);
        assert_eq!(pb.state(), PlaybackState::Playing);

        pb.seek(5000);
        assert_eq!(pb.time_ms(), 5000);

        pb.seek(15000); // clamps to total
        assert_eq!(pb.time_ms(), 10000);
    }

    #[test]
    fn playback_speed() {
        let scene = make_scene();
        let pb = Playback::new(scene);

        pb.set_speed(2.0);
        assert_eq!(pb.speed(), 2.0);

        pb.set_speed(20.0); // clamps
        assert_eq!(pb.speed(), 10.0);
    }

    #[test]
    fn playback_loop_mode() {
        let scene = make_scene();
        let pb = Playback::new(scene);

        pb.set_state(PlaybackState::Playing);
        pb.set_loop_mode(LoopMode::Loop);
        pb.set_loop_range(2000, 8000);

        pb.seek(7000);
        pb.advance(Duration::from_millis(2000));
        assert_eq!(pb.time_ms(), 3000);
    }

    #[test]
    fn playback_pingpong() {
        let scene = make_scene();
        let pb = Playback::new(scene);

        pb.set_loop_mode(LoopMode::PingPong);
        pb.set_loop_range(0, 5000);

        pb.seek(4000);
        pb.advance(Duration::from_millis(2000));
        assert_eq!(pb.time_ms(), 4000);
    }

    #[test]
    fn playback_frame_seek() {
        let scene = make_scene();
        let pb = Playback::new(scene);

        pb.seek_frame(30); // frame 30 at 30fps = 1000ms
        assert_eq!(pb.time_ms(), 1000);
    }
}
