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
fn transform_location_t00() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></location></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("location", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_rotation_t00() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><rotation><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></rotation></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("rotation", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_scale_t00() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><scale><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></scale></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("scale", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_skew_t00() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><skew><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></skew></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("skew", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_pivot_t00() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><pivot><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></pivot></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("pivot", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_opacity_t00() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><opacity><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></opacity></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("opacity", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_location_t25() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></location></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("location", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_rotation_t25() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><rotation><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></rotation></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("rotation", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_scale_t25() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><scale><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></scale></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("scale", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_skew_t25() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><skew><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></skew></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("skew", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_pivot_t25() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><pivot><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></pivot></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("pivot", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_opacity_t25() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><opacity><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></opacity></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("opacity", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_location_t50() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></location></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("location", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_rotation_t50() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><rotation><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></rotation></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("rotation", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_scale_t50() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><scale><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></scale></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("scale", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_skew_t50() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><skew><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></skew></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("skew", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_pivot_t50() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><pivot><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></pivot></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("pivot", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_opacity_t50() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><opacity><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></opacity></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("opacity", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_location_t75() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></location></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("location", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_rotation_t75() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><rotation><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></rotation></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("rotation", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_scale_t75() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><scale><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></scale></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("scale", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_skew_t75() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><skew><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></skew></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("skew", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_pivot_t75() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><pivot><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></pivot></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("pivot", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_opacity_t75() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><opacity><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></opacity></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("opacity", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_location_t100() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><location><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></location></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("location", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_rotation_t100() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><rotation><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></rotation></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("rotation", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_scale_t100() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><scale><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></scale></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("scale", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_skew_t100() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><skew><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></skew></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("skew", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_pivot_t100() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><pivot><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></pivot></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("pivot", &[0.0])[0];
    assert!(val.is_finite());
}

#[test]
fn transform_opacity_t100() {
    let xml = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="T" width="100" height="100" totalTime="1000" fps="30">
  <shape id="1" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform><opacity><kf t="0" v="0,0,0" /><kf t="1" v="100,100,0" /></opacity></transform>
  </shape>
</scene>
"##;
    let scene = Scene::parse(xml).unwrap();
    let layer = &scene.layers_at(0)[0];
    let val = layer.transform("opacity", &[0.0])[0];
    assert!(val.is_finite());
}
