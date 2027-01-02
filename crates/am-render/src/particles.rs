//! Deterministic seeded 2D particle system with gravity, drag, size/alpha curves, and bounds.

pub const MAX_PARTICLES: usize = 16_384;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub lifetime: f32,
    pub size: f32,
    pub rotation: f32,
    pub spin: f32,
    pub color: [u8; 4],
}

impl Particle {
    pub fn life_t(&self) -> f32 {
        if self.lifetime <= 1e-5 {
            1.0
        } else {
            (self.age / self.lifetime).clamp(0.0, 1.0)
        }
    }

    pub fn is_alive(&self) -> bool {
        self.age < self.lifetime
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EmitterConfig {
    pub origin_x: f32,
    pub origin_y: f32,
    pub rate_per_sec: f32,
    pub speed_min: f32,
    pub speed_max: f32,
    pub angle_deg: f32,
    pub spread_deg: f32,
    pub gravity_x: f32,
    pub gravity_y: f32,
    pub drag: f32,
    pub lifetime_min: f32,
    pub lifetime_max: f32,
    pub size_start: f32,
    pub size_end: f32,
    pub color: [u8; 4],
    pub max_particles: usize,
}

impl Default for EmitterConfig {
    fn default() -> Self {
        Self {
            origin_x: 0.0,
            origin_y: 0.0,
            rate_per_sec: 40.0,
            speed_min: 60.0,
            speed_max: 180.0,
            angle_deg: -90.0,
            spread_deg: 60.0,
            gravity_x: 0.0,
            gravity_y: 120.0,
            drag: 0.2,
            lifetime_min: 0.5,
            lifetime_max: 1.5,
            size_start: 8.0,
            size_end: 1.0,
            color: [255, 255, 255, 255],
            max_particles: 1024,
        }
    }
}

pub struct ParticleSystem {
    pub config: EmitterConfig,
    pub particles: Vec<Particle>,
    emit_accum: f32,
    rng_state: u64,
}

impl ParticleSystem {
    pub fn new(config: EmitterConfig, seed: u64) -> Self {
        Self {
            config,
            particles: Vec::new(),
            emit_accum: 0.0,
            rng_state: seed.max(1),
        }
    }

    pub fn burst(&mut self, count: usize) {
        let cap = self.config.max_particles.min(MAX_PARTICLES);
        for _ in 0..count {
            if self.particles.len() >= cap {
                break;
            }
            let p = self.spawn_one();
            self.particles.push(p);
        }
    }

    pub fn step(&mut self, dt_secs: f32) {
        if !dt_secs.is_finite() || dt_secs <= 0.0 {
            return;
        }
        let dt = dt_secs.min(0.25);
        let cap = self.config.max_particles.min(MAX_PARTICLES);

        self.emit_accum += self.config.rate_per_sec.max(0.0) * dt;
        while self.emit_accum >= 1.0 && self.particles.len() < cap {
            self.emit_accum -= 1.0;
            let p = self.spawn_one();
            self.particles.push(p);
        }
        if self.emit_accum > cap as f32 {
            self.emit_accum = 0.0;
        }

        let drag_factor = (1.0 - self.config.drag.clamp(0.0, 5.0) * dt).max(0.0);
        let gx = self.config.gravity_x;
        let gy = self.config.gravity_y;
        let s0 = self.config.size_start;
        let s1 = self.config.size_end;
        let base_alpha = self.config.color[3] as f32;

        for p in &mut self.particles {
            p.age += dt;
            p.vx = (p.vx + gx * dt) * drag_factor;
            p.vy = (p.vy + gy * dt) * drag_factor;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.rotation += p.spin * dt;
            let t = p.life_t();
            p.size = s0 + (s1 - s0) * t;
            p.color[3] = (base_alpha * (1.0 - t)).round().clamp(0.0, 255.0) as u8;
        }
        self.particles.retain(Particle::is_alive);
    }

    fn spawn_one(&mut self) -> Particle {
        let deg_to_rad = std::f32::consts::PI / 180.0;
        let spread = (self.next_f32() - 0.5) * self.config.spread_deg;
        let angle = (self.config.angle_deg + spread) * deg_to_rad;
        let speed = lerp(
            self.config.speed_min,
            self.config.speed_max,
            self.next_f32(),
        );
        let lifetime = lerp(
            self.config.lifetime_min.max(0.05),
            self.config.lifetime_max.max(0.05),
            self.next_f32(),
        );
        Particle {
            x: self.config.origin_x,
            y: self.config.origin_y,
            vx: angle.cos() * speed,
            vy: angle.sin() * speed,
            age: 0.0,
            lifetime,
            size: self.config.size_start,
            rotation: self.next_f32() * std::f32::consts::TAU,
            spin: (self.next_f32() - 0.5) * 4.0,
            color: self.config.color,
        }
    }

    fn next_f32(&mut self) -> f32 {
        // xorshift64*
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        let v = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        ((v >> 40) as f32) / ((1u32 << 24) as f32)
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn burst_and_step_advances_and_expires() {
        let mut sys = ParticleSystem::new(
            EmitterConfig {
                rate_per_sec: 0.0,
                lifetime_min: 0.2,
                lifetime_max: 0.2,
                ..EmitterConfig::default()
            },
            7,
        );
        sys.burst(16);
        assert_eq!(sys.particles.len(), 16);
        sys.step(0.1);
        assert_eq!(sys.particles.len(), 16);
        sys.step(0.2);
        assert_eq!(sys.particles.len(), 0);
    }
}
