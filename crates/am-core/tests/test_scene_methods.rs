// Generated comprehensive tests for am-core
#![allow(clippy::too_many_lines)]
#![allow(non_snake_case)]
#![allow(unused_imports)]

use am_core::color::{argb_channels, format_color, lerp_color, parse_color};
use am_core::easing::Easing;
use am_core::effects::EffectCatalog;
use am_core::scene::{blend_values, value_at};
use am_core::{Scene, XmlNode};
use std::path::Path;

fn between(x: u8, y: u8, value: u8) -> bool {
    let lo = x.min(y) as i32 - 1;
    let hi = x.max(y) as i32 + 1;
    let v = value as i32;
    v >= lo && v <= hi
}

#[test]
fn scene_method_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_30() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_31() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_32() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_33() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_34() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_35() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_36() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_37() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_38() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_39() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_40() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_41() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_42() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_43() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_44() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_45() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_46() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_47() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_48() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}

#[test]
fn scene_method_49() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
    assert!(!scene.layers_at(0).is_empty());
    scene.set_layer_hidden(id, true);
    assert!(scene.layers_at(0)[0].hidden());
    scene.set_layer_hidden(id, false);
    assert!(!scene.layers_at(0)[0].hidden());
    let new_id = scene.duplicate_layer(id).unwrap();
    assert_ne!(new_id, id);
    assert!(scene.remove_layer(id));
    assert!(scene.layer_node(id).is_none());
    assert!(scene.layer_node(new_id).is_some());
}
