//! iOS 17+ scene phase state machine, memory pressure trim, and thermal scaling policy.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenePhase {
    Active,
    Inactive,
    Background,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IosThermalState {
    Nominal,
    Fair,
    Serious,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IosRuntimePolicy {
    pub min_ios_major: u8,
    pub cache_budget_bytes: usize,
    pub max_render_dim: u32,
    pub preferred_fps: u32,
    pub enable_metal_fx: bool,
}

impl Default for IosRuntimePolicy {
    fn default() -> Self {
        Self {
            min_ios_major: 17,
            cache_budget_bytes: 64 * 1024 * 1024,
            max_render_dim: 4096,
            preferred_fps: 60,
            enable_metal_fx: true,
        }
    }
}

impl IosRuntimePolicy {
    pub fn on_scene_phase(&mut self, phase: ScenePhase) -> usize {
        match phase {
            ScenePhase::Active => self.cache_budget_bytes,
            ScenePhase::Inactive => self.cache_budget_bytes / 2,
            ScenePhase::Background => 0,
        }
    }

    pub fn on_memory_warning(&mut self) -> usize {
        self.cache_budget_bytes = (self.cache_budget_bytes / 2).max(8 * 1024 * 1024);
        0
    }

    pub fn on_thermal_change(&mut self, state: IosThermalState, promotion_120hz: bool) {
        match state {
            IosThermalState::Nominal => {
                self.preferred_fps = if promotion_120hz { 120 } else { 60 };
                self.enable_metal_fx = true;
            }
            IosThermalState::Fair => {
                self.preferred_fps = 60;
                self.enable_metal_fx = true;
            }
            IosThermalState::Serious => {
                self.preferred_fps = 30;
                self.max_render_dim = self.max_render_dim.min(1920);
            }
            IosThermalState::Critical => {
                self.preferred_fps = 24;
                self.max_render_dim = self.max_render_dim.min(1280);
                self.enable_metal_fx = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ios_policy_targets_ios_17_and_scales_thermally() {
        let mut p = IosRuntimePolicy::default();
        assert_eq!(p.min_ios_major, 17);
        p.on_thermal_change(IosThermalState::Nominal, true);
        assert_eq!(p.preferred_fps, 120);
        p.on_thermal_change(IosThermalState::Critical, true);
        assert_eq!(p.preferred_fps, 24);
        assert!(!p.enable_metal_fx);
        assert_eq!(p.on_scene_phase(ScenePhase::Background), 0);
    }
}
