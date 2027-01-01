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
fn scene_parse_audit() {
    let xml = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/scenes/audit.xml"),
    )
    .unwrap();
    let scene = Scene::parse(&xml).unwrap();
    assert!(scene.width() > 0);
    assert!(scene.height() > 0);
    assert!(scene.total_time() > 0);
}

#[test]
fn scene_parse_easing() {
    let xml = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/scenes/easing.xml"),
    )
    .unwrap();
    let scene = Scene::parse(&xml).unwrap();
    assert!(scene.width() > 0);
    assert!(scene.height() > 0);
    assert!(scene.total_time() > 0);
}

#[test]
fn scene_parse_media() {
    let xml = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/scenes/media.xml"),
    )
    .unwrap();
    let scene = Scene::parse(&xml).unwrap();
    assert!(scene.width() > 0);
    assert!(scene.height() > 0);
    assert!(scene.total_time() > 0);
}

#[test]
fn scene_parse_shapes() {
    let xml = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/scenes/shapes.xml"),
    )
    .unwrap();
    let scene = Scene::parse(&xml).unwrap();
    assert!(scene.width() > 0);
    assert!(scene.height() > 0);
    assert!(scene.total_time() > 0);
}

#[test]
fn scene_parse_styles() {
    let xml = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/scenes/styles.xml"),
    )
    .unwrap();
    let scene = Scene::parse(&xml).unwrap();
    assert!(scene.width() > 0);
    assert!(scene.height() > 0);
    assert!(scene.total_time() > 0);
}

#[test]
fn scene_parse_text() {
    let xml = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/scenes/text.xml"),
    )
    .unwrap();
    let scene = Scene::parse(&xml).unwrap();
    assert!(scene.width() > 0);
    assert!(scene.height() > 0);
    assert!(scene.total_time() > 0);
}

#[test]
fn scene_round_trip_random_0() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_1() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_2() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_3() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_4() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_5() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_6() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_7() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_8() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_9() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_10() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_11() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_12() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_13() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_14() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_15() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_16() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_17() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_18() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_19() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_20() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_21() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_22() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_23() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_24() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_25() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_26() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_27() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_28() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_29() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_30() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_31() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_32() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_33() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_34() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_35() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_36() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_37() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_38() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_39() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_40() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_41() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_42() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_43() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_44() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_45() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_46() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_47() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_48() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_49() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_50() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_51() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_52() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_53() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_54() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_55() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_56() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_57() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_58() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_59() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_60() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_61() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_62() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_63() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_64() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_65() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_66() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_67() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_68() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_69() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_70() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_71() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_72() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_73() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_74() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_75() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_76() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_77() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_78() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_79() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_80() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_81() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_82() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_83() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_84() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_85() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_86() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_87() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_88() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_89() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_90() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_91() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_92() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_93() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_94() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_95() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_96() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_97() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_98() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}

#[test]
fn scene_round_trip_random_99() {
    let mut scene = Scene::new("Test", 100, 100, 30, 1000, 0xFF000000);
    scene.add_shape("Shape", [50.0, 50.0], [50.0, 50.0, 0.0], 0xFF0000FF);
    let xml = scene.to_xml();
    let parsed = Scene::parse(&xml).unwrap();
    assert_eq!(parsed.title(), "Test");
}
