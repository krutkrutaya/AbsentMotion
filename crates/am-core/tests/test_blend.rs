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
fn blend_mode_multiply() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="multiply">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("multiply"));
}

#[test]
fn blend_mode_screen() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="screen">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("screen"));
}

#[test]
fn blend_mode_overlay() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="overlay">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("overlay"));
}

#[test]
fn blend_mode_darken() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="darken">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("darken"));
}

#[test]
fn blend_mode_lighten() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="lighten">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("lighten"));
}

#[test]
fn blend_mode_color_dodge() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="color-dodge">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("color-dodge"));
}

#[test]
fn blend_mode_color_burn() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="color-burn">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("color-burn"));
}

#[test]
fn blend_mode_hard_light() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="hard-light">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("hard-light"));
}

#[test]
fn blend_mode_soft_light() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="soft-light">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("soft-light"));
}

#[test]
fn blend_mode_difference() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="difference">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("difference"));
}

#[test]
fn blend_mode_exclusion() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="exclusion">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("exclusion"));
}

#[test]
fn blend_mode_hue() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="hue">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("hue"));
}

#[test]
fn blend_mode_saturation() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="saturation">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("saturation"));
}

#[test]
fn blend_mode_color() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="color">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("color"));
}

#[test]
fn blend_mode_luminosity() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Blend" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect" blending="luminosity">
    <fillColor value="#ff808080" />
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    assert!(layer.node.get("blending") == Some("luminosity"));
}
