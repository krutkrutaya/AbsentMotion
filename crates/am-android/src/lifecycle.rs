//! Android lifecycle, memory trim policy, thermal throttling, and API-level capability profiles.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityState {
    Created,
    Started,
    Resumed,
    Paused,
    Stopped,
    Destroyed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrimLevel {
    RunningModerate,
    RunningLow,
    RunningCritical,
    UiHidden,
    Background,
    Complete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThermalStatus {
    None,
    Light,
    Moderate,
    Severe,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AndroidBudget {
    pub cache_bytes: usize,
    pub max_preview_dim: u32,
    pub target_fps: u32,
    pub allow_gpu_effects: bool,
    pub allow_ai_features: bool,
}

impl AndroidBudget {
    /// Computes runtime budget aligned with `foss` (API 33+) vs `compat` (API 26+) flavors.
    pub fn for_api_level(api_level: u32, compat_flavor: bool) -> Self {
        if compat_flavor || api_level < 33 {
            Self {
                cache_bytes: 32 * 1024 * 1024,
                max_preview_dim: 2048,
                target_fps: 30,
                allow_gpu_effects: false,
                allow_ai_features: false,
            }
        } else {
            Self {
                cache_bytes: 64 * 1024 * 1024,
                max_preview_dim: 4096,
                target_fps: 60,
                allow_gpu_effects: true,
                allow_ai_features: true,
            }
        }
    }

    pub fn apply_trim(&mut self, level: TrimLevel) -> usize {
        let keep = match level {
            TrimLevel::RunningModerate => self.cache_bytes * 3 / 4,
            TrimLevel::RunningLow => self.cache_bytes / 2,
            TrimLevel::UiHidden | TrimLevel::Background => self.cache_bytes / 4,
            TrimLevel::RunningCritical | TrimLevel::Complete => 0,
        };
        keep
    }

    pub fn apply_thermal(&mut self, status: ThermalStatus) {
        match status {
            ThermalStatus::None | ThermalStatus::Light => {}
            ThermalStatus::Moderate => {
                self.target_fps = self.target_fps.min(30);
            }
            ThermalStatus::Severe | ThermalStatus::Critical => {
                self.target_fps = 24;
                self.max_preview_dim = self.max_preview_dim.min(1280);
                self.allow_ai_features = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compat_and_foss_budgets_match_spec() {
        let compat = AndroidBudget::for_api_level(26, true);
        let foss = AndroidBudget::for_api_level(35, false);
        assert_eq!(compat.max_preview_dim, 2048);
        assert_eq!(foss.max_preview_dim, 4096);
        assert!(!compat.allow_ai_features);
        assert!(foss.allow_ai_features);
    }

    #[test]
    fn trim_and_thermal_reduce_budget() {
        let mut b = AndroidBudget::for_api_level(35, false);
        assert_eq!(b.apply_trim(TrimLevel::RunningCritical), 0);
        b.apply_thermal(ThermalStatus::Severe);
        assert_eq!(b.target_fps, 24);
        assert!(!b.allow_ai_features);
    }
}
