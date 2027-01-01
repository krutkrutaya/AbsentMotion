//! Audio mixer integration.
//!
//! Wraps `am_core::audio` for scene audio mixing.

use am_core::audio::{mix_scene_audio, Wav};
use std::path::Path;

/// Mix scene audio to WAV.
pub fn mix_scene_audio_to_wav(
    scene: &am_core::Scene,
    base_dir: Option<&Path>,
    duration_ms: Option<u32>,
) -> Result<Wav, String> {
    mix_scene_audio(scene, base_dir, duration_ms)
}

/// Save mixed audio to file.
pub fn save_wav(wav: &Wav, path: &Path) -> Result<(), String> {
    wav.save(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_mix() {
        let scene = am_core::Scene::new("AudioTest", 1920, 1080, 30, 1000, 0xFF000000);
        let wav = mix_scene_audio_to_wav(&scene, None, Some(1000)).unwrap();
        assert_eq!(wav.duration_ms(), 1000);
    }
}
