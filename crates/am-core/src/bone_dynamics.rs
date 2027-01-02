//! Damped spring / Verlet secondary motion chain for bone/hair/ribbon dynamics.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/editor/BoneDynamics.kt`.

/// One node in a 2D Verlet dynamics chain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneNode {
    pub x: f32,
    pub y: f32,
    pub prev_x: f32,
    pub prev_y: f32,
    pub pinned: bool,
}

impl BoneNode {
    /// Construct a node starting at rest at `(x, y)`.
    pub fn new(x: f32, y: f32, pinned: bool) -> Self {
        Self {
            x,
            y,
            prev_x: x,
            prev_y: y,
            pinned,
        }
    }
}

/// Physical parameters for simulating a [`BoneChain`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DynamicsParams {
    pub gravity_x: f32,
    pub gravity_y: f32,
    pub damping: f32,
    pub constraint_iters: usize,
}

impl Default for DynamicsParams {
    fn default() -> Self {
        Self {
            gravity_x: 0.0,
            gravity_y: 980.0,
            damping: 0.96,
            constraint_iters: 4,
        }
    }
}

/// Connected chain of Verlet particles with fixed rest segment lengths.
#[derive(Debug, Clone)]
pub struct BoneChain {
    pub nodes: Vec<BoneNode>,
    rest_lengths: Vec<f32>,
}

impl BoneChain {
    /// Build a chain from an ordered list of nodes (first node is typically pinned).
    pub fn new(nodes: Vec<BoneNode>) -> Self {
        let rest_lengths = nodes
            .windows(2)
            .map(|w| {
                let dx = w[1].x - w[0].x;
                let dy = w[1].y - w[0].y;
                (dx * dx + dy * dy).sqrt().max(1e-3)
            })
            .collect();
        Self {
            nodes,
            rest_lengths,
        }
    }

    /// Move the root (pinned) node to `(x, y)`.
    pub fn set_root(&mut self, x: f32, y: f32) {
        if let Some(root) = self.nodes.first_mut() {
            if x.is_finite() && y.is_finite() {
                root.x = x;
                root.y = y;
                root.prev_x = x;
                root.prev_y = y;
            }
        }
    }

    /// Advance the simulation by `dt` seconds (clamped to `[0.0, 0.05]` for stability).
    pub fn step(&mut self, dt: f32, params: DynamicsParams) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.05)
        } else {
            0.0
        };
        if dt == 0.0 || self.nodes.len() < 2 {
            return;
        }
        let damp = params.damping.clamp(0.0, 1.0);
        let dt_sq = dt * dt;

        for node in &mut self.nodes {
            if node.pinned {
                continue;
            }
            let vx = (node.x - node.prev_x) * damp;
            let vy = (node.y - node.prev_y) * damp;
            node.prev_x = node.x;
            node.prev_y = node.y;
            node.x += vx + params.gravity_x * dt_sq;
            node.y += vy + params.gravity_y * dt_sq;
        }

        let iters = params.constraint_iters.clamp(1, 32);
        for _ in 0..iters {
            for (i, &rest) in self.rest_lengths.iter().enumerate() {
                let a = self.nodes[i];
                let b = self.nodes[i + 1];
                let dx = b.x - a.x;
                let dy = b.y - a.y;
                let dist = (dx * dx + dy * dy).sqrt().max(1e-5);
                let diff = (dist - rest) / dist;

                match (a.pinned, b.pinned) {
                    (true, false) => {
                        self.nodes[i + 1].x -= dx * diff;
                        self.nodes[i + 1].y -= dy * diff;
                    }
                    (false, true) => {
                        self.nodes[i].x += dx * diff;
                        self.nodes[i].y += dy * diff;
                    }
                    (false, false) => {
                        self.nodes[i].x += dx * diff * 0.5;
                        self.nodes[i].y += dy * diff * 0.5;
                        self.nodes[i + 1].x -= dx * diff * 0.5;
                        self.nodes[i + 1].y -= dy * diff * 0.5;
                    }
                    (true, true) => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_preserves_rest_length_under_gravity() {
        let mut chain = BoneChain::new(vec![
            BoneNode::new(0.0, 0.0, true),
            BoneNode::new(50.0, 0.0, false),
            BoneNode::new(100.0, 0.0, false),
        ]);
        let params = DynamicsParams::default();
        for _ in 0..60 {
            chain.step(1.0 / 60.0, params);
        }
        assert_eq!((chain.nodes[0].x, chain.nodes[0].y), (0.0, 0.0));
        assert!(chain.nodes[2].y > 10.0);
        let dx = chain.nodes[1].x - chain.nodes[0].x;
        let dy = chain.nodes[1].y - chain.nodes[0].y;
        assert!(((dx * dx + dy * dy).sqrt() - 50.0).abs() < 1.0);
    }
}
