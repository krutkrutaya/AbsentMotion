//! Layer structure operations: trim, split, time-shift, and cycle-safe parenting.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/editor/StructureActions.kt`.

use crate::scene::Scene;

/// Trim a layer's start/end bounds to `[new_start, new_end]` (minimum 1 ms duration).
pub fn trim_layer(scene: &mut Scene, layer_id: i64, new_start: i32, new_end: i32) -> bool {
    let start = new_start.max(0);
    let end = new_end.max(start.saturating_add(1));
    let ok_s = scene.set_layer_attr(layer_id, "startTime", Some(&start.to_string()));
    let ok_e = scene.set_layer_attr(layer_id, "endTime", Some(&end.to_string()));
    ok_s && ok_e
}

/// Shift a layer's `[startTime, endTime]` window by `delta_ms` without going below `0`.
pub fn shift_layer_time(scene: &mut Scene, layer_id: i64, delta_ms: i32) -> bool {
    let Some(node) = scene.layer_node(layer_id) else {
        return false;
    };
    let start = node
        .get("startTime")
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(0);
    let end = node
        .get("endTime")
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(start.saturating_add(1000));
    let duration = end.saturating_sub(start).max(1);
    let next_start = start.saturating_add(delta_ms).max(0);
    trim_layer(
        scene,
        layer_id,
        next_start,
        next_start.saturating_add(duration),
    )
}

/// Split a layer at `split_ms`, returning the new right-hand layer id if `split_ms` is strictly inside.
pub fn split_layer_at(scene: &mut Scene, layer_id: i64, split_ms: i32) -> Option<i64> {
    let (start, end) = {
        let node = scene.layer_node(layer_id)?;
        let s = node.get("startTime")?.parse::<i32>().ok()?;
        let e = node.get("endTime")?.parse::<i32>().ok()?;
        (s, e)
    };
    if split_ms <= start || split_ms >= end {
        return None;
    }
    let right_id = scene.duplicate_layer(layer_id)?;
    let _ = trim_layer(scene, layer_id, start, split_ms);
    let _ = trim_layer(scene, right_id, split_ms, end);
    Some(right_id)
}

/// Assign `parent_id` to `child_id`, rejecting self-parenting and cycles.
pub fn set_layer_parent(
    scene: &mut Scene,
    child_id: i64,
    parent_id: Option<i64>,
) -> Result<(), String> {
    if scene.layer_node(child_id).is_none() {
        return Err(format!("child layer {child_id} not found"));
    }
    let Some(pid) = parent_id else {
        scene.set_layer_attr(child_id, "parent", None);
        return Ok(());
    };
    if pid == child_id {
        return Err("layer cannot be parented to itself".to_string());
    }
    if scene.layer_node(pid).is_none() {
        return Err(format!("parent layer {pid} not found"));
    }
    // Walk ancestors of `pid` to guarantee no cycle (bounded by total layer count).
    let max_steps = scene.layer_nodes().len().saturating_add(1);
    let mut cursor = Some(pid);
    for _ in 0..max_steps {
        let Some(cur_id) = cursor else {
            break;
        };
        if cur_id == child_id {
            return Err("parenting would create a cycle".to_string());
        }
        cursor = scene
            .layer_node(cur_id)
            .and_then(|n| n.get("parent"))
            .and_then(|p| p.parse::<i64>().ok());
    }
    scene.set_layer_attr(child_id, "parent", Some(&pid.to_string()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_shift_and_cycle_safe_parenting() {
        let mut scene = Scene::new("Ops", 640, 360, 30, 2000, 0xFF00_0000);
        let a = scene.add_shape("A", [100.0, 100.0], [100.0, 100.0, 0.0], 0xFFFF_0000);
        let b = scene.add_shape("B", [100.0, 100.0], [200.0, 100.0, 0.0], 0xFF00_FF00);

        let right = split_layer_at(&mut scene, a, 1000).unwrap();
        assert_eq!(scene.layer_node(a).unwrap().get("endTime"), Some("1000"));
        assert_eq!(
            scene.layer_node(right).unwrap().get("startTime"),
            Some("1000")
        );

        assert!(shift_layer_time(&mut scene, b, 250));
        assert_eq!(scene.layer_node(b).unwrap().get("startTime"), Some("250"));

        assert!(set_layer_parent(&mut scene, b, Some(a)).is_ok());
        assert!(set_layer_parent(&mut scene, a, Some(a)).is_err());
        assert!(set_layer_parent(&mut scene, a, Some(b)).is_err());
    }
}
