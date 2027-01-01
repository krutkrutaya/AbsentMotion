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
fn easing_linear_t00() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t05() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t10() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t15() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t20() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t25() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t30() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t35() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t40() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t45() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t50() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t55() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t60() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t65() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t70() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t75() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t80() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t85() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t90() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t95() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_linear_t100() {
    let e = Easing::parse(Some("linear"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t00() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t05() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t10() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t15() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t20() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t25() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t30() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t35() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t40() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t45() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t50() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t55() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t60() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t65() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t70() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t75() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t80() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t85() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t90() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t95() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuad_t100() {
    let e = Easing::parse(Some("inQuad"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t00() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t05() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t10() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t15() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t20() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t25() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t30() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t35() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t40() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t45() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t50() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t55() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t60() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t65() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t70() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t75() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t80() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t85() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t90() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t95() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuad_t100() {
    let e = Easing::parse(Some("outQuad"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t00() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t05() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t10() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t15() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t20() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t25() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t30() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t35() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t40() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t45() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t50() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t55() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t60() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t65() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t70() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t75() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t80() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t85() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t90() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t95() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuad_t100() {
    let e = Easing::parse(Some("inOutQuad"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t00() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t05() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t10() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t15() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t20() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t25() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t30() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t35() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t40() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t45() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t50() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t55() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t60() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t65() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t70() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t75() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t80() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t85() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t90() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t95() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inCubic_t100() {
    let e = Easing::parse(Some("inCubic"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t00() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t05() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t10() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t15() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t20() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t25() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t30() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t35() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t40() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t45() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t50() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t55() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t60() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t65() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t70() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t75() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t80() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t85() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t90() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t95() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_outCubic_t100() {
    let e = Easing::parse(Some("outCubic"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t00() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t05() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t10() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t15() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t20() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t25() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t30() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t35() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t40() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t45() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t50() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t55() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t60() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t65() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t70() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t75() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t80() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t85() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t90() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t95() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCubic_t100() {
    let e = Easing::parse(Some("inOutCubic"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t00() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t05() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t10() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t15() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t20() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t25() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t30() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t35() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t40() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t45() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t50() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t55() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t60() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t65() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t70() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t75() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t80() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t85() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t90() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t95() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuart_t100() {
    let e = Easing::parse(Some("inQuart"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t00() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t05() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t10() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t15() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t20() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t25() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t30() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t35() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t40() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t45() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t50() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t55() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t60() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t65() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t70() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t75() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t80() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t85() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t90() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t95() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuart_t100() {
    let e = Easing::parse(Some("outQuart"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t00() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t05() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t10() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t15() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t20() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t25() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t30() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t35() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t40() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t45() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t50() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t55() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t60() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t65() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t70() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t75() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t80() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t85() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t90() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t95() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuart_t100() {
    let e = Easing::parse(Some("inOutQuart"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t00() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t05() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t10() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t15() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t20() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t25() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t30() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t35() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t40() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t45() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t50() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t55() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t60() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t65() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t70() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t75() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t80() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t85() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t90() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t95() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inQuint_t100() {
    let e = Easing::parse(Some("inQuint"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t00() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t05() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t10() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t15() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t20() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t25() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t30() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t35() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t40() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t45() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t50() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t55() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t60() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t65() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t70() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t75() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t80() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t85() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t90() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t95() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_outQuint_t100() {
    let e = Easing::parse(Some("outQuint"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t00() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t05() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t10() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t15() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t20() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t25() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t30() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t35() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t40() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t45() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t50() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t55() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t60() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t65() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t70() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t75() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t80() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t85() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t90() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t95() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutQuint_t100() {
    let e = Easing::parse(Some("inOutQuint"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t00() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t05() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t10() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t15() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t20() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t25() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t30() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t35() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t40() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t45() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t50() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t55() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t60() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t65() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t70() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t75() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t80() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t85() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t90() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t95() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inSine_t100() {
    let e = Easing::parse(Some("inSine"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t00() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t05() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t10() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t15() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t20() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t25() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t30() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t35() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t40() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t45() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t50() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t55() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t60() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t65() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t70() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t75() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t80() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t85() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t90() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t95() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_outSine_t100() {
    let e = Easing::parse(Some("outSine"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t00() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t05() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t10() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t15() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t20() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t25() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t30() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t35() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t40() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t45() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t50() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t55() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t60() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t65() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t70() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t75() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t80() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t85() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t90() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t95() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutSine_t100() {
    let e = Easing::parse(Some("inOutSine"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t00() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t05() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t10() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t15() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t20() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t25() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t30() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t35() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t40() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t45() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t50() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t55() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t60() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t65() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t70() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t75() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t80() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t85() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t90() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t95() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inExpo_t100() {
    let e = Easing::parse(Some("inExpo"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t00() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t05() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t10() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t15() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t20() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t25() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t30() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t35() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t40() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t45() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t50() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t55() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t60() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t65() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t70() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t75() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t80() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t85() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t90() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t95() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_outExpo_t100() {
    let e = Easing::parse(Some("outExpo"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t00() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t05() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t10() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t15() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t20() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t25() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t30() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t35() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t40() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t45() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t50() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t55() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t60() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t65() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t70() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t75() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t80() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t85() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t90() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t95() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutExpo_t100() {
    let e = Easing::parse(Some("inOutExpo"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t00() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t05() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t10() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t15() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t20() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t25() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t30() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t35() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t40() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t45() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t50() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t55() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t60() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t65() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t70() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t75() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t80() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t85() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t90() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t95() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inCirc_t100() {
    let e = Easing::parse(Some("inCirc"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t00() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t05() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t10() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t15() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t20() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t25() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t30() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t35() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t40() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t45() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t50() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t55() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t60() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t65() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t70() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t75() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t80() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t85() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t90() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t95() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_outCirc_t100() {
    let e = Easing::parse(Some("outCirc"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t00() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t05() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t10() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t15() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t20() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t25() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t30() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t35() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t40() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t45() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t50() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t55() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t60() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t65() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t70() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t75() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t80() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t85() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t90() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t95() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutCirc_t100() {
    let e = Easing::parse(Some("inOutCirc"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t00() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t05() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t10() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t15() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t20() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t25() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t30() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t35() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t40() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t45() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t50() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t55() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t60() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t65() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t70() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t75() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t80() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t85() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t90() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t95() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inElastic_t100() {
    let e = Easing::parse(Some("inElastic"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t00() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t05() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t10() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t15() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t20() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t25() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t30() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t35() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t40() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t45() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t50() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t55() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t60() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t65() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t70() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t75() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t80() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t85() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t90() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t95() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_outElastic_t100() {
    let e = Easing::parse(Some("outElastic"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t00() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t05() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t10() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t15() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t20() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t25() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t30() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t35() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t40() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t45() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t50() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t55() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t60() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t65() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t70() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t75() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t80() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t85() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t90() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t95() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutElastic_t100() {
    let e = Easing::parse(Some("inOutElastic"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t00() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t05() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t10() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t15() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t20() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t25() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t30() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t35() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t40() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t45() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t50() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t55() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t60() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t65() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t70() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t75() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t80() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t85() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t90() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t95() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inBack_t100() {
    let e = Easing::parse(Some("inBack"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t00() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t05() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t10() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t15() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t20() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t25() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t30() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t35() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t40() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t45() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t50() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t55() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t60() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t65() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t70() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t75() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t80() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t85() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t90() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t95() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_outBack_t100() {
    let e = Easing::parse(Some("outBack"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t00() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t05() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t10() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t15() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t20() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t25() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t30() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t35() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t40() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t45() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t50() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t55() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t60() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t65() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t70() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t75() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t80() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t85() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t90() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t95() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBack_t100() {
    let e = Easing::parse(Some("inOutBack"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t00() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t05() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t10() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t15() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t20() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t25() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t30() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t35() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t40() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t45() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t50() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t55() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t60() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t65() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t70() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t75() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t80() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t85() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t90() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t95() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inBounce_t100() {
    let e = Easing::parse(Some("inBounce"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t00() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t05() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t10() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t15() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t20() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t25() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t30() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t35() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t40() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t45() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t50() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t55() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t60() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t65() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t70() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t75() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t80() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t85() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t90() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t95() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_outBounce_t100() {
    let e = Easing::parse(Some("outBounce"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t00() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t05() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t10() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t15() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t20() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t25() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t30() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t35() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t40() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t45() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t50() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t55() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t60() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t65() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t70() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t75() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t80() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t85() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t90() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t95() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_inOutBounce_t100() {
    let e = Easing::parse(Some("inOutBounce"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t00() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t05() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t10() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t15() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t20() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t25() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t30() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t35() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t40() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t45() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t50() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t55() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t60() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t65() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t70() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t75() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t80() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t85() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t90() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t95() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_hold_t100() {
    let e = Easing::parse(Some("hold"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t00() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t05() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t10() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t15() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t20() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t25() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t30() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t35() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t40() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t45() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t50() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t55() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t60() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t65() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t70() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t75() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t80() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t85() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t90() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t95() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_reverse_t100() {
    let e = Easing::parse(Some("reverse"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t00() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t05() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t10() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t15() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t20() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t25() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t30() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t35() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t40() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t45() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t50() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t55() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t60() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t65() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t70() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t75() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t80() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t85() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t90() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t95() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_cyclic_t100() {
    let e = Easing::parse(Some("cyclic"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t00() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t05() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t10() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t15() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t20() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t25() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t30() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t35() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t40() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t45() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t50() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t55() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t60() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t65() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t70() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t75() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t80() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t85() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t90() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t95() {
    let e = Easing::parse(Some("step"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_step_t100() {
    let e = Easing::parse(Some("step"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t00() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t05() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.05);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t10() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.1);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t15() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.15);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t20() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.2);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t25() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t30() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.3);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t35() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.35);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t40() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.4);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t45() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.45);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t50() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t55() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.55);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t60() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.6);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t65() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.65);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t70() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.7);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t75() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t80() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.8);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t85() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.85);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t90() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.9);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t95() {
    let e = Easing::parse(Some("random"));
    let val = e.at(0.95);
    assert!(val.is_finite());
}

#[test]
fn easing_random_t100() {
    let e = Easing::parse(Some("random"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_t00() {
    let e = Easing::parse(Some("bounce"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_t25() {
    let e = Easing::parse(Some("bounce"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_t50() {
    let e = Easing::parse(Some("bounce"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_t75() {
    let e = Easing::parse(Some("bounce"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_t100() {
    let e = Easing::parse(Some("bounce"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_in_t00() {
    let e = Easing::parse(Some("bounce.in"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_in_t25() {
    let e = Easing::parse(Some("bounce.in"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_in_t50() {
    let e = Easing::parse(Some("bounce.in"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_in_t75() {
    let e = Easing::parse(Some("bounce.in"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_in_t100() {
    let e = Easing::parse(Some("bounce.in"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_out_t00() {
    let e = Easing::parse(Some("bounce.out"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_out_t25() {
    let e = Easing::parse(Some("bounce.out"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_out_t50() {
    let e = Easing::parse(Some("bounce.out"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_out_t75() {
    let e = Easing::parse(Some("bounce.out"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_out_t100() {
    let e = Easing::parse(Some("bounce.out"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_inOut_t00() {
    let e = Easing::parse(Some("bounce.inOut"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_inOut_t25() {
    let e = Easing::parse(Some("bounce.inOut"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_inOut_t50() {
    let e = Easing::parse(Some("bounce.inOut"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_inOut_t75() {
    let e = Easing::parse(Some("bounce.inOut"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_bounce_inOut_t100() {
    let e = Easing::parse(Some("bounce.inOut"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_t00() {
    let e = Easing::parse(Some("elastic"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_t25() {
    let e = Easing::parse(Some("elastic"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_t50() {
    let e = Easing::parse(Some("elastic"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_t75() {
    let e = Easing::parse(Some("elastic"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_t100() {
    let e = Easing::parse(Some("elastic"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_in_t00() {
    let e = Easing::parse(Some("elastic.in"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_in_t25() {
    let e = Easing::parse(Some("elastic.in"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_in_t50() {
    let e = Easing::parse(Some("elastic.in"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_in_t75() {
    let e = Easing::parse(Some("elastic.in"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_in_t100() {
    let e = Easing::parse(Some("elastic.in"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_out_t00() {
    let e = Easing::parse(Some("elastic.out"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_out_t25() {
    let e = Easing::parse(Some("elastic.out"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_out_t50() {
    let e = Easing::parse(Some("elastic.out"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_out_t75() {
    let e = Easing::parse(Some("elastic.out"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_out_t100() {
    let e = Easing::parse(Some("elastic.out"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_inOut_t00() {
    let e = Easing::parse(Some("elastic.inOut"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_inOut_t25() {
    let e = Easing::parse(Some("elastic.inOut"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_inOut_t50() {
    let e = Easing::parse(Some("elastic.inOut"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_inOut_t75() {
    let e = Easing::parse(Some("elastic.inOut"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic_inOut_t100() {
    let e = Easing::parse(Some("elastic.inOut"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_t00() {
    let e = Easing::parse(Some("elastic2"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_t25() {
    let e = Easing::parse(Some("elastic2"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_t50() {
    let e = Easing::parse(Some("elastic2"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_t75() {
    let e = Easing::parse(Some("elastic2"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_t100() {
    let e = Easing::parse(Some("elastic2"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_in_t00() {
    let e = Easing::parse(Some("elastic2.in"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_in_t25() {
    let e = Easing::parse(Some("elastic2.in"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_in_t50() {
    let e = Easing::parse(Some("elastic2.in"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_in_t75() {
    let e = Easing::parse(Some("elastic2.in"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_in_t100() {
    let e = Easing::parse(Some("elastic2.in"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_out_t00() {
    let e = Easing::parse(Some("elastic2.out"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_out_t25() {
    let e = Easing::parse(Some("elastic2.out"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_out_t50() {
    let e = Easing::parse(Some("elastic2.out"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_out_t75() {
    let e = Easing::parse(Some("elastic2.out"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_out_t100() {
    let e = Easing::parse(Some("elastic2.out"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_inOut_t00() {
    let e = Easing::parse(Some("elastic2.inOut"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_inOut_t25() {
    let e = Easing::parse(Some("elastic2.inOut"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_inOut_t50() {
    let e = Easing::parse(Some("elastic2.inOut"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_inOut_t75() {
    let e = Easing::parse(Some("elastic2.inOut"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_elastic2_inOut_t100() {
    let e = Easing::parse(Some("elastic2.inOut"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_t00() {
    let e = Easing::parse(Some("elasticstep"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_t25() {
    let e = Easing::parse(Some("elasticstep"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_t50() {
    let e = Easing::parse(Some("elasticstep"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_t75() {
    let e = Easing::parse(Some("elasticstep"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_t100() {
    let e = Easing::parse(Some("elasticstep"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_in_t00() {
    let e = Easing::parse(Some("elasticstep.in"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_in_t25() {
    let e = Easing::parse(Some("elasticstep.in"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_in_t50() {
    let e = Easing::parse(Some("elasticstep.in"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_in_t75() {
    let e = Easing::parse(Some("elasticstep.in"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_in_t100() {
    let e = Easing::parse(Some("elasticstep.in"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_out_t00() {
    let e = Easing::parse(Some("elasticstep.out"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_out_t25() {
    let e = Easing::parse(Some("elasticstep.out"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_out_t50() {
    let e = Easing::parse(Some("elasticstep.out"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_out_t75() {
    let e = Easing::parse(Some("elasticstep.out"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_out_t100() {
    let e = Easing::parse(Some("elasticstep.out"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_inOut_t00() {
    let e = Easing::parse(Some("elasticstep.inOut"));
    let val = e.at(0.0);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_inOut_t25() {
    let e = Easing::parse(Some("elasticstep.inOut"));
    let val = e.at(0.25);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_inOut_t50() {
    let e = Easing::parse(Some("elasticstep.inOut"));
    let val = e.at(0.5);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_inOut_t75() {
    let e = Easing::parse(Some("elasticstep.inOut"));
    let val = e.at(0.75);
    assert!(val.is_finite());
}

#[test]
fn easing_elasticstep_inOut_t100() {
    let e = Easing::parse(Some("elasticstep.inOut"));
    let val = e.at(1.0);
    assert!(val.is_finite());
}
