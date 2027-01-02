//! Critically/under/over-damped harmonic spring physics for UI animations and secondary motion.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringParams {
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
}

impl Default for SpringParams {
    fn default() -> Self {
        Self {
            stiffness: 180.0,
            damping: 20.0,
            mass: 1.0,
        }
    }
}

impl SpringParams {
    pub fn snappy() -> Self {
        Self {
            stiffness: 400.0,
            damping: 32.0,
            mass: 1.0,
        }
    }

    pub fn bouncy() -> Self {
        Self {
            stiffness: 220.0,
            damping: 12.0,
            mass: 1.0,
        }
    }

    pub fn gentle() -> Self {
        Self {
            stiffness: 100.0,
            damping: 18.0,
            mass: 1.0,
        }
    }

    /// Damping ratio `zeta`: `< 1` underdamped, `= 1` critical, `> 1` overdamped.
    pub fn damping_ratio(&self) -> f32 {
        let m = self.mass.max(1e-4);
        let k = self.stiffness.max(1e-4);
        let c = self.damping.max(0.0);
        c / (2.0 * (k * m).sqrt())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringState {
    pub value: f32,
    pub velocity: f32,
    pub target: f32,
    pub params: SpringParams,
}

impl SpringState {
    pub fn new(initial: f32, target: f32, params: SpringParams) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target,
            params,
        }
    }

    /// Advances the spring using semi-implicit Euler substepping for numerical stability.
    pub fn step(&mut self, dt_sec: f32) {
        if !dt_sec.is_finite() || dt_sec <= 0.0 {
            return;
        }
        let total_dt = dt_sec.min(0.25);
        let substeps = ((total_dt / 0.004).ceil() as usize).clamp(1, 64);
        let h = total_dt / substeps as f32;
        let k = self.params.stiffness.max(1e-3);
        let c = self.params.damping.max(0.0);
        let m = self.params.mass.max(1e-3);

        for _ in 0..substeps {
            let force = -k * (self.value - self.target) - c * self.velocity;
            let accel = force / m;
            self.velocity += accel * h;
            self.value += self.velocity * h;
        }
        if !self.value.is_finite() || !self.velocity.is_finite() {
            self.value = self.target;
            self.velocity = 0.0;
        }
    }

    pub fn is_settled(&self, pos_tol: f32, vel_tol: f32) -> bool {
        (self.value - self.target).abs() <= pos_tol.max(1e-5)
            && self.velocity.abs() <= vel_tol.max(1e-5)
    }

    /// Samples a spring response curve over `duration_sec`.
    pub fn sample_curve(
        initial: f32,
        target: f32,
        params: SpringParams,
        duration_sec: f32,
        samples: usize,
    ) -> Vec<f32> {
        let count = samples.clamp(2, 1024);
        let dt = duration_sec.max(0.01) / (count - 1) as f32;
        let mut s = Self::new(initial, target, params);
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            if i > 0 {
                s.step(dt);
            }
            out.push(s.value);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_converges_to_target() {
        let mut s = SpringState::new(0.0, 100.0, SpringParams::snappy());
        for _ in 0..60 {
            s.step(1.0 / 60.0);
        }
        assert!(s.is_settled(0.5, 1.0));
    }

    #[test]
    fn bouncy_spring_overshoots() {
        let curve = SpringState::sample_curve(0.0, 1.0, SpringParams::bouncy(), 1.5, 90);
        let peak = curve.iter().copied().fold(0.0f32, f32::max);
        assert!(peak > 1.05);
    }
}
