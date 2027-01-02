//! 2D inverse kinematics solvers: analytic 2-bone law-of-cosines IK and FABRIK chain solver.

use crate::path2d::Point2;

pub const MAX_IK_BONES: usize = 64;
pub const MAX_FABRIK_ITERS: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwoBoneResult {
    pub joint: Point2,
    pub end: Point2,
    pub reached: bool,
}

/// Solves a 2-bone analytic IK chain using the law of cosines.
/// `bend_positive` selects the elbow/knee bend side.
pub fn solve_two_bone_ik(
    root: Point2,
    target: Point2,
    len_a: f32,
    len_b: f32,
    bend_positive: bool,
) -> TwoBoneResult {
    let l1 = len_a.max(1e-4);
    let l2 = len_b.max(1e-4);
    let dx = target.x - root.x;
    let dy = target.y - root.y;
    let raw_dist = (dx * dx + dy * dy).sqrt();
    let base_angle = dy.atan2(dx);
    let max_reach = l1 + l2;
    let min_reach = (l1 - l2).abs().max(1e-4);

    if !raw_dist.is_finite() || raw_dist >= max_reach - 1e-4 {
        let dir_x = base_angle.cos();
        let dir_y = base_angle.sin();
        return TwoBoneResult {
            joint: Point2::new(root.x + dir_x * l1, root.y + dir_y * l1),
            end: Point2::new(root.x + dir_x * max_reach, root.y + dir_y * max_reach),
            reached: raw_dist <= max_reach + 1e-3,
        };
    }

    let d = raw_dist.clamp(min_reach, max_reach);
    let cos_a = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d)).clamp(-1.0, 1.0);
    let angle_a = cos_a.acos();
    let shoulder_angle = if bend_positive {
        base_angle + angle_a
    } else {
        base_angle - angle_a
    };
    let joint = Point2::new(
        root.x + shoulder_angle.cos() * l1,
        root.y + shoulder_angle.sin() * l1,
    );
    let end = Point2::new(root.x + base_angle.cos() * d, root.y + base_angle.sin() * d);
    TwoBoneResult {
        joint,
        end,
        reached: (raw_dist - d).abs() < 1e-2,
    }
}

/// Solves an arbitrary-length 2D chain using Forward And Backward Reaching Inverse Kinematics.
pub fn solve_fabrik(
    joints: &mut [Point2],
    target: Point2,
    tolerance: f32,
    max_iters: usize,
) -> bool {
    let n = joints.len();
    if n < 2 || n > MAX_IK_BONES || !target.is_finite() {
        return false;
    }
    let root = joints[0];
    let lengths: Vec<f32> = joints
        .windows(2)
        .map(|w| w[0].distance(w[1]).max(1e-4))
        .collect();
    let total_len: f32 = lengths.iter().sum();
    let tol = tolerance.max(1e-3);

    if root.distance(target) >= total_len {
        let dir = Point2::new(target.x - root.x, target.y - root.y).normalized();
        joints[0] = root;
        for i in 0..n - 1 {
            joints[i + 1] = Point2::new(
                joints[i].x + dir.x * lengths[i],
                joints[i].y + dir.y * lengths[i],
            );
        }
        return false;
    }

    let iters = max_iters.clamp(1, MAX_FABRIK_ITERS);
    for _ in 0..iters {
        if joints[n - 1].distance(target) <= tol {
            return true;
        }
        // Backward pass: pin end effector to target.
        joints[n - 1] = target;
        for i in (0..n - 1).rev() {
            let r = joints[i].distance(joints[i + 1]).max(1e-6);
            let lam = lengths[i] / r;
            joints[i] = joints[i + 1].lerp(joints[i], lam);
        }
        // Forward pass: pin root back to origin.
        joints[0] = root;
        for i in 0..n - 1 {
            let r = joints[i + 1].distance(joints[i]).max(1e-6);
            let lam = lengths[i] / r;
            joints[i + 1] = joints[i].lerp(joints[i + 1], lam);
        }
    }
    joints[n - 1].distance(target) <= tol
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_bone_ik_preserves_bone_lengths() {
        let root = Point2::new(0.0, 0.0);
        let target = Point2::new(120.0, 40.0);
        let res = solve_two_bone_ik(root, target, 100.0, 80.0, true);
        assert!(res.reached);
        assert!((root.distance(res.joint) - 100.0).abs() < 0.1);
        assert!((res.joint.distance(res.end) - 80.0).abs() < 0.1);
        assert!(res.end.distance(target) < 0.2);
    }

    #[test]
    fn fabrik_reaches_target_in_range() {
        let mut chain = vec![
            Point2::new(0.0, 0.0),
            Point2::new(50.0, 0.0),
            Point2::new(100.0, 0.0),
            Point2::new(150.0, 0.0),
        ];
        let target = Point2::new(80.0, 70.0);
        assert!(solve_fabrik(&mut chain, target, 0.5, 24));
        assert!(chain[3].distance(target) <= 0.5);
    }
}
