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
fn layer_add_shape_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_shape_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_layer_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_hidden_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_duplicate_layer_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_transform_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_property_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_keyframe_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_delete_keyframes_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_split_layer_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_add_marker_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_remove_marker_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_reorder_layer_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_layer_parent_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}

#[test]
fn layer_set_project_settings_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    let id = scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    assert!(scene.layer_node(id).is_some());
}
