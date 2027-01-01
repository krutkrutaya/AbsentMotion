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
fn text_wrap_align_left_w0() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="left" wrapWidth="0">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("left"));
}

#[test]
fn text_wrap_align_left_w100() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="left" wrapWidth="100">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("left"));
}

#[test]
fn text_wrap_align_left_w200() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="left" wrapWidth="200">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("left"));
}

#[test]
fn text_wrap_align_left_w500() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="left" wrapWidth="500">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("left"));
}

#[test]
fn text_wrap_align_center_w0() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="center" wrapWidth="0">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("center"));
}

#[test]
fn text_wrap_align_center_w100() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="center" wrapWidth="100">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("center"));
}

#[test]
fn text_wrap_align_center_w200() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="center" wrapWidth="200">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("center"));
}

#[test]
fn text_wrap_align_center_w500() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="center" wrapWidth="500">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("center"));
}

#[test]
fn text_wrap_align_right_w0() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="right" wrapWidth="0">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("right"));
}

#[test]
fn text_wrap_align_right_w100() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="right" wrapWidth="100">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("right"));
}

#[test]
fn text_wrap_align_right_w200() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="right" wrapWidth="200">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("right"));
}

#[test]
fn text_wrap_align_right_w500() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="right" wrapWidth="500">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("right"));
}

#[test]
fn text_wrap_align_justify_w0() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="justify" wrapWidth="0">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("justify"));
}

#[test]
fn text_wrap_align_justify_w100() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="justify" wrapWidth="100">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("justify"));
}

#[test]
fn text_wrap_align_justify_w200() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="justify" wrapWidth="200">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("justify"));
}

#[test]
fn text_wrap_align_justify_w500() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Text" width="200" height="100" totalTime="1000" fps="30">
  <text id="1" startTime="0" endTime="1000" fillType="color" size="24" align="justify" wrapWidth="500">
    <content>Line1\nLine2\nLine3</content>
  </text>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert_eq!(layer.node.get("align"), Some("justify"));
}
