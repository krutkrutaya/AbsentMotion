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
fn color_mix_salmon_gray_t00() {
    let a = 4294606962u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_gray_t25() {
    let a = 4294606962u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_gray_t50() {
    let a = 4294606962u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_gray_t75() {
    let a = 4294606962u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_gray_t100() {
    let a = 4294606962u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_silver_t00() {
    let a = 4294606962u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_silver_t25() {
    let a = 4294606962u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_silver_t50() {
    let a = 4294606962u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_silver_t75() {
    let a = 4294606962u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_silver_t100() {
    let a = 4294606962u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_maroon_t00() {
    let a = 4294606962u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_maroon_t25() {
    let a = 4294606962u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_maroon_t50() {
    let a = 4294606962u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_maroon_t75() {
    let a = 4294606962u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_maroon_t100() {
    let a = 4294606962u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_olive_t00() {
    let a = 4294606962u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_olive_t25() {
    let a = 4294606962u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_olive_t50() {
    let a = 4294606962u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_olive_t75() {
    let a = 4294606962u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_olive_t100() {
    let a = 4294606962u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_lime_t00() {
    let a = 4294606962u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_lime_t25() {
    let a = 4294606962u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_lime_t50() {
    let a = 4294606962u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_lime_t75() {
    let a = 4294606962u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_lime_t100() {
    let a = 4294606962u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_aqua_t00() {
    let a = 4294606962u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_aqua_t25() {
    let a = 4294606962u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_aqua_t50() {
    let a = 4294606962u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_aqua_t75() {
    let a = 4294606962u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_aqua_t100() {
    let a = 4294606962u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_teal_t00() {
    let a = 4294606962u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_teal_t25() {
    let a = 4294606962u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_teal_t50() {
    let a = 4294606962u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_teal_t75() {
    let a = 4294606962u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_teal_t100() {
    let a = 4294606962u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_navy_t00() {
    let a = 4294606962u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_navy_t25() {
    let a = 4294606962u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_navy_t50() {
    let a = 4294606962u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_navy_t75() {
    let a = 4294606962u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_navy_t100() {
    let a = 4294606962u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_purple_t00() {
    let a = 4294606962u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_purple_t25() {
    let a = 4294606962u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_purple_t50() {
    let a = 4294606962u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_purple_t75() {
    let a = 4294606962u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_purple_t100() {
    let a = 4294606962u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_fuchsia_t00() {
    let a = 4294606962u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_fuchsia_t25() {
    let a = 4294606962u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_fuchsia_t50() {
    let a = 4294606962u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_fuchsia_t75() {
    let a = 4294606962u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_fuchsia_t100() {
    let a = 4294606962u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_orange_t00() {
    let a = 4294606962u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_orange_t25() {
    let a = 4294606962u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_orange_t50() {
    let a = 4294606962u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_orange_t75() {
    let a = 4294606962u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_orange_t100() {
    let a = 4294606962u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_coral_t00() {
    let a = 4294606962u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_coral_t25() {
    let a = 4294606962u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_coral_t50() {
    let a = 4294606962u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_coral_t75() {
    let a = 4294606962u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_coral_t100() {
    let a = 4294606962u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_brown_t00() {
    let a = 4294606962u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_brown_t25() {
    let a = 4294606962u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_brown_t50() {
    let a = 4294606962u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_brown_t75() {
    let a = 4294606962u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_brown_t100() {
    let a = 4294606962u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_gold_t00() {
    let a = 4294606962u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_gold_t25() {
    let a = 4294606962u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_gold_t50() {
    let a = 4294606962u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_gold_t75() {
    let a = 4294606962u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_gold_t100() {
    let a = 4294606962u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_pink_t00() {
    let a = 4294606962u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_pink_t25() {
    let a = 4294606962u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_pink_t50() {
    let a = 4294606962u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_pink_t75() {
    let a = 4294606962u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_pink_t100() {
    let a = 4294606962u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_indigo_t00() {
    let a = 4294606962u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_indigo_t25() {
    let a = 4294606962u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_indigo_t50() {
    let a = 4294606962u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_indigo_t75() {
    let a = 4294606962u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_indigo_t100() {
    let a = 4294606962u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_violet_t00() {
    let a = 4294606962u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_violet_t25() {
    let a = 4294606962u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_violet_t50() {
    let a = 4294606962u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_violet_t75() {
    let a = 4294606962u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_violet_t100() {
    let a = 4294606962u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_tan_t00() {
    let a = 4294606962u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_tan_t25() {
    let a = 4294606962u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_tan_t50() {
    let a = 4294606962u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_tan_t75() {
    let a = 4294606962u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_tan_t100() {
    let a = 4294606962u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_salmon_t00() {
    let a = 4294606962u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_salmon_t25() {
    let a = 4294606962u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_salmon_t50() {
    let a = 4294606962u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_salmon_t75() {
    let a = 4294606962u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_salmon_t100() {
    let a = 4294606962u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_khaki_t00() {
    let a = 4294606962u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_khaki_t25() {
    let a = 4294606962u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_khaki_t50() {
    let a = 4294606962u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_khaki_t75() {
    let a = 4294606962u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_khaki_t100() {
    let a = 4294606962u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_plum_t00() {
    let a = 4294606962u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_plum_t25() {
    let a = 4294606962u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_plum_t50() {
    let a = 4294606962u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_plum_t75() {
    let a = 4294606962u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_plum_t100() {
    let a = 4294606962u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_orchid_t00() {
    let a = 4294606962u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_orchid_t25() {
    let a = 4294606962u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_orchid_t50() {
    let a = 4294606962u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_orchid_t75() {
    let a = 4294606962u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_orchid_t100() {
    let a = 4294606962u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_crimson_t00() {
    let a = 4294606962u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_crimson_t25() {
    let a = 4294606962u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_crimson_t50() {
    let a = 4294606962u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_crimson_t75() {
    let a = 4294606962u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_crimson_t100() {
    let a = 4294606962u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_darkblue_t00() {
    let a = 4294606962u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_darkblue_t25() {
    let a = 4294606962u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_darkblue_t50() {
    let a = 4294606962u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_darkblue_t75() {
    let a = 4294606962u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_salmon_darkblue_t100() {
    let a = 4294606962u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_transparent_t00() {
    let a = 4293977740u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_transparent_t25() {
    let a = 4293977740u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_transparent_t50() {
    let a = 4293977740u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_transparent_t75() {
    let a = 4293977740u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_transparent_t100() {
    let a = 4293977740u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_black_t00() {
    let a = 4293977740u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_black_t25() {
    let a = 4293977740u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_black_t50() {
    let a = 4293977740u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_black_t75() {
    let a = 4293977740u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_black_t100() {
    let a = 4293977740u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_white_t00() {
    let a = 4293977740u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_white_t25() {
    let a = 4293977740u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_white_t50() {
    let a = 4293977740u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_white_t75() {
    let a = 4293977740u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_white_t100() {
    let a = 4293977740u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_red_t00() {
    let a = 4293977740u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_red_t25() {
    let a = 4293977740u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_red_t50() {
    let a = 4293977740u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_red_t75() {
    let a = 4293977740u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_red_t100() {
    let a = 4293977740u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_green_t00() {
    let a = 4293977740u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_green_t25() {
    let a = 4293977740u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_green_t50() {
    let a = 4293977740u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_green_t75() {
    let a = 4293977740u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_green_t100() {
    let a = 4293977740u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_blue_t00() {
    let a = 4293977740u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_blue_t25() {
    let a = 4293977740u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_blue_t50() {
    let a = 4293977740u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_blue_t75() {
    let a = 4293977740u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_blue_t100() {
    let a = 4293977740u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_yellow_t00() {
    let a = 4293977740u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_yellow_t25() {
    let a = 4293977740u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_yellow_t50() {
    let a = 4293977740u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_yellow_t75() {
    let a = 4293977740u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_yellow_t100() {
    let a = 4293977740u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_cyan_t00() {
    let a = 4293977740u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_cyan_t25() {
    let a = 4293977740u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_cyan_t50() {
    let a = 4293977740u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_cyan_t75() {
    let a = 4293977740u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_cyan_t100() {
    let a = 4293977740u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_magenta_t00() {
    let a = 4293977740u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_magenta_t25() {
    let a = 4293977740u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_magenta_t50() {
    let a = 4293977740u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_magenta_t75() {
    let a = 4293977740u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_magenta_t100() {
    let a = 4293977740u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_gray_t00() {
    let a = 4293977740u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_gray_t25() {
    let a = 4293977740u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_gray_t50() {
    let a = 4293977740u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_gray_t75() {
    let a = 4293977740u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_gray_t100() {
    let a = 4293977740u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_silver_t00() {
    let a = 4293977740u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_silver_t25() {
    let a = 4293977740u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_silver_t50() {
    let a = 4293977740u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_silver_t75() {
    let a = 4293977740u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_silver_t100() {
    let a = 4293977740u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_maroon_t00() {
    let a = 4293977740u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_maroon_t25() {
    let a = 4293977740u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_maroon_t50() {
    let a = 4293977740u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_maroon_t75() {
    let a = 4293977740u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_maroon_t100() {
    let a = 4293977740u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_olive_t00() {
    let a = 4293977740u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_olive_t25() {
    let a = 4293977740u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_olive_t50() {
    let a = 4293977740u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_olive_t75() {
    let a = 4293977740u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_olive_t100() {
    let a = 4293977740u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_lime_t00() {
    let a = 4293977740u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_lime_t25() {
    let a = 4293977740u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_lime_t50() {
    let a = 4293977740u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_lime_t75() {
    let a = 4293977740u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_lime_t100() {
    let a = 4293977740u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_aqua_t00() {
    let a = 4293977740u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_aqua_t25() {
    let a = 4293977740u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_aqua_t50() {
    let a = 4293977740u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_aqua_t75() {
    let a = 4293977740u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_aqua_t100() {
    let a = 4293977740u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_teal_t00() {
    let a = 4293977740u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_teal_t25() {
    let a = 4293977740u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_teal_t50() {
    let a = 4293977740u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_teal_t75() {
    let a = 4293977740u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_teal_t100() {
    let a = 4293977740u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_navy_t00() {
    let a = 4293977740u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_navy_t25() {
    let a = 4293977740u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_navy_t50() {
    let a = 4293977740u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_navy_t75() {
    let a = 4293977740u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_navy_t100() {
    let a = 4293977740u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_purple_t00() {
    let a = 4293977740u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_purple_t25() {
    let a = 4293977740u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_purple_t50() {
    let a = 4293977740u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_purple_t75() {
    let a = 4293977740u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_purple_t100() {
    let a = 4293977740u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_fuchsia_t00() {
    let a = 4293977740u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_fuchsia_t25() {
    let a = 4293977740u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_fuchsia_t50() {
    let a = 4293977740u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_fuchsia_t75() {
    let a = 4293977740u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_fuchsia_t100() {
    let a = 4293977740u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_orange_t00() {
    let a = 4293977740u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_orange_t25() {
    let a = 4293977740u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_orange_t50() {
    let a = 4293977740u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_orange_t75() {
    let a = 4293977740u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_orange_t100() {
    let a = 4293977740u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_coral_t00() {
    let a = 4293977740u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_coral_t25() {
    let a = 4293977740u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_coral_t50() {
    let a = 4293977740u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_coral_t75() {
    let a = 4293977740u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_coral_t100() {
    let a = 4293977740u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_brown_t00() {
    let a = 4293977740u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_brown_t25() {
    let a = 4293977740u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_brown_t50() {
    let a = 4293977740u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_brown_t75() {
    let a = 4293977740u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_brown_t100() {
    let a = 4293977740u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_gold_t00() {
    let a = 4293977740u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_gold_t25() {
    let a = 4293977740u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_gold_t50() {
    let a = 4293977740u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_gold_t75() {
    let a = 4293977740u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_gold_t100() {
    let a = 4293977740u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_pink_t00() {
    let a = 4293977740u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_pink_t25() {
    let a = 4293977740u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_pink_t50() {
    let a = 4293977740u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_pink_t75() {
    let a = 4293977740u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_pink_t100() {
    let a = 4293977740u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_indigo_t00() {
    let a = 4293977740u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_indigo_t25() {
    let a = 4293977740u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_indigo_t50() {
    let a = 4293977740u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_indigo_t75() {
    let a = 4293977740u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_indigo_t100() {
    let a = 4293977740u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_violet_t00() {
    let a = 4293977740u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_violet_t25() {
    let a = 4293977740u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_violet_t50() {
    let a = 4293977740u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_violet_t75() {
    let a = 4293977740u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_violet_t100() {
    let a = 4293977740u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_tan_t00() {
    let a = 4293977740u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_tan_t25() {
    let a = 4293977740u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_tan_t50() {
    let a = 4293977740u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_tan_t75() {
    let a = 4293977740u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_tan_t100() {
    let a = 4293977740u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_salmon_t00() {
    let a = 4293977740u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_salmon_t25() {
    let a = 4293977740u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_salmon_t50() {
    let a = 4293977740u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_salmon_t75() {
    let a = 4293977740u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_salmon_t100() {
    let a = 4293977740u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_khaki_t00() {
    let a = 4293977740u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_khaki_t25() {
    let a = 4293977740u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_khaki_t50() {
    let a = 4293977740u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_khaki_t75() {
    let a = 4293977740u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_khaki_t100() {
    let a = 4293977740u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_plum_t00() {
    let a = 4293977740u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_plum_t25() {
    let a = 4293977740u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_plum_t50() {
    let a = 4293977740u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_plum_t75() {
    let a = 4293977740u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_plum_t100() {
    let a = 4293977740u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_orchid_t00() {
    let a = 4293977740u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_orchid_t25() {
    let a = 4293977740u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_orchid_t50() {
    let a = 4293977740u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_orchid_t75() {
    let a = 4293977740u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_orchid_t100() {
    let a = 4293977740u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_crimson_t00() {
    let a = 4293977740u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_crimson_t25() {
    let a = 4293977740u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_crimson_t50() {
    let a = 4293977740u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_crimson_t75() {
    let a = 4293977740u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_crimson_t100() {
    let a = 4293977740u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_darkblue_t00() {
    let a = 4293977740u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_darkblue_t25() {
    let a = 4293977740u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_darkblue_t50() {
    let a = 4293977740u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_darkblue_t75() {
    let a = 4293977740u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_khaki_darkblue_t100() {
    let a = 4293977740u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_transparent_t00() {
    let a = 4292714717u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_transparent_t25() {
    let a = 4292714717u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_transparent_t50() {
    let a = 4292714717u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_transparent_t75() {
    let a = 4292714717u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_transparent_t100() {
    let a = 4292714717u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_black_t00() {
    let a = 4292714717u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_black_t25() {
    let a = 4292714717u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_black_t50() {
    let a = 4292714717u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_black_t75() {
    let a = 4292714717u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_black_t100() {
    let a = 4292714717u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_white_t00() {
    let a = 4292714717u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_white_t25() {
    let a = 4292714717u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_white_t50() {
    let a = 4292714717u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_white_t75() {
    let a = 4292714717u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_white_t100() {
    let a = 4292714717u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_red_t00() {
    let a = 4292714717u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_red_t25() {
    let a = 4292714717u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_red_t50() {
    let a = 4292714717u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_red_t75() {
    let a = 4292714717u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_red_t100() {
    let a = 4292714717u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_green_t00() {
    let a = 4292714717u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_green_t25() {
    let a = 4292714717u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_green_t50() {
    let a = 4292714717u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_green_t75() {
    let a = 4292714717u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_green_t100() {
    let a = 4292714717u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_blue_t00() {
    let a = 4292714717u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_blue_t25() {
    let a = 4292714717u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_blue_t50() {
    let a = 4292714717u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_blue_t75() {
    let a = 4292714717u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_blue_t100() {
    let a = 4292714717u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_yellow_t00() {
    let a = 4292714717u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_yellow_t25() {
    let a = 4292714717u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_yellow_t50() {
    let a = 4292714717u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_yellow_t75() {
    let a = 4292714717u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_yellow_t100() {
    let a = 4292714717u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_cyan_t00() {
    let a = 4292714717u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_cyan_t25() {
    let a = 4292714717u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_cyan_t50() {
    let a = 4292714717u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_cyan_t75() {
    let a = 4292714717u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_cyan_t100() {
    let a = 4292714717u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_magenta_t00() {
    let a = 4292714717u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_magenta_t25() {
    let a = 4292714717u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_magenta_t50() {
    let a = 4292714717u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_magenta_t75() {
    let a = 4292714717u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_magenta_t100() {
    let a = 4292714717u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_gray_t00() {
    let a = 4292714717u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_gray_t25() {
    let a = 4292714717u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_gray_t50() {
    let a = 4292714717u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_gray_t75() {
    let a = 4292714717u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_gray_t100() {
    let a = 4292714717u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_silver_t00() {
    let a = 4292714717u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_silver_t25() {
    let a = 4292714717u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_silver_t50() {
    let a = 4292714717u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_silver_t75() {
    let a = 4292714717u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_silver_t100() {
    let a = 4292714717u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_maroon_t00() {
    let a = 4292714717u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_maroon_t25() {
    let a = 4292714717u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_maroon_t50() {
    let a = 4292714717u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_maroon_t75() {
    let a = 4292714717u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_maroon_t100() {
    let a = 4292714717u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_olive_t00() {
    let a = 4292714717u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_olive_t25() {
    let a = 4292714717u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_olive_t50() {
    let a = 4292714717u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_olive_t75() {
    let a = 4292714717u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_olive_t100() {
    let a = 4292714717u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_lime_t00() {
    let a = 4292714717u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_lime_t25() {
    let a = 4292714717u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_lime_t50() {
    let a = 4292714717u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_lime_t75() {
    let a = 4292714717u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_lime_t100() {
    let a = 4292714717u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_aqua_t00() {
    let a = 4292714717u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_aqua_t25() {
    let a = 4292714717u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_aqua_t50() {
    let a = 4292714717u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_aqua_t75() {
    let a = 4292714717u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_aqua_t100() {
    let a = 4292714717u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_teal_t00() {
    let a = 4292714717u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_teal_t25() {
    let a = 4292714717u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_teal_t50() {
    let a = 4292714717u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_teal_t75() {
    let a = 4292714717u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_teal_t100() {
    let a = 4292714717u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_navy_t00() {
    let a = 4292714717u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_navy_t25() {
    let a = 4292714717u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_navy_t50() {
    let a = 4292714717u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_navy_t75() {
    let a = 4292714717u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_navy_t100() {
    let a = 4292714717u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_purple_t00() {
    let a = 4292714717u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_purple_t25() {
    let a = 4292714717u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_purple_t50() {
    let a = 4292714717u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_purple_t75() {
    let a = 4292714717u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_purple_t100() {
    let a = 4292714717u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_fuchsia_t00() {
    let a = 4292714717u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_fuchsia_t25() {
    let a = 4292714717u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_fuchsia_t50() {
    let a = 4292714717u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_fuchsia_t75() {
    let a = 4292714717u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_fuchsia_t100() {
    let a = 4292714717u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_orange_t00() {
    let a = 4292714717u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_orange_t25() {
    let a = 4292714717u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_orange_t50() {
    let a = 4292714717u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_orange_t75() {
    let a = 4292714717u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_orange_t100() {
    let a = 4292714717u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_coral_t00() {
    let a = 4292714717u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_coral_t25() {
    let a = 4292714717u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_coral_t50() {
    let a = 4292714717u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_coral_t75() {
    let a = 4292714717u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_coral_t100() {
    let a = 4292714717u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_brown_t00() {
    let a = 4292714717u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_brown_t25() {
    let a = 4292714717u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_brown_t50() {
    let a = 4292714717u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_brown_t75() {
    let a = 4292714717u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_brown_t100() {
    let a = 4292714717u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_gold_t00() {
    let a = 4292714717u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_gold_t25() {
    let a = 4292714717u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_gold_t50() {
    let a = 4292714717u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_gold_t75() {
    let a = 4292714717u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_gold_t100() {
    let a = 4292714717u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_pink_t00() {
    let a = 4292714717u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_pink_t25() {
    let a = 4292714717u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_pink_t50() {
    let a = 4292714717u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_pink_t75() {
    let a = 4292714717u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_pink_t100() {
    let a = 4292714717u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_indigo_t00() {
    let a = 4292714717u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_indigo_t25() {
    let a = 4292714717u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_indigo_t50() {
    let a = 4292714717u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_indigo_t75() {
    let a = 4292714717u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_indigo_t100() {
    let a = 4292714717u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_violet_t00() {
    let a = 4292714717u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_violet_t25() {
    let a = 4292714717u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_violet_t50() {
    let a = 4292714717u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_violet_t75() {
    let a = 4292714717u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_violet_t100() {
    let a = 4292714717u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_tan_t00() {
    let a = 4292714717u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_tan_t25() {
    let a = 4292714717u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_tan_t50() {
    let a = 4292714717u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_tan_t75() {
    let a = 4292714717u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_tan_t100() {
    let a = 4292714717u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_salmon_t00() {
    let a = 4292714717u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_salmon_t25() {
    let a = 4292714717u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_salmon_t50() {
    let a = 4292714717u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_salmon_t75() {
    let a = 4292714717u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_salmon_t100() {
    let a = 4292714717u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_khaki_t00() {
    let a = 4292714717u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_khaki_t25() {
    let a = 4292714717u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_khaki_t50() {
    let a = 4292714717u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_khaki_t75() {
    let a = 4292714717u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_khaki_t100() {
    let a = 4292714717u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_plum_t00() {
    let a = 4292714717u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_plum_t25() {
    let a = 4292714717u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_plum_t50() {
    let a = 4292714717u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_plum_t75() {
    let a = 4292714717u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_plum_t100() {
    let a = 4292714717u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_orchid_t00() {
    let a = 4292714717u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_orchid_t25() {
    let a = 4292714717u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_orchid_t50() {
    let a = 4292714717u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_orchid_t75() {
    let a = 4292714717u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_orchid_t100() {
    let a = 4292714717u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_crimson_t00() {
    let a = 4292714717u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_crimson_t25() {
    let a = 4292714717u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_crimson_t50() {
    let a = 4292714717u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_crimson_t75() {
    let a = 4292714717u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_crimson_t100() {
    let a = 4292714717u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_darkblue_t00() {
    let a = 4292714717u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_darkblue_t25() {
    let a = 4292714717u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_darkblue_t50() {
    let a = 4292714717u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_darkblue_t75() {
    let a = 4292714717u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_plum_darkblue_t100() {
    let a = 4292714717u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_transparent_t00() {
    let a = 4292505814u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_transparent_t25() {
    let a = 4292505814u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_transparent_t50() {
    let a = 4292505814u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_transparent_t75() {
    let a = 4292505814u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_transparent_t100() {
    let a = 4292505814u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_black_t00() {
    let a = 4292505814u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_black_t25() {
    let a = 4292505814u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_black_t50() {
    let a = 4292505814u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_black_t75() {
    let a = 4292505814u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_black_t100() {
    let a = 4292505814u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_white_t00() {
    let a = 4292505814u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_white_t25() {
    let a = 4292505814u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_white_t50() {
    let a = 4292505814u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_white_t75() {
    let a = 4292505814u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_white_t100() {
    let a = 4292505814u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_red_t00() {
    let a = 4292505814u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_red_t25() {
    let a = 4292505814u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_red_t50() {
    let a = 4292505814u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_red_t75() {
    let a = 4292505814u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_red_t100() {
    let a = 4292505814u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_green_t00() {
    let a = 4292505814u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_green_t25() {
    let a = 4292505814u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_green_t50() {
    let a = 4292505814u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_green_t75() {
    let a = 4292505814u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_green_t100() {
    let a = 4292505814u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_blue_t00() {
    let a = 4292505814u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_blue_t25() {
    let a = 4292505814u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_blue_t50() {
    let a = 4292505814u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_blue_t75() {
    let a = 4292505814u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_blue_t100() {
    let a = 4292505814u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_yellow_t00() {
    let a = 4292505814u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_yellow_t25() {
    let a = 4292505814u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_yellow_t50() {
    let a = 4292505814u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_yellow_t75() {
    let a = 4292505814u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_yellow_t100() {
    let a = 4292505814u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_cyan_t00() {
    let a = 4292505814u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_cyan_t25() {
    let a = 4292505814u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_cyan_t50() {
    let a = 4292505814u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_cyan_t75() {
    let a = 4292505814u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_cyan_t100() {
    let a = 4292505814u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_magenta_t00() {
    let a = 4292505814u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_magenta_t25() {
    let a = 4292505814u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_magenta_t50() {
    let a = 4292505814u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_magenta_t75() {
    let a = 4292505814u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_magenta_t100() {
    let a = 4292505814u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_gray_t00() {
    let a = 4292505814u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_gray_t25() {
    let a = 4292505814u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_gray_t50() {
    let a = 4292505814u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_gray_t75() {
    let a = 4292505814u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_gray_t100() {
    let a = 4292505814u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_silver_t00() {
    let a = 4292505814u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_silver_t25() {
    let a = 4292505814u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_silver_t50() {
    let a = 4292505814u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_silver_t75() {
    let a = 4292505814u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_silver_t100() {
    let a = 4292505814u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_maroon_t00() {
    let a = 4292505814u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_maroon_t25() {
    let a = 4292505814u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_maroon_t50() {
    let a = 4292505814u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_maroon_t75() {
    let a = 4292505814u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_maroon_t100() {
    let a = 4292505814u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_olive_t00() {
    let a = 4292505814u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_olive_t25() {
    let a = 4292505814u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_olive_t50() {
    let a = 4292505814u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_olive_t75() {
    let a = 4292505814u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_olive_t100() {
    let a = 4292505814u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_lime_t00() {
    let a = 4292505814u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_lime_t25() {
    let a = 4292505814u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_lime_t50() {
    let a = 4292505814u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_lime_t75() {
    let a = 4292505814u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_lime_t100() {
    let a = 4292505814u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_aqua_t00() {
    let a = 4292505814u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_aqua_t25() {
    let a = 4292505814u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_aqua_t50() {
    let a = 4292505814u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_aqua_t75() {
    let a = 4292505814u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_aqua_t100() {
    let a = 4292505814u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_teal_t00() {
    let a = 4292505814u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_teal_t25() {
    let a = 4292505814u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_teal_t50() {
    let a = 4292505814u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_teal_t75() {
    let a = 4292505814u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_teal_t100() {
    let a = 4292505814u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_navy_t00() {
    let a = 4292505814u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_navy_t25() {
    let a = 4292505814u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_navy_t50() {
    let a = 4292505814u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_navy_t75() {
    let a = 4292505814u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_navy_t100() {
    let a = 4292505814u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_purple_t00() {
    let a = 4292505814u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_purple_t25() {
    let a = 4292505814u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_purple_t50() {
    let a = 4292505814u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_purple_t75() {
    let a = 4292505814u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_purple_t100() {
    let a = 4292505814u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_fuchsia_t00() {
    let a = 4292505814u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_fuchsia_t25() {
    let a = 4292505814u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_fuchsia_t50() {
    let a = 4292505814u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_fuchsia_t75() {
    let a = 4292505814u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_fuchsia_t100() {
    let a = 4292505814u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_orange_t00() {
    let a = 4292505814u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_orange_t25() {
    let a = 4292505814u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_orange_t50() {
    let a = 4292505814u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_orange_t75() {
    let a = 4292505814u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_orange_t100() {
    let a = 4292505814u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_coral_t00() {
    let a = 4292505814u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_coral_t25() {
    let a = 4292505814u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_coral_t50() {
    let a = 4292505814u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_coral_t75() {
    let a = 4292505814u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_coral_t100() {
    let a = 4292505814u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_brown_t00() {
    let a = 4292505814u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_brown_t25() {
    let a = 4292505814u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_brown_t50() {
    let a = 4292505814u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_brown_t75() {
    let a = 4292505814u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_brown_t100() {
    let a = 4292505814u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_gold_t00() {
    let a = 4292505814u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_gold_t25() {
    let a = 4292505814u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_gold_t50() {
    let a = 4292505814u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_gold_t75() {
    let a = 4292505814u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_gold_t100() {
    let a = 4292505814u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_pink_t00() {
    let a = 4292505814u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_pink_t25() {
    let a = 4292505814u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_pink_t50() {
    let a = 4292505814u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_pink_t75() {
    let a = 4292505814u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_pink_t100() {
    let a = 4292505814u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_indigo_t00() {
    let a = 4292505814u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_indigo_t25() {
    let a = 4292505814u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_indigo_t50() {
    let a = 4292505814u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_indigo_t75() {
    let a = 4292505814u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_indigo_t100() {
    let a = 4292505814u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_violet_t00() {
    let a = 4292505814u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_violet_t25() {
    let a = 4292505814u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_violet_t50() {
    let a = 4292505814u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_violet_t75() {
    let a = 4292505814u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_violet_t100() {
    let a = 4292505814u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_tan_t00() {
    let a = 4292505814u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_tan_t25() {
    let a = 4292505814u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_tan_t50() {
    let a = 4292505814u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_tan_t75() {
    let a = 4292505814u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_tan_t100() {
    let a = 4292505814u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_salmon_t00() {
    let a = 4292505814u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_salmon_t25() {
    let a = 4292505814u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_salmon_t50() {
    let a = 4292505814u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_salmon_t75() {
    let a = 4292505814u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_salmon_t100() {
    let a = 4292505814u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_khaki_t00() {
    let a = 4292505814u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_khaki_t25() {
    let a = 4292505814u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_khaki_t50() {
    let a = 4292505814u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_khaki_t75() {
    let a = 4292505814u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_khaki_t100() {
    let a = 4292505814u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_plum_t00() {
    let a = 4292505814u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_plum_t25() {
    let a = 4292505814u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_plum_t50() {
    let a = 4292505814u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_plum_t75() {
    let a = 4292505814u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_plum_t100() {
    let a = 4292505814u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_orchid_t00() {
    let a = 4292505814u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_orchid_t25() {
    let a = 4292505814u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_orchid_t50() {
    let a = 4292505814u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_orchid_t75() {
    let a = 4292505814u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_orchid_t100() {
    let a = 4292505814u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_crimson_t00() {
    let a = 4292505814u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_crimson_t25() {
    let a = 4292505814u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_crimson_t50() {
    let a = 4292505814u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_crimson_t75() {
    let a = 4292505814u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_crimson_t100() {
    let a = 4292505814u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_darkblue_t00() {
    let a = 4292505814u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_darkblue_t25() {
    let a = 4292505814u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_darkblue_t50() {
    let a = 4292505814u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_darkblue_t75() {
    let a = 4292505814u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_orchid_darkblue_t100() {
    let a = 4292505814u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_transparent_t00() {
    let a = 4292613180u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_transparent_t25() {
    let a = 4292613180u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_transparent_t50() {
    let a = 4292613180u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_transparent_t75() {
    let a = 4292613180u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_transparent_t100() {
    let a = 4292613180u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_black_t00() {
    let a = 4292613180u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_black_t25() {
    let a = 4292613180u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_black_t50() {
    let a = 4292613180u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_black_t75() {
    let a = 4292613180u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_black_t100() {
    let a = 4292613180u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_white_t00() {
    let a = 4292613180u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_white_t25() {
    let a = 4292613180u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_white_t50() {
    let a = 4292613180u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_white_t75() {
    let a = 4292613180u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_white_t100() {
    let a = 4292613180u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_red_t00() {
    let a = 4292613180u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_red_t25() {
    let a = 4292613180u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_red_t50() {
    let a = 4292613180u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_red_t75() {
    let a = 4292613180u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_red_t100() {
    let a = 4292613180u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_green_t00() {
    let a = 4292613180u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_green_t25() {
    let a = 4292613180u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_green_t50() {
    let a = 4292613180u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_green_t75() {
    let a = 4292613180u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_green_t100() {
    let a = 4292613180u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_blue_t00() {
    let a = 4292613180u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_blue_t25() {
    let a = 4292613180u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_blue_t50() {
    let a = 4292613180u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_blue_t75() {
    let a = 4292613180u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_blue_t100() {
    let a = 4292613180u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_yellow_t00() {
    let a = 4292613180u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_yellow_t25() {
    let a = 4292613180u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_yellow_t50() {
    let a = 4292613180u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_yellow_t75() {
    let a = 4292613180u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_yellow_t100() {
    let a = 4292613180u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_cyan_t00() {
    let a = 4292613180u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_cyan_t25() {
    let a = 4292613180u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_cyan_t50() {
    let a = 4292613180u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_cyan_t75() {
    let a = 4292613180u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_cyan_t100() {
    let a = 4292613180u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_magenta_t00() {
    let a = 4292613180u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_magenta_t25() {
    let a = 4292613180u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_magenta_t50() {
    let a = 4292613180u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_magenta_t75() {
    let a = 4292613180u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_magenta_t100() {
    let a = 4292613180u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_gray_t00() {
    let a = 4292613180u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_gray_t25() {
    let a = 4292613180u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_gray_t50() {
    let a = 4292613180u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_gray_t75() {
    let a = 4292613180u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_gray_t100() {
    let a = 4292613180u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_silver_t00() {
    let a = 4292613180u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_silver_t25() {
    let a = 4292613180u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_silver_t50() {
    let a = 4292613180u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_silver_t75() {
    let a = 4292613180u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_silver_t100() {
    let a = 4292613180u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_maroon_t00() {
    let a = 4292613180u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_maroon_t25() {
    let a = 4292613180u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_maroon_t50() {
    let a = 4292613180u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_maroon_t75() {
    let a = 4292613180u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_maroon_t100() {
    let a = 4292613180u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_olive_t00() {
    let a = 4292613180u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_olive_t25() {
    let a = 4292613180u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_olive_t50() {
    let a = 4292613180u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_olive_t75() {
    let a = 4292613180u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_olive_t100() {
    let a = 4292613180u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_lime_t00() {
    let a = 4292613180u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_lime_t25() {
    let a = 4292613180u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_lime_t50() {
    let a = 4292613180u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_lime_t75() {
    let a = 4292613180u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_lime_t100() {
    let a = 4292613180u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_aqua_t00() {
    let a = 4292613180u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_aqua_t25() {
    let a = 4292613180u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_aqua_t50() {
    let a = 4292613180u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_aqua_t75() {
    let a = 4292613180u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_aqua_t100() {
    let a = 4292613180u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_teal_t00() {
    let a = 4292613180u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_teal_t25() {
    let a = 4292613180u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_teal_t50() {
    let a = 4292613180u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_teal_t75() {
    let a = 4292613180u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_teal_t100() {
    let a = 4292613180u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_navy_t00() {
    let a = 4292613180u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_navy_t25() {
    let a = 4292613180u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_navy_t50() {
    let a = 4292613180u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_navy_t75() {
    let a = 4292613180u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_navy_t100() {
    let a = 4292613180u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_purple_t00() {
    let a = 4292613180u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_purple_t25() {
    let a = 4292613180u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_purple_t50() {
    let a = 4292613180u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_purple_t75() {
    let a = 4292613180u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_purple_t100() {
    let a = 4292613180u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_fuchsia_t00() {
    let a = 4292613180u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_fuchsia_t25() {
    let a = 4292613180u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_fuchsia_t50() {
    let a = 4292613180u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_fuchsia_t75() {
    let a = 4292613180u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_fuchsia_t100() {
    let a = 4292613180u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_orange_t00() {
    let a = 4292613180u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_orange_t25() {
    let a = 4292613180u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_orange_t50() {
    let a = 4292613180u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_orange_t75() {
    let a = 4292613180u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_orange_t100() {
    let a = 4292613180u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_coral_t00() {
    let a = 4292613180u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_coral_t25() {
    let a = 4292613180u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_coral_t50() {
    let a = 4292613180u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_coral_t75() {
    let a = 4292613180u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_coral_t100() {
    let a = 4292613180u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_brown_t00() {
    let a = 4292613180u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_brown_t25() {
    let a = 4292613180u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_brown_t50() {
    let a = 4292613180u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_brown_t75() {
    let a = 4292613180u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_brown_t100() {
    let a = 4292613180u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_gold_t00() {
    let a = 4292613180u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_gold_t25() {
    let a = 4292613180u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_gold_t50() {
    let a = 4292613180u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_gold_t75() {
    let a = 4292613180u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_gold_t100() {
    let a = 4292613180u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_pink_t00() {
    let a = 4292613180u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_pink_t25() {
    let a = 4292613180u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_pink_t50() {
    let a = 4292613180u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_pink_t75() {
    let a = 4292613180u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_pink_t100() {
    let a = 4292613180u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_indigo_t00() {
    let a = 4292613180u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_indigo_t25() {
    let a = 4292613180u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_indigo_t50() {
    let a = 4292613180u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_indigo_t75() {
    let a = 4292613180u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_indigo_t100() {
    let a = 4292613180u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_violet_t00() {
    let a = 4292613180u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_violet_t25() {
    let a = 4292613180u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_violet_t50() {
    let a = 4292613180u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_violet_t75() {
    let a = 4292613180u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_violet_t100() {
    let a = 4292613180u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_tan_t00() {
    let a = 4292613180u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_tan_t25() {
    let a = 4292613180u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_tan_t50() {
    let a = 4292613180u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_tan_t75() {
    let a = 4292613180u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_tan_t100() {
    let a = 4292613180u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_salmon_t00() {
    let a = 4292613180u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_salmon_t25() {
    let a = 4292613180u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_salmon_t50() {
    let a = 4292613180u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_salmon_t75() {
    let a = 4292613180u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_salmon_t100() {
    let a = 4292613180u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_khaki_t00() {
    let a = 4292613180u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_khaki_t25() {
    let a = 4292613180u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_khaki_t50() {
    let a = 4292613180u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_khaki_t75() {
    let a = 4292613180u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_khaki_t100() {
    let a = 4292613180u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_plum_t00() {
    let a = 4292613180u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_plum_t25() {
    let a = 4292613180u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_plum_t50() {
    let a = 4292613180u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_plum_t75() {
    let a = 4292613180u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_plum_t100() {
    let a = 4292613180u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_orchid_t00() {
    let a = 4292613180u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_orchid_t25() {
    let a = 4292613180u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_orchid_t50() {
    let a = 4292613180u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_orchid_t75() {
    let a = 4292613180u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_orchid_t100() {
    let a = 4292613180u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_crimson_t00() {
    let a = 4292613180u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_crimson_t25() {
    let a = 4292613180u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_crimson_t50() {
    let a = 4292613180u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_crimson_t75() {
    let a = 4292613180u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_crimson_t100() {
    let a = 4292613180u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_darkblue_t00() {
    let a = 4292613180u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_darkblue_t25() {
    let a = 4292613180u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_darkblue_t50() {
    let a = 4292613180u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_darkblue_t75() {
    let a = 4292613180u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_crimson_darkblue_t100() {
    let a = 4292613180u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_transparent_t00() {
    let a = 4278190219u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_transparent_t25() {
    let a = 4278190219u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_transparent_t50() {
    let a = 4278190219u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_transparent_t75() {
    let a = 4278190219u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_transparent_t100() {
    let a = 4278190219u32;
    let b = 0u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_black_t00() {
    let a = 4278190219u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_black_t25() {
    let a = 4278190219u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_black_t50() {
    let a = 4278190219u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_black_t75() {
    let a = 4278190219u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_black_t100() {
    let a = 4278190219u32;
    let b = 4278190080u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_white_t00() {
    let a = 4278190219u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_white_t25() {
    let a = 4278190219u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_white_t50() {
    let a = 4278190219u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_white_t75() {
    let a = 4278190219u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_white_t100() {
    let a = 4278190219u32;
    let b = 4294967295u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_red_t00() {
    let a = 4278190219u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_red_t25() {
    let a = 4278190219u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_red_t50() {
    let a = 4278190219u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_red_t75() {
    let a = 4278190219u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_red_t100() {
    let a = 4278190219u32;
    let b = 4294901760u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_green_t00() {
    let a = 4278190219u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_green_t25() {
    let a = 4278190219u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_green_t50() {
    let a = 4278190219u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_green_t75() {
    let a = 4278190219u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_green_t100() {
    let a = 4278190219u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_blue_t00() {
    let a = 4278190219u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_blue_t25() {
    let a = 4278190219u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_blue_t50() {
    let a = 4278190219u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_blue_t75() {
    let a = 4278190219u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_blue_t100() {
    let a = 4278190219u32;
    let b = 4278190335u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_yellow_t00() {
    let a = 4278190219u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_yellow_t25() {
    let a = 4278190219u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_yellow_t50() {
    let a = 4278190219u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_yellow_t75() {
    let a = 4278190219u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_yellow_t100() {
    let a = 4278190219u32;
    let b = 4294967040u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_cyan_t00() {
    let a = 4278190219u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_cyan_t25() {
    let a = 4278190219u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_cyan_t50() {
    let a = 4278190219u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_cyan_t75() {
    let a = 4278190219u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_cyan_t100() {
    let a = 4278190219u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_magenta_t00() {
    let a = 4278190219u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_magenta_t25() {
    let a = 4278190219u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_magenta_t50() {
    let a = 4278190219u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_magenta_t75() {
    let a = 4278190219u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_magenta_t100() {
    let a = 4278190219u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_gray_t00() {
    let a = 4278190219u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_gray_t25() {
    let a = 4278190219u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_gray_t50() {
    let a = 4278190219u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_gray_t75() {
    let a = 4278190219u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_gray_t100() {
    let a = 4278190219u32;
    let b = 4286611584u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_silver_t00() {
    let a = 4278190219u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_silver_t25() {
    let a = 4278190219u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_silver_t50() {
    let a = 4278190219u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_silver_t75() {
    let a = 4278190219u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_silver_t100() {
    let a = 4278190219u32;
    let b = 4290822336u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_maroon_t00() {
    let a = 4278190219u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_maroon_t25() {
    let a = 4278190219u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_maroon_t50() {
    let a = 4278190219u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_maroon_t75() {
    let a = 4278190219u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_maroon_t100() {
    let a = 4278190219u32;
    let b = 4286578688u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_olive_t00() {
    let a = 4278190219u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_olive_t25() {
    let a = 4278190219u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_olive_t50() {
    let a = 4278190219u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_olive_t75() {
    let a = 4278190219u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_olive_t100() {
    let a = 4278190219u32;
    let b = 4286611456u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_lime_t00() {
    let a = 4278190219u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_lime_t25() {
    let a = 4278190219u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_lime_t50() {
    let a = 4278190219u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_lime_t75() {
    let a = 4278190219u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_lime_t100() {
    let a = 4278190219u32;
    let b = 4278255360u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_aqua_t00() {
    let a = 4278190219u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_aqua_t25() {
    let a = 4278190219u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_aqua_t50() {
    let a = 4278190219u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_aqua_t75() {
    let a = 4278190219u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_aqua_t100() {
    let a = 4278190219u32;
    let b = 4278255615u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_teal_t00() {
    let a = 4278190219u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_teal_t25() {
    let a = 4278190219u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_teal_t50() {
    let a = 4278190219u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_teal_t75() {
    let a = 4278190219u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_teal_t100() {
    let a = 4278190219u32;
    let b = 4278222976u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_navy_t00() {
    let a = 4278190219u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_navy_t25() {
    let a = 4278190219u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_navy_t50() {
    let a = 4278190219u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_navy_t75() {
    let a = 4278190219u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_navy_t100() {
    let a = 4278190219u32;
    let b = 4278190208u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_purple_t00() {
    let a = 4278190219u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_purple_t25() {
    let a = 4278190219u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_purple_t50() {
    let a = 4278190219u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_purple_t75() {
    let a = 4278190219u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_purple_t100() {
    let a = 4278190219u32;
    let b = 4286578816u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_fuchsia_t00() {
    let a = 4278190219u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_fuchsia_t25() {
    let a = 4278190219u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_fuchsia_t50() {
    let a = 4278190219u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_fuchsia_t75() {
    let a = 4278190219u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_fuchsia_t100() {
    let a = 4278190219u32;
    let b = 4294902015u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_orange_t00() {
    let a = 4278190219u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_orange_t25() {
    let a = 4278190219u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_orange_t50() {
    let a = 4278190219u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_orange_t75() {
    let a = 4278190219u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_orange_t100() {
    let a = 4278190219u32;
    let b = 4294944000u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_coral_t00() {
    let a = 4278190219u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_coral_t25() {
    let a = 4278190219u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_coral_t50() {
    let a = 4278190219u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_coral_t75() {
    let a = 4278190219u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_coral_t100() {
    let a = 4278190219u32;
    let b = 4294934352u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_brown_t00() {
    let a = 4278190219u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_brown_t25() {
    let a = 4278190219u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_brown_t50() {
    let a = 4278190219u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_brown_t75() {
    let a = 4278190219u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_brown_t100() {
    let a = 4278190219u32;
    let b = 4289014314u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_gold_t00() {
    let a = 4278190219u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_gold_t25() {
    let a = 4278190219u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_gold_t50() {
    let a = 4278190219u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_gold_t75() {
    let a = 4278190219u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_gold_t100() {
    let a = 4278190219u32;
    let b = 4294956800u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_pink_t00() {
    let a = 4278190219u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_pink_t25() {
    let a = 4278190219u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_pink_t50() {
    let a = 4278190219u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_pink_t75() {
    let a = 4278190219u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_pink_t100() {
    let a = 4278190219u32;
    let b = 4294951115u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_indigo_t00() {
    let a = 4278190219u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_indigo_t25() {
    let a = 4278190219u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_indigo_t50() {
    let a = 4278190219u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_indigo_t75() {
    let a = 4278190219u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_indigo_t100() {
    let a = 4278190219u32;
    let b = 4283105410u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_violet_t00() {
    let a = 4278190219u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_violet_t25() {
    let a = 4278190219u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_violet_t50() {
    let a = 4278190219u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_violet_t75() {
    let a = 4278190219u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_violet_t100() {
    let a = 4278190219u32;
    let b = 4293821166u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_tan_t00() {
    let a = 4278190219u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_tan_t25() {
    let a = 4278190219u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_tan_t50() {
    let a = 4278190219u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_tan_t75() {
    let a = 4278190219u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_tan_t100() {
    let a = 4278190219u32;
    let b = 4291998860u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_salmon_t00() {
    let a = 4278190219u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_salmon_t25() {
    let a = 4278190219u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_salmon_t50() {
    let a = 4278190219u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_salmon_t75() {
    let a = 4278190219u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_salmon_t100() {
    let a = 4278190219u32;
    let b = 4294606962u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_khaki_t00() {
    let a = 4278190219u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_khaki_t25() {
    let a = 4278190219u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_khaki_t50() {
    let a = 4278190219u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_khaki_t75() {
    let a = 4278190219u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_khaki_t100() {
    let a = 4278190219u32;
    let b = 4293977740u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_plum_t00() {
    let a = 4278190219u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_plum_t25() {
    let a = 4278190219u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_plum_t50() {
    let a = 4278190219u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_plum_t75() {
    let a = 4278190219u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_plum_t100() {
    let a = 4278190219u32;
    let b = 4292714717u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_orchid_t00() {
    let a = 4278190219u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_orchid_t25() {
    let a = 4278190219u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_orchid_t50() {
    let a = 4278190219u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_orchid_t75() {
    let a = 4278190219u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_orchid_t100() {
    let a = 4278190219u32;
    let b = 4292505814u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_crimson_t00() {
    let a = 4278190219u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_crimson_t25() {
    let a = 4278190219u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_crimson_t50() {
    let a = 4278190219u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_crimson_t75() {
    let a = 4278190219u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_crimson_t100() {
    let a = 4278190219u32;
    let b = 4292613180u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_darkblue_t00() {
    let a = 4278190219u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_darkblue_t25() {
    let a = 4278190219u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.25);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_darkblue_t50() {
    let a = 4278190219u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.5);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_darkblue_t75() {
    let a = 4278190219u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 0.75);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_darkblue_darkblue_t100() {
    let a = 4278190219u32;
    let b = 4278190219u32;
    let mixed = lerp_color(a, b, 1.0);
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let (ma, mr, mg, mb) = argb_channels(mixed);
    assert!(between(aa, ba, ma));
    assert!(between(ar, br, mr));
    assert!(between(ag, bg, mg));
    assert!(between(ab, bb, mb));
}

#[test]
fn color_mix_random_0() {
    let a = 2746317213u32;
    let b = 1181241943u32;
    let mixed = lerp_color(a, b, 0.22321073814882275);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_1() {
    let a = 3163119785u32;
    let b = 1812140441u32;
    let mixed = lerp_color(a, b, 0.029797219438070344);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_2() {
    let a = 939042955u32;
    let b = 2340505846u32;
    let mixed = lerp_color(a, b, 0.2204406220406967);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_3() {
    let a = 2530876844u32;
    let b = 3460967357u32;
    let mixed = lerp_color(a, b, 0.6981393949882269);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_4() {
    let a = 1461364854u32;
    let b = 667779376u32;
    let mixed = lerp_color(a, b, 0.9572130722067812);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_5() {
    let a = 1445662585u32;
    let b = 398340369u32;
    let mixed = lerp_color(a, b, 0.09671637683346401);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_6() {
    let a = 3639960595u32;
    let b = 2592983555u32;
    let mixed = lerp_color(a, b, 0.8071282732743802);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_7() {
    let a = 3134174160u32;
    let b = 2303082117u32;
    let mixed = lerp_color(a, b, 0.9731157639793706);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_8() {
    let a = 1625792787u32;
    let b = 2370996465u32;
    let mixed = lerp_color(a, b, 0.8294046642529949);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_9() {
    let a = 3701002945u32;
    let b = 2479708607u32;
    let mixed = lerp_color(a, b, 0.7045718362149235);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_10() {
    let a = 433797840u32;
    let b = 1193887545u32;
    let mixed = lerp_color(a, b, 0.6356844442644002);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_11() {
    let a = 1566942273u32;
    let b = 1589915144u32;
    let mixed = lerp_color(a, b, 0.2095070307714877);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_12() {
    let a = 2783290795u32;
    let b = 3131575764u32;
    let mixed = lerp_color(a, b, 0.1634024937619284);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_13() {
    let a = 1629748727u32;
    let b = 2392080953u32;
    let mixed = lerp_color(a, b, 0.6846142509898746);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_14() {
    let a = 3332894265u32;
    let b = 1354860540u32;
    let mixed = lerp_color(a, b, 0.26774087597570273);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_15() {
    let a = 1351531223u32;
    let b = 2815087637u32;
    let mixed = lerp_color(a, b, 0.39563190106066426);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_16() {
    let a = 1970753705u32;
    let b = 1137651678u32;
    let mixed = lerp_color(a, b, 0.24662750769398345);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_17() {
    let a = 2510777721u32;
    let b = 1715412119u32;
    let mixed = lerp_color(a, b, 0.21932075915728333);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_18() {
    let a = 4284391408u32;
    let b = 2188398760u32;
    let mixed = lerp_color(a, b, 0.09090941217379389);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_19() {
    let a = 470939445u32;
    let b = 2694860228u32;
    let mixed = lerp_color(a, b, 0.7920793643629641);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_20() {
    let a = 272849424u32;
    let b = 4278308761u32;
    let mixed = lerp_color(a, b, 0.529114345099137);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_21() {
    let a = 3095476665u32;
    let b = 2752909971u32;
    let mixed = lerp_color(a, b, 0.11155217359587644);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_22() {
    let a = 1867302554u32;
    let b = 1948728483u32;
    let mixed = lerp_color(a, b, 0.9538159275210801);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_23() {
    let a = 3919706735u32;
    let b = 2615507143u32;
    let mixed = lerp_color(a, b, 0.1528392685496348);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_24() {
    let a = 3274958945u32;
    let b = 1392239675u32;
    let mixed = lerp_color(a, b, 0.019476742385832302);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_25() {
    let a = 3990448177u32;
    let b = 1320763135u32;
    let mixed = lerp_color(a, b, 0.05792516649418755);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_26() {
    let a = 4067116918u32;
    let b = 3289233844u32;
    let mixed = lerp_color(a, b, 0.1283914644997628);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_27() {
    let a = 2361388464u32;
    let b = 1338811290u32;
    let mixed = lerp_color(a, b, 0.9951493566608947);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_28() {
    let a = 2791205006u32;
    let b = 2222971316u32;
    let mixed = lerp_color(a, b, 0.12100419586826572);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_29() {
    let a = 965067727u32;
    let b = 1452066459u32;
    let mixed = lerp_color(a, b, 0.5883087184572333);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_30() {
    let a = 945826486u32;
    let b = 2710566582u32;
    let mixed = lerp_color(a, b, 0.22894178381115438);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_31() {
    let a = 3888749350u32;
    let b = 3692105921u32;
    let mixed = lerp_color(a, b, 0.07085734988865344);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_32() {
    let a = 1022222125u32;
    let b = 2873237671u32;
    let mixed = lerp_color(a, b, 0.2142368073704386);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_33() {
    let a = 2030106617u32;
    let b = 3369914783u32;
    let mixed = lerp_color(a, b, 0.8074969977666434);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_34() {
    let a = 817804383u32;
    let b = 1851350739u32;
    let mixed = lerp_color(a, b, 0.4235786230199208);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_35() {
    let a = 3131356954u32;
    let b = 422701550u32;
    let mixed = lerp_color(a, b, 0.4026212821022688);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_36() {
    let a = 3700855390u32;
    let b = 1067970820u32;
    let mixed = lerp_color(a, b, 0.1902089084408115);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_37() {
    let a = 1926780541u32;
    let b = 1811967841u32;
    let mixed = lerp_color(a, b, 0.27854514466694047);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_38() {
    let a = 3965395580u32;
    let b = 2363629219u32;
    let mixed = lerp_color(a, b, 0.05058832952488124);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_39() {
    let a = 3590711152u32;
    let b = 4161807235u32;
    let mixed = lerp_color(a, b, 0.9263669830081276);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_40() {
    let a = 3645120421u32;
    let b = 714300770u32;
    let mixed = lerp_color(a, b, 0.48564112545071847);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_41() {
    let a = 251837136u32;
    let b = 1627677155u32;
    let mixed = lerp_color(a, b, 0.9853088437797259);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_42() {
    let a = 1954246074u32;
    let b = 3085540042u32;
    let mixed = lerp_color(a, b, 0.15479682527406413);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_43() {
    let a = 1274350418u32;
    let b = 4160575046u32;
    let mixed = lerp_color(a, b, 0.5791802908162562);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_44() {
    let a = 2328710672u32;
    let b = 3212530587u32;
    let mixed = lerp_color(a, b, 0.05716527290748308);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_45() {
    let a = 2509023674u32;
    let b = 676168421u32;
    let mixed = lerp_color(a, b, 0.9607789032744504);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_46() {
    let a = 798112150u32;
    let b = 2555656321u32;
    let mixed = lerp_color(a, b, 0.6752125536040902);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_47() {
    let a = 1010193046u32;
    let b = 2553440342u32;
    let mixed = lerp_color(a, b, 0.6193815103321031);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_48() {
    let a = 2245334677u32;
    let b = 4014532821u32;
    let mixed = lerp_color(a, b, 0.20425919942353643);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_49() {
    let a = 3076020365u32;
    let b = 1025148381u32;
    let mixed = lerp_color(a, b, 0.3957858467912545);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_50() {
    let a = 1288477634u32;
    let b = 311570307u32;
    let mixed = lerp_color(a, b, 0.4582855226185861);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_51() {
    let a = 4278201677u32;
    let b = 1139027119u32;
    let mixed = lerp_color(a, b, 0.9332593779937091);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_52() {
    let a = 3783282817u32;
    let b = 3776436931u32;
    let mixed = lerp_color(a, b, 0.36952708873888396);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_53() {
    let a = 677517496u32;
    let b = 3021680963u32;
    let mixed = lerp_color(a, b, 0.6116777657259501);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_54() {
    let a = 2849232839u32;
    let b = 576775951u32;
    let mixed = lerp_color(a, b, 0.11542867041910221);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_55() {
    let a = 2376077463u32;
    let b = 1169726681u32;
    let mixed = lerp_color(a, b, 0.6048298270302239);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_56() {
    let a = 3082120871u32;
    let b = 2098228320u32;
    let mixed = lerp_color(a, b, 0.9053364910793232);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_57() {
    let a = 3633987776u32;
    let b = 1188332531u32;
    let mixed = lerp_color(a, b, 0.0035456890877823);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_58() {
    let a = 3311931853u32;
    let b = 1125089309u32;
    let mixed = lerp_color(a, b, 0.7412309083479308);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_59() {
    let a = 41531046u32;
    let b = 3882343658u32;
    let mixed = lerp_color(a, b, 0.5455902892055223);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_60() {
    let a = 3584558315u32;
    let b = 636057975u32;
    let mixed = lerp_color(a, b, 0.12744551928213876);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_61() {
    let a = 1323959527u32;
    let b = 3696689457u32;
    let mixed = lerp_color(a, b, 0.8989246365264746);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_62() {
    let a = 441495235u32;
    let b = 3993808565u32;
    let mixed = lerp_color(a, b, 0.864605696219964);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_63() {
    let a = 3482238042u32;
    let b = 3785653776u32;
    let mixed = lerp_color(a, b, 0.024786361898188725);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_64() {
    let a = 3997823785u32;
    let b = 3482141802u32;
    let mixed = lerp_color(a, b, 0.26680570959447203);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_65() {
    let a = 464267175u32;
    let b = 3745927824u32;
    let mixed = lerp_color(a, b, 0.8585932513377816);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_66() {
    let a = 955345537u32;
    let b = 1976987348u32;
    let mixed = lerp_color(a, b, 0.30519086733860057);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_67() {
    let a = 977515194u32;
    let b = 829486135u32;
    let mixed = lerp_color(a, b, 0.3282619511977065);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_68() {
    let a = 3712367625u32;
    let b = 1198832728u32;
    let mixed = lerp_color(a, b, 0.6414817386076277);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_69() {
    let a = 2303029031u32;
    let b = 4033992825u32;
    let mixed = lerp_color(a, b, 0.11534175185142759);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_70() {
    let a = 4167838882u32;
    let b = 1140169349u32;
    let mixed = lerp_color(a, b, 0.1084025472147111);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_71() {
    let a = 1866437132u32;
    let b = 1347233823u32;
    let mixed = lerp_color(a, b, 0.6062088533061433);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_72() {
    let a = 2196545325u32;
    let b = 2476426797u32;
    let mixed = lerp_color(a, b, 0.25472250613858194);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_73() {
    let a = 3044209616u32;
    let b = 2880327491u32;
    let mixed = lerp_color(a, b, 0.3642214717812642);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_74() {
    let a = 3642197907u32;
    let b = 1754034197u32;
    let mixed = lerp_color(a, b, 0.40240038705772463);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_75() {
    let a = 546696950u32;
    let b = 4038831207u32;
    let mixed = lerp_color(a, b, 0.6773179452727329);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_76() {
    let a = 3877520294u32;
    let b = 1292569882u32;
    let mixed = lerp_color(a, b, 0.5479372131356982);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_77() {
    let a = 1743499u32;
    let b = 1232285036u32;
    let mixed = lerp_color(a, b, 0.4298881499898346);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_78() {
    let a = 2811939242u32;
    let b = 1997109065u32;
    let mixed = lerp_color(a, b, 0.4421597993048074);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_79() {
    let a = 364194056u32;
    let b = 1439622619u32;
    let mixed = lerp_color(a, b, 0.8184234645366643);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_80() {
    let a = 3226113732u32;
    let b = 2889635392u32;
    let mixed = lerp_color(a, b, 0.22464066599728827);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_81() {
    let a = 855256552u32;
    let b = 104906255u32;
    let mixed = lerp_color(a, b, 0.24484254407835015);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_82() {
    let a = 312794864u32;
    let b = 2990818727u32;
    let mixed = lerp_color(a, b, 0.49437716901043693);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_83() {
    let a = 1047905204u32;
    let b = 1825989011u32;
    let mixed = lerp_color(a, b, 0.17588668170653166);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_84() {
    let a = 2224611603u32;
    let b = 3643576871u32;
    let mixed = lerp_color(a, b, 0.45646182547017256);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_85() {
    let a = 3442058095u32;
    let b = 2557448229u32;
    let mixed = lerp_color(a, b, 0.9500396084431559);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_86() {
    let a = 3828645201u32;
    let b = 2168005699u32;
    let mixed = lerp_color(a, b, 0.830569169721415);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_87() {
    let a = 2353092123u32;
    let b = 3853479481u32;
    let mixed = lerp_color(a, b, 0.7436554421595849);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_88() {
    let a = 2038711176u32;
    let b = 2738735023u32;
    let mixed = lerp_color(a, b, 0.7658136842971655);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_89() {
    let a = 2238965651u32;
    let b = 2691864041u32;
    let mixed = lerp_color(a, b, 0.2745974469175383);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_90() {
    let a = 1227193073u32;
    let b = 1167007513u32;
    let mixed = lerp_color(a, b, 0.3197095684187623);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_91() {
    let a = 2319936135u32;
    let b = 594312071u32;
    let mixed = lerp_color(a, b, 0.23126147972818678);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_92() {
    let a = 2980491761u32;
    let b = 3034047118u32;
    let mixed = lerp_color(a, b, 0.06422885071387807);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_93() {
    let a = 1750625978u32;
    let b = 2330497115u32;
    let mixed = lerp_color(a, b, 0.41577423410315595);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_94() {
    let a = 1804502687u32;
    let b = 2987248494u32;
    let mixed = lerp_color(a, b, 0.8567320323039342);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_95() {
    let a = 1633724084u32;
    let b = 1510792572u32;
    let mixed = lerp_color(a, b, 0.7534751250593859);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_96() {
    let a = 947206476u32;
    let b = 942408767u32;
    let mixed = lerp_color(a, b, 0.4358359760466366);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_97() {
    let a = 124660666u32;
    let b = 116402431u32;
    let mixed = lerp_color(a, b, 0.6427496480093358);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_98() {
    let a = 1982979741u32;
    let b = 215970859u32;
    let mixed = lerp_color(a, b, 0.37910386418813957);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_99() {
    let a = 909074012u32;
    let b = 1403792057u32;
    let mixed = lerp_color(a, b, 0.7612297078940271);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_100() {
    let a = 1628334692u32;
    let b = 3573087602u32;
    let mixed = lerp_color(a, b, 0.2522715317823806);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_101() {
    let a = 351784589u32;
    let b = 2316787198u32;
    let mixed = lerp_color(a, b, 0.9999078285092092);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_102() {
    let a = 1503068227u32;
    let b = 2792347639u32;
    let mixed = lerp_color(a, b, 0.7812330496108949);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_103() {
    let a = 2799264931u32;
    let b = 3239406957u32;
    let mixed = lerp_color(a, b, 0.9496117327159889);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_104() {
    let a = 654477195u32;
    let b = 542114964u32;
    let mixed = lerp_color(a, b, 0.6694588446199107);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_105() {
    let a = 936150587u32;
    let b = 3004179184u32;
    let mixed = lerp_color(a, b, 0.7668980983562408);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_106() {
    let a = 3518871744u32;
    let b = 4143444172u32;
    let mixed = lerp_color(a, b, 0.10809874965760657);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_107() {
    let a = 4115320994u32;
    let b = 3070964768u32;
    let mixed = lerp_color(a, b, 0.07599647784305996);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_108() {
    let a = 2693985578u32;
    let b = 3317780148u32;
    let mixed = lerp_color(a, b, 0.8502932390887963);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_109() {
    let a = 3361393222u32;
    let b = 1591589823u32;
    let mixed = lerp_color(a, b, 0.5059607896770779);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_110() {
    let a = 1465576748u32;
    let b = 3648899533u32;
    let mixed = lerp_color(a, b, 0.8223309180900581);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_111() {
    let a = 453285987u32;
    let b = 4126551191u32;
    let mixed = lerp_color(a, b, 0.6355851061014459);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_112() {
    let a = 3559270786u32;
    let b = 3037867512u32;
    let mixed = lerp_color(a, b, 0.43548714500767705);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_113() {
    let a = 2076605983u32;
    let b = 1152750071u32;
    let mixed = lerp_color(a, b, 0.8517131600193318);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_114() {
    let a = 372214308u32;
    let b = 3786577118u32;
    let mixed = lerp_color(a, b, 0.243863439190956);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_115() {
    let a = 1627746667u32;
    let b = 123265537u32;
    let mixed = lerp_color(a, b, 0.8509528363124591);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_116() {
    let a = 780996231u32;
    let b = 911047815u32;
    let mixed = lerp_color(a, b, 0.7978323568280965);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_117() {
    let a = 1461744198u32;
    let b = 4071897791u32;
    let mixed = lerp_color(a, b, 0.08561296195802126);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_118() {
    let a = 3092697141u32;
    let b = 3256292393u32;
    let mixed = lerp_color(a, b, 0.690609339446523);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_119() {
    let a = 2108061573u32;
    let b = 3405620755u32;
    let mixed = lerp_color(a, b, 0.09305335055467168);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_120() {
    let a = 951749308u32;
    let b = 2971203213u32;
    let mixed = lerp_color(a, b, 0.3062060301300884);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_121() {
    let a = 2497762234u32;
    let b = 2280292341u32;
    let mixed = lerp_color(a, b, 0.42550381270521476);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_122() {
    let a = 1420737819u32;
    let b = 3018739003u32;
    let mixed = lerp_color(a, b, 0.27091642697619633);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_123() {
    let a = 1079770569u32;
    let b = 827143233u32;
    let mixed = lerp_color(a, b, 0.11955474125505283);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_124() {
    let a = 795212538u32;
    let b = 2079617090u32;
    let mixed = lerp_color(a, b, 0.7245850010930516);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_125() {
    let a = 833728665u32;
    let b = 977032766u32;
    let mixed = lerp_color(a, b, 0.17944154368540333);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_126() {
    let a = 2294092753u32;
    let b = 1178158203u32;
    let mixed = lerp_color(a, b, 0.9742949311027379);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_127() {
    let a = 2376658660u32;
    let b = 2108307952u32;
    let mixed = lerp_color(a, b, 0.8727197349985346);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_128() {
    let a = 2465587067u32;
    let b = 2016044512u32;
    let mixed = lerp_color(a, b, 0.44046879813601025);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_129() {
    let a = 220661337u32;
    let b = 2051831252u32;
    let mixed = lerp_color(a, b, 0.8221156452994304);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_130() {
    let a = 1721025347u32;
    let b = 230249217u32;
    let mixed = lerp_color(a, b, 0.14919758447365516);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_131() {
    let a = 1304963614u32;
    let b = 4268845844u32;
    let mixed = lerp_color(a, b, 0.11845156221146158);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_132() {
    let a = 3283259600u32;
    let b = 2244431947u32;
    let mixed = lerp_color(a, b, 0.45051446488875424);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_133() {
    let a = 1901472238u32;
    let b = 4252151888u32;
    let mixed = lerp_color(a, b, 0.3053802443193604);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_134() {
    let a = 2667292043u32;
    let b = 3178659381u32;
    let mixed = lerp_color(a, b, 0.947590200325378);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_135() {
    let a = 906346324u32;
    let b = 2836517266u32;
    let mixed = lerp_color(a, b, 0.15705709338087714);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_136() {
    let a = 322401182u32;
    let b = 11492154u32;
    let mixed = lerp_color(a, b, 0.4505037046177024);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_137() {
    let a = 2550399650u32;
    let b = 1250949136u32;
    let mixed = lerp_color(a, b, 0.23147623455602584);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_138() {
    let a = 3036352185u32;
    let b = 1950049698u32;
    let mixed = lerp_color(a, b, 0.6873849200712427);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_139() {
    let a = 3968167735u32;
    let b = 4010075517u32;
    let mixed = lerp_color(a, b, 0.42513896610421165);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_140() {
    let a = 2338877621u32;
    let b = 2781569954u32;
    let mixed = lerp_color(a, b, 0.9084114452126061);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_141() {
    let a = 3550353803u32;
    let b = 306702926u32;
    let mixed = lerp_color(a, b, 0.16592278922072468);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_142() {
    let a = 1239573053u32;
    let b = 534094883u32;
    let mixed = lerp_color(a, b, 0.6886779912120937);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_143() {
    let a = 3005333281u32;
    let b = 4048763624u32;
    let mixed = lerp_color(a, b, 0.5004721771179256);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_144() {
    let a = 2120834317u32;
    let b = 1075321966u32;
    let mixed = lerp_color(a, b, 0.0913268866309852);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_145() {
    let a = 4083595988u32;
    let b = 3248149900u32;
    let mixed = lerp_color(a, b, 0.47050082325163356);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_146() {
    let a = 2798211967u32;
    let b = 3934502656u32;
    let mixed = lerp_color(a, b, 0.18148914722312592);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_147() {
    let a = 2513971584u32;
    let b = 391883149u32;
    let mixed = lerp_color(a, b, 0.34796105629465046);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_148() {
    let a = 1431548670u32;
    let b = 2878201524u32;
    let mixed = lerp_color(a, b, 0.8577330944003526);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_149() {
    let a = 1416495962u32;
    let b = 2979305739u32;
    let mixed = lerp_color(a, b, 0.28821779536145575);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_150() {
    let a = 4059575358u32;
    let b = 2362646960u32;
    let mixed = lerp_color(a, b, 0.45482590860172945);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_151() {
    let a = 1350840898u32;
    let b = 1388450337u32;
    let mixed = lerp_color(a, b, 0.9701847268085771);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_152() {
    let a = 4243939720u32;
    let b = 2330421741u32;
    let mixed = lerp_color(a, b, 0.4132475707993215);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_153() {
    let a = 3248898619u32;
    let b = 2686110098u32;
    let mixed = lerp_color(a, b, 0.759990536061017);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_154() {
    let a = 874275988u32;
    let b = 2358880404u32;
    let mixed = lerp_color(a, b, 0.9276727608444477);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_155() {
    let a = 2998961044u32;
    let b = 521521078u32;
    let mixed = lerp_color(a, b, 0.9731468158216944);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_156() {
    let a = 680229045u32;
    let b = 2365835550u32;
    let mixed = lerp_color(a, b, 0.552251409053733);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_157() {
    let a = 400330495u32;
    let b = 3921003983u32;
    let mixed = lerp_color(a, b, 0.4614478941787834);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_158() {
    let a = 3574027737u32;
    let b = 3077787850u32;
    let mixed = lerp_color(a, b, 0.5088720150695117);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_159() {
    let a = 1174350979u32;
    let b = 3585112032u32;
    let mixed = lerp_color(a, b, 0.9802446326033755);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_160() {
    let a = 1046816259u32;
    let b = 2367665472u32;
    let mixed = lerp_color(a, b, 0.3835860132471499);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_161() {
    let a = 3776677517u32;
    let b = 3710967433u32;
    let mixed = lerp_color(a, b, 0.27624740282204097);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_162() {
    let a = 1782164134u32;
    let b = 2180716723u32;
    let mixed = lerp_color(a, b, 0.8205494731855784);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_163() {
    let a = 638212450u32;
    let b = 2313185971u32;
    let mixed = lerp_color(a, b, 0.34512394169300753);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_164() {
    let a = 2334014365u32;
    let b = 2995732958u32;
    let mixed = lerp_color(a, b, 0.5717976419849011);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_165() {
    let a = 3330938159u32;
    let b = 187463722u32;
    let mixed = lerp_color(a, b, 0.7447051515651959);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_166() {
    let a = 3484974703u32;
    let b = 4212581851u32;
    let mixed = lerp_color(a, b, 0.49532864961642353);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_167() {
    let a = 158998032u32;
    let b = 2534805646u32;
    let mixed = lerp_color(a, b, 0.8697003133622154);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_168() {
    let a = 1891100776u32;
    let b = 1962491159u32;
    let mixed = lerp_color(a, b, 0.7224438275706426);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_169() {
    let a = 662976399u32;
    let b = 4162697889u32;
    let mixed = lerp_color(a, b, 0.3385612340514317);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_170() {
    let a = 2975143612u32;
    let b = 2791027186u32;
    let mixed = lerp_color(a, b, 0.8517652923506914);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_171() {
    let a = 3261605950u32;
    let b = 293864877u32;
    let mixed = lerp_color(a, b, 0.6311610168546405);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_172() {
    let a = 3955360367u32;
    let b = 4283911723u32;
    let mixed = lerp_color(a, b, 0.746766366737927);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_173() {
    let a = 3747699292u32;
    let b = 1905584866u32;
    let mixed = lerp_color(a, b, 0.6940011627932345);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_174() {
    let a = 3880176825u32;
    let b = 197529702u32;
    let mixed = lerp_color(a, b, 0.7961434651622118);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_175() {
    let a = 1260005019u32;
    let b = 1609930218u32;
    let mixed = lerp_color(a, b, 0.14556979569939843);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_176() {
    let a = 2281341978u32;
    let b = 3403845222u32;
    let mixed = lerp_color(a, b, 0.16998364906809738);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_177() {
    let a = 3740227599u32;
    let b = 1034356087u32;
    let mixed = lerp_color(a, b, 0.9128290160235548);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_178() {
    let a = 614685938u32;
    let b = 1090824373u32;
    let mixed = lerp_color(a, b, 0.25532670815915404);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_179() {
    let a = 3455872736u32;
    let b = 3870665004u32;
    let mixed = lerp_color(a, b, 0.6776108856990795);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_180() {
    let a = 678500147u32;
    let b = 2523601252u32;
    let mixed = lerp_color(a, b, 0.6389387023600122);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_181() {
    let a = 1074163698u32;
    let b = 3630552730u32;
    let mixed = lerp_color(a, b, 0.19921699910889235);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_182() {
    let a = 2075362821u32;
    let b = 1018790736u32;
    let mixed = lerp_color(a, b, 0.5719226923507389);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_183() {
    let a = 2468798461u32;
    let b = 1268006448u32;
    let mixed = lerp_color(a, b, 0.9779444845768627);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_184() {
    let a = 2827075539u32;
    let b = 1178884276u32;
    let mixed = lerp_color(a, b, 0.565929016955699);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_185() {
    let a = 3431078106u32;
    let b = 1513206988u32;
    let mixed = lerp_color(a, b, 0.6366178780058919);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_186() {
    let a = 2666707262u32;
    let b = 3600630513u32;
    let mixed = lerp_color(a, b, 0.6282481036868983);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_187() {
    let a = 2776011793u32;
    let b = 1893321208u32;
    let mixed = lerp_color(a, b, 0.5795738053684028);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_188() {
    let a = 3145461251u32;
    let b = 1267489756u32;
    let mixed = lerp_color(a, b, 0.7474808649383715);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_189() {
    let a = 754368373u32;
    let b = 4172515979u32;
    let mixed = lerp_color(a, b, 0.530852373702785);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_190() {
    let a = 3923396682u32;
    let b = 3566852761u32;
    let mixed = lerp_color(a, b, 0.2569700845632623);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_191() {
    let a = 3463841709u32;
    let b = 494650131u32;
    let mixed = lerp_color(a, b, 0.9628932928688776);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_192() {
    let a = 4151086814u32;
    let b = 4208819875u32;
    let mixed = lerp_color(a, b, 0.9672697473000323);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_193() {
    let a = 1570991899u32;
    let b = 3395953188u32;
    let mixed = lerp_color(a, b, 0.013918655100901178);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_194() {
    let a = 2304560537u32;
    let b = 1953291127u32;
    let mixed = lerp_color(a, b, 0.6728283818737536);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_195() {
    let a = 2887681752u32;
    let b = 2510666490u32;
    let mixed = lerp_color(a, b, 0.8224173012267743);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_196() {
    let a = 4038522943u32;
    let b = 1004257438u32;
    let mixed = lerp_color(a, b, 0.025024649646482322);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_197() {
    let a = 2411226340u32;
    let b = 3538431800u32;
    let mixed = lerp_color(a, b, 0.909387638427892);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_198() {
    let a = 1753617371u32;
    let b = 600337712u32;
    let mixed = lerp_color(a, b, 0.9462615328819463);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_199() {
    let a = 2115806625u32;
    let b = 417436465u32;
    let mixed = lerp_color(a, b, 0.8872593085285023);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_200() {
    let a = 582672654u32;
    let b = 1948385094u32;
    let mixed = lerp_color(a, b, 0.6704862188501712);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_201() {
    let a = 4086753847u32;
    let b = 1591414076u32;
    let mixed = lerp_color(a, b, 0.44338308606070165);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_202() {
    let a = 4082603360u32;
    let b = 3674130601u32;
    let mixed = lerp_color(a, b, 0.09935462460613032);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_203() {
    let a = 2944974316u32;
    let b = 1540492440u32;
    let mixed = lerp_color(a, b, 0.3981396427443731);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_204() {
    let a = 1952996248u32;
    let b = 2846570058u32;
    let mixed = lerp_color(a, b, 0.6417044672332176);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_205() {
    let a = 91729577u32;
    let b = 3379257051u32;
    let mixed = lerp_color(a, b, 0.24356889716402363);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_206() {
    let a = 2424843951u32;
    let b = 3735313433u32;
    let mixed = lerp_color(a, b, 0.3285595534322304);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_207() {
    let a = 12178595u32;
    let b = 749459431u32;
    let mixed = lerp_color(a, b, 0.6610576425973168);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_208() {
    let a = 110724913u32;
    let b = 63824611u32;
    let mixed = lerp_color(a, b, 0.7899846642347539);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_209() {
    let a = 1390587865u32;
    let b = 748381742u32;
    let mixed = lerp_color(a, b, 0.05239901786117651);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_210() {
    let a = 3185654811u32;
    let b = 2259520140u32;
    let mixed = lerp_color(a, b, 0.7456652750339957);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_211() {
    let a = 2045460840u32;
    let b = 3341557731u32;
    let mixed = lerp_color(a, b, 0.5132379576091917);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_212() {
    let a = 468383404u32;
    let b = 2163970710u32;
    let mixed = lerp_color(a, b, 0.9454156429701063);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_213() {
    let a = 2239615923u32;
    let b = 4140460939u32;
    let mixed = lerp_color(a, b, 0.06082540749450582);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_214() {
    let a = 1724932977u32;
    let b = 2946766309u32;
    let mixed = lerp_color(a, b, 0.4902688541442253);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_215() {
    let a = 3907135299u32;
    let b = 346992476u32;
    let mixed = lerp_color(a, b, 0.60829742363344);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_216() {
    let a = 282103057u32;
    let b = 1396660850u32;
    let mixed = lerp_color(a, b, 0.9946277558609236);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_217() {
    let a = 2278724262u32;
    let b = 2600288277u32;
    let mixed = lerp_color(a, b, 0.09917846167904198);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_218() {
    let a = 3014119648u32;
    let b = 923517027u32;
    let mixed = lerp_color(a, b, 0.4515549159652815);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_219() {
    let a = 981372436u32;
    let b = 1947762953u32;
    let mixed = lerp_color(a, b, 0.41598965026149526);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_220() {
    let a = 408390575u32;
    let b = 1832937460u32;
    let mixed = lerp_color(a, b, 0.6651078630603089);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_221() {
    let a = 3964190549u32;
    let b = 288335378u32;
    let mixed = lerp_color(a, b, 0.8317718884748545);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_222() {
    let a = 400420225u32;
    let b = 3173104657u32;
    let mixed = lerp_color(a, b, 0.8117692852773923);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_223() {
    let a = 2389594115u32;
    let b = 524979361u32;
    let mixed = lerp_color(a, b, 0.35359807963376766);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_224() {
    let a = 3222446335u32;
    let b = 3096932037u32;
    let mixed = lerp_color(a, b, 0.9683986253114745);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_225() {
    let a = 2578741716u32;
    let b = 1510308881u32;
    let mixed = lerp_color(a, b, 0.5779185183898549);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_226() {
    let a = 913706213u32;
    let b = 2820660931u32;
    let mixed = lerp_color(a, b, 0.22424486910756558);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_227() {
    let a = 464794418u32;
    let b = 1578662692u32;
    let mixed = lerp_color(a, b, 0.7626056319368497);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_228() {
    let a = 2465740756u32;
    let b = 3466989388u32;
    let mixed = lerp_color(a, b, 0.8451551613283581);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_229() {
    let a = 1148679234u32;
    let b = 774881143u32;
    let mixed = lerp_color(a, b, 0.7026987728656047);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_230() {
    let a = 1459535801u32;
    let b = 26224160u32;
    let mixed = lerp_color(a, b, 0.8698627065364382);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_231() {
    let a = 1721355673u32;
    let b = 131671246u32;
    let mixed = lerp_color(a, b, 0.7461117620057067);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_232() {
    let a = 923988689u32;
    let b = 1803166816u32;
    let mixed = lerp_color(a, b, 0.3408959817693328);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_233() {
    let a = 1589365925u32;
    let b = 3099231080u32;
    let mixed = lerp_color(a, b, 0.776835619966741);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_234() {
    let a = 225953184u32;
    let b = 2653594796u32;
    let mixed = lerp_color(a, b, 0.673968710613113);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_235() {
    let a = 1168672809u32;
    let b = 2843005049u32;
    let mixed = lerp_color(a, b, 0.48566170489099625);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_236() {
    let a = 1898565319u32;
    let b = 1173242669u32;
    let mixed = lerp_color(a, b, 0.7549431436683707);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_237() {
    let a = 488842470u32;
    let b = 1846465000u32;
    let mixed = lerp_color(a, b, 0.28324647008044934);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_238() {
    let a = 2865312534u32;
    let b = 195066088u32;
    let mixed = lerp_color(a, b, 0.39526339608762895);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_239() {
    let a = 2574081104u32;
    let b = 33015788u32;
    let mixed = lerp_color(a, b, 0.3014193620184368);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_240() {
    let a = 1097447932u32;
    let b = 1409274786u32;
    let mixed = lerp_color(a, b, 0.0077299065693119395);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_241() {
    let a = 3208401216u32;
    let b = 754603440u32;
    let mixed = lerp_color(a, b, 0.38020744571523624);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_242() {
    let a = 3022245086u32;
    let b = 3462603446u32;
    let mixed = lerp_color(a, b, 0.07207549659215784);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_243() {
    let a = 181686832u32;
    let b = 80494302u32;
    let mixed = lerp_color(a, b, 0.9211624345024124);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_244() {
    let a = 3702734323u32;
    let b = 2472866768u32;
    let mixed = lerp_color(a, b, 0.573399680885843);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_245() {
    let a = 1793981895u32;
    let b = 494665880u32;
    let mixed = lerp_color(a, b, 0.02085655902474881);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_246() {
    let a = 1394868732u32;
    let b = 2654827789u32;
    let mixed = lerp_color(a, b, 0.8320259130717071);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_247() {
    let a = 3950381001u32;
    let b = 378514962u32;
    let mixed = lerp_color(a, b, 0.8444843598146969);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_248() {
    let a = 1045036297u32;
    let b = 2529182928u32;
    let mixed = lerp_color(a, b, 0.5239625430006316);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_249() {
    let a = 1458198451u32;
    let b = 722124509u32;
    let mixed = lerp_color(a, b, 0.5104832845421483);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_250() {
    let a = 2190227431u32;
    let b = 1500555353u32;
    let mixed = lerp_color(a, b, 0.7273791056739043);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_251() {
    let a = 3500557310u32;
    let b = 1014766981u32;
    let mixed = lerp_color(a, b, 0.14644421827769438);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_252() {
    let a = 847275937u32;
    let b = 2587283948u32;
    let mixed = lerp_color(a, b, 0.760215295546892);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_253() {
    let a = 2815389788u32;
    let b = 2122216473u32;
    let mixed = lerp_color(a, b, 0.7544458252469858);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_254() {
    let a = 2682300615u32;
    let b = 2693878240u32;
    let mixed = lerp_color(a, b, 0.1509574013930769);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_255() {
    let a = 293287259u32;
    let b = 241257421u32;
    let mixed = lerp_color(a, b, 0.5073368852897782);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_256() {
    let a = 1333191560u32;
    let b = 1940955281u32;
    let mixed = lerp_color(a, b, 0.05689005083395238);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_257() {
    let a = 3572109834u32;
    let b = 3673457063u32;
    let mixed = lerp_color(a, b, 0.6150083884155736);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_258() {
    let a = 2177839698u32;
    let b = 3847761430u32;
    let mixed = lerp_color(a, b, 0.44973370365090626);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_259() {
    let a = 2799620568u32;
    let b = 265745534u32;
    let mixed = lerp_color(a, b, 0.10350187727039162);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_260() {
    let a = 3067961943u32;
    let b = 741134891u32;
    let mixed = lerp_color(a, b, 0.24774372359828423);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_261() {
    let a = 681809785u32;
    let b = 1215018687u32;
    let mixed = lerp_color(a, b, 0.4087693972473203);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_262() {
    let a = 2567900251u32;
    let b = 2780155330u32;
    let mixed = lerp_color(a, b, 0.06591185427971746);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_263() {
    let a = 2913617098u32;
    let b = 1220401982u32;
    let mixed = lerp_color(a, b, 0.7237336550024618);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_264() {
    let a = 3750707607u32;
    let b = 1431779064u32;
    let mixed = lerp_color(a, b, 0.5827395145864196);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_265() {
    let a = 1502468844u32;
    let b = 1683446724u32;
    let mixed = lerp_color(a, b, 0.5950412281515748);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_266() {
    let a = 4028688786u32;
    let b = 3400162238u32;
    let mixed = lerp_color(a, b, 0.813184783814801);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_267() {
    let a = 2260842187u32;
    let b = 1554039848u32;
    let mixed = lerp_color(a, b, 0.3625976689820444);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_268() {
    let a = 919950484u32;
    let b = 2088517710u32;
    let mixed = lerp_color(a, b, 0.22654304653388724);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_269() {
    let a = 590838716u32;
    let b = 331421524u32;
    let mixed = lerp_color(a, b, 0.8444283886858833);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_270() {
    let a = 1617999521u32;
    let b = 696846464u32;
    let mixed = lerp_color(a, b, 0.8313450566891255);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_271() {
    let a = 1879792991u32;
    let b = 1764624310u32;
    let mixed = lerp_color(a, b, 0.6763629221885329);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_272() {
    let a = 1928130926u32;
    let b = 2293560436u32;
    let mixed = lerp_color(a, b, 0.3094678965627896);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_273() {
    let a = 3586784711u32;
    let b = 4228136712u32;
    let mixed = lerp_color(a, b, 0.4616799784409892);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_274() {
    let a = 2265422548u32;
    let b = 4150090143u32;
    let mixed = lerp_color(a, b, 0.8168912395812401);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_275() {
    let a = 1073755632u32;
    let b = 2753842979u32;
    let mixed = lerp_color(a, b, 0.874116945052237);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_276() {
    let a = 3655730355u32;
    let b = 1224336336u32;
    let mixed = lerp_color(a, b, 0.7631168302916909);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_277() {
    let a = 1171629709u32;
    let b = 1878930355u32;
    let mixed = lerp_color(a, b, 0.9464132630117607);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_278() {
    let a = 114547603u32;
    let b = 228736604u32;
    let mixed = lerp_color(a, b, 0.5020071146932354);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_279() {
    let a = 1012659111u32;
    let b = 4271453859u32;
    let mixed = lerp_color(a, b, 0.3749126734177676);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_280() {
    let a = 121064582u32;
    let b = 3997866845u32;
    let mixed = lerp_color(a, b, 0.8391762876116057);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_281() {
    let a = 2791559885u32;
    let b = 3398953973u32;
    let mixed = lerp_color(a, b, 0.13759958772587166);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_282() {
    let a = 3563798877u32;
    let b = 3030254796u32;
    let mixed = lerp_color(a, b, 0.4486014739822466);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_283() {
    let a = 340272119u32;
    let b = 1099184899u32;
    let mixed = lerp_color(a, b, 0.834963099282381);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_284() {
    let a = 2266761348u32;
    let b = 1237386857u32;
    let mixed = lerp_color(a, b, 0.30115119458622);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_285() {
    let a = 205082311u32;
    let b = 1963288053u32;
    let mixed = lerp_color(a, b, 0.110857895290015);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_286() {
    let a = 3887576262u32;
    let b = 616657849u32;
    let mixed = lerp_color(a, b, 0.42923889310333374);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_287() {
    let a = 2640587058u32;
    let b = 1789144223u32;
    let mixed = lerp_color(a, b, 0.6643713017420091);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_288() {
    let a = 4186109152u32;
    let b = 2380064537u32;
    let mixed = lerp_color(a, b, 0.3904537325600641);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_289() {
    let a = 2019214800u32;
    let b = 2730185259u32;
    let mixed = lerp_color(a, b, 0.9810394225515603);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_290() {
    let a = 69759864u32;
    let b = 3386667704u32;
    let mixed = lerp_color(a, b, 0.3448024931633913);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_291() {
    let a = 2698343112u32;
    let b = 1428156550u32;
    let mixed = lerp_color(a, b, 0.044335688295208175);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_292() {
    let a = 2345111169u32;
    let b = 2986674107u32;
    let mixed = lerp_color(a, b, 0.6317358477583378);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_293() {
    let a = 3485356009u32;
    let b = 1965718821u32;
    let mixed = lerp_color(a, b, 0.29344257117503125);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_294() {
    let a = 179984654u32;
    let b = 4008797844u32;
    let mixed = lerp_color(a, b, 0.5153835892544988);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_295() {
    let a = 2332299081u32;
    let b = 1087974350u32;
    let mixed = lerp_color(a, b, 0.7532909188188649);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_296() {
    let a = 820782998u32;
    let b = 3353689019u32;
    let mixed = lerp_color(a, b, 0.8657982770780576);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_297() {
    let a = 1425605673u32;
    let b = 1580630311u32;
    let mixed = lerp_color(a, b, 0.8894865170122814);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_298() {
    let a = 3192482284u32;
    let b = 1660626647u32;
    let mixed = lerp_color(a, b, 0.973723584315309);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_299() {
    let a = 2136846691u32;
    let b = 2230272804u32;
    let mixed = lerp_color(a, b, 0.8011480874017738);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_300() {
    let a = 3122790501u32;
    let b = 338988898u32;
    let mixed = lerp_color(a, b, 0.6024532988302272);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_301() {
    let a = 3531928910u32;
    let b = 2342794700u32;
    let mixed = lerp_color(a, b, 0.32121142821459403);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_302() {
    let a = 343893360u32;
    let b = 2838626452u32;
    let mixed = lerp_color(a, b, 0.30649585609075247);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_303() {
    let a = 1830154607u32;
    let b = 2962517290u32;
    let mixed = lerp_color(a, b, 0.3515469837719921);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_304() {
    let a = 4287024177u32;
    let b = 4071218314u32;
    let mixed = lerp_color(a, b, 0.07504116498815927);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_305() {
    let a = 2738095498u32;
    let b = 2918046336u32;
    let mixed = lerp_color(a, b, 0.9527893962796078);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_306() {
    let a = 3355709367u32;
    let b = 149460439u32;
    let mixed = lerp_color(a, b, 0.06723336306210881);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_307() {
    let a = 1573368806u32;
    let b = 2436297208u32;
    let mixed = lerp_color(a, b, 0.6050948288547855);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_308() {
    let a = 2916549321u32;
    let b = 4075166047u32;
    let mixed = lerp_color(a, b, 0.3720133784706837);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_309() {
    let a = 3277422858u32;
    let b = 2464975279u32;
    let mixed = lerp_color(a, b, 0.5294598815362896);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_310() {
    let a = 1709543220u32;
    let b = 2789842140u32;
    let mixed = lerp_color(a, b, 0.24961165309339794);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_311() {
    let a = 487258103u32;
    let b = 3159699467u32;
    let mixed = lerp_color(a, b, 0.4990439602564668);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_312() {
    let a = 2412365931u32;
    let b = 1916728422u32;
    let mixed = lerp_color(a, b, 0.9963651121547608);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_313() {
    let a = 2109688769u32;
    let b = 526723719u32;
    let mixed = lerp_color(a, b, 0.8528262903843227);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_314() {
    let a = 1941508568u32;
    let b = 2328608265u32;
    let mixed = lerp_color(a, b, 0.8913316823538889);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_315() {
    let a = 3656572173u32;
    let b = 2738900744u32;
    let mixed = lerp_color(a, b, 0.7936963838450027);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_316() {
    let a = 2185089287u32;
    let b = 596471620u32;
    let mixed = lerp_color(a, b, 0.7903730608077492);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_317() {
    let a = 112889043u32;
    let b = 1584461407u32;
    let mixed = lerp_color(a, b, 0.8036617262885865);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_318() {
    let a = 2369305560u32;
    let b = 370292681u32;
    let mixed = lerp_color(a, b, 0.30929071752846216);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_319() {
    let a = 3087521674u32;
    let b = 2257845661u32;
    let mixed = lerp_color(a, b, 0.769164550374698);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_320() {
    let a = 316756902u32;
    let b = 4176339146u32;
    let mixed = lerp_color(a, b, 0.6423385893863813);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_321() {
    let a = 1932625737u32;
    let b = 1479679716u32;
    let mixed = lerp_color(a, b, 0.8779601516504117);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_322() {
    let a = 4150074940u32;
    let b = 657196424u32;
    let mixed = lerp_color(a, b, 0.16465707989012413);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_323() {
    let a = 3046558332u32;
    let b = 3843677566u32;
    let mixed = lerp_color(a, b, 0.8459337061558656);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_324() {
    let a = 1076341629u32;
    let b = 2365845882u32;
    let mixed = lerp_color(a, b, 0.1251702951269027);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_325() {
    let a = 2291270703u32;
    let b = 662259333u32;
    let mixed = lerp_color(a, b, 0.6587328733837543);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_326() {
    let a = 2599051823u32;
    let b = 2420721027u32;
    let mixed = lerp_color(a, b, 0.825236267326632);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_327() {
    let a = 121863227u32;
    let b = 2477213586u32;
    let mixed = lerp_color(a, b, 0.6511299774855999);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_328() {
    let a = 2744446292u32;
    let b = 4108781210u32;
    let mixed = lerp_color(a, b, 0.48294481817541945);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_329() {
    let a = 2942013255u32;
    let b = 1277468755u32;
    let mixed = lerp_color(a, b, 0.07297302550534579);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_330() {
    let a = 257324536u32;
    let b = 1888091245u32;
    let mixed = lerp_color(a, b, 0.4842511301073592);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_331() {
    let a = 876272170u32;
    let b = 2605585995u32;
    let mixed = lerp_color(a, b, 0.31258249924693304);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_332() {
    let a = 3085345100u32;
    let b = 3697010641u32;
    let mixed = lerp_color(a, b, 0.9753741279148802);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_333() {
    let a = 2412273600u32;
    let b = 1370592316u32;
    let mixed = lerp_color(a, b, 0.46647256704063644);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_334() {
    let a = 1148782098u32;
    let b = 1064803502u32;
    let mixed = lerp_color(a, b, 0.09681165256057145);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_335() {
    let a = 2643025991u32;
    let b = 1343100352u32;
    let mixed = lerp_color(a, b, 0.7631213751386285);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_336() {
    let a = 2210726347u32;
    let b = 1325171272u32;
    let mixed = lerp_color(a, b, 0.023176298216351032);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_337() {
    let a = 4059743975u32;
    let b = 2170867436u32;
    let mixed = lerp_color(a, b, 0.9666866305524754);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_338() {
    let a = 1515672889u32;
    let b = 217069388u32;
    let mixed = lerp_color(a, b, 0.4948942035251763);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_339() {
    let a = 2021155136u32;
    let b = 2305069227u32;
    let mixed = lerp_color(a, b, 0.8471723653934679);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_340() {
    let a = 1850820685u32;
    let b = 3790118526u32;
    let mixed = lerp_color(a, b, 0.7275080633593919);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_341() {
    let a = 3280739820u32;
    let b = 1571688961u32;
    let mixed = lerp_color(a, b, 0.4005816210147566);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_342() {
    let a = 836038153u32;
    let b = 2376074389u32;
    let mixed = lerp_color(a, b, 0.07353174974284182);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_343() {
    let a = 2165761020u32;
    let b = 510289448u32;
    let mixed = lerp_color(a, b, 0.975082815413784);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_344() {
    let a = 1691803583u32;
    let b = 4032753406u32;
    let mixed = lerp_color(a, b, 0.7549651722927939);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_345() {
    let a = 2186664545u32;
    let b = 2147818256u32;
    let mixed = lerp_color(a, b, 0.04530335246707473);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_346() {
    let a = 1962750929u32;
    let b = 2214080278u32;
    let mixed = lerp_color(a, b, 0.32796584763652625);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_347() {
    let a = 2633107545u32;
    let b = 697940975u32;
    let mixed = lerp_color(a, b, 0.9906157375611401);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_348() {
    let a = 2286382166u32;
    let b = 1287590685u32;
    let mixed = lerp_color(a, b, 0.8157488332438242);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_349() {
    let a = 1582084743u32;
    let b = 2893976444u32;
    let mixed = lerp_color(a, b, 0.9798980311791619);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_350() {
    let a = 2506981604u32;
    let b = 2038349447u32;
    let mixed = lerp_color(a, b, 0.9670706961720509);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_351() {
    let a = 2480920839u32;
    let b = 3098389895u32;
    let mixed = lerp_color(a, b, 0.58352327704764);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_352() {
    let a = 3612785308u32;
    let b = 2923699745u32;
    let mixed = lerp_color(a, b, 0.03157051334209937);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_353() {
    let a = 471997674u32;
    let b = 81335390u32;
    let mixed = lerp_color(a, b, 0.3136924834458552);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_354() {
    let a = 650392310u32;
    let b = 2965676060u32;
    let mixed = lerp_color(a, b, 0.41037740932270506);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_355() {
    let a = 3953607378u32;
    let b = 2844242456u32;
    let mixed = lerp_color(a, b, 0.5254771514000354);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_356() {
    let a = 743812855u32;
    let b = 2977757985u32;
    let mixed = lerp_color(a, b, 0.6100765800787515);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_357() {
    let a = 1058791632u32;
    let b = 2396963917u32;
    let mixed = lerp_color(a, b, 0.2248670379928167);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_358() {
    let a = 3027901531u32;
    let b = 1361679629u32;
    let mixed = lerp_color(a, b, 0.3488031742013066);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_359() {
    let a = 1174491176u32;
    let b = 4209757465u32;
    let mixed = lerp_color(a, b, 0.8183774601305623);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_360() {
    let a = 3455798713u32;
    let b = 1247484671u32;
    let mixed = lerp_color(a, b, 0.2876303416141399);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_361() {
    let a = 3067213499u32;
    let b = 2057629778u32;
    let mixed = lerp_color(a, b, 0.20206800720059648);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_362() {
    let a = 2313174562u32;
    let b = 2990032969u32;
    let mixed = lerp_color(a, b, 0.13727295480092294);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_363() {
    let a = 2520417815u32;
    let b = 1041349374u32;
    let mixed = lerp_color(a, b, 0.669833964893104);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_364() {
    let a = 2280805846u32;
    let b = 2739951076u32;
    let mixed = lerp_color(a, b, 0.05249110683946279);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_365() {
    let a = 1775115854u32;
    let b = 3081029401u32;
    let mixed = lerp_color(a, b, 0.1005449047773479);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_366() {
    let a = 3310415016u32;
    let b = 3990452762u32;
    let mixed = lerp_color(a, b, 0.40690745154688346);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_367() {
    let a = 3772697661u32;
    let b = 4139979288u32;
    let mixed = lerp_color(a, b, 0.3211677021191667);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_368() {
    let a = 2774110439u32;
    let b = 2465883999u32;
    let mixed = lerp_color(a, b, 0.5351522768936047);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_369() {
    let a = 4022964382u32;
    let b = 751897503u32;
    let mixed = lerp_color(a, b, 0.8822449731648332);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_370() {
    let a = 3949801453u32;
    let b = 2127657643u32;
    let mixed = lerp_color(a, b, 0.9366087447777628);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_371() {
    let a = 3977310212u32;
    let b = 3765583254u32;
    let mixed = lerp_color(a, b, 0.009267168480099786);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_372() {
    let a = 4221926600u32;
    let b = 1222182982u32;
    let mixed = lerp_color(a, b, 0.9890994700887233);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_373() {
    let a = 4031086659u32;
    let b = 2010133918u32;
    let mixed = lerp_color(a, b, 0.19281139827380978);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_374() {
    let a = 483814153u32;
    let b = 799718923u32;
    let mixed = lerp_color(a, b, 0.736617895492257);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_375() {
    let a = 3396321272u32;
    let b = 3252504650u32;
    let mixed = lerp_color(a, b, 0.17549491383846472);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_376() {
    let a = 3852769339u32;
    let b = 3551894263u32;
    let mixed = lerp_color(a, b, 0.5152806589597959);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_377() {
    let a = 372535899u32;
    let b = 2874432021u32;
    let mixed = lerp_color(a, b, 0.18478120104733997);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_378() {
    let a = 603923411u32;
    let b = 1065354117u32;
    let mixed = lerp_color(a, b, 0.26078527706544385);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_379() {
    let a = 1011556076u32;
    let b = 3237360169u32;
    let mixed = lerp_color(a, b, 0.9540348226549126);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_380() {
    let a = 49116110u32;
    let b = 2807548688u32;
    let mixed = lerp_color(a, b, 0.6927685904227389);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_381() {
    let a = 507771858u32;
    let b = 1317723211u32;
    let mixed = lerp_color(a, b, 0.40541661296839726);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_382() {
    let a = 1267176863u32;
    let b = 2639796200u32;
    let mixed = lerp_color(a, b, 0.21912860093534392);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_383() {
    let a = 573673552u32;
    let b = 657926994u32;
    let mixed = lerp_color(a, b, 0.7477348371508565);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_384() {
    let a = 2601628976u32;
    let b = 3022652502u32;
    let mixed = lerp_color(a, b, 0.07810272214744018);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_385() {
    let a = 2423086220u32;
    let b = 2171050399u32;
    let mixed = lerp_color(a, b, 0.5727016742278647);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_386() {
    let a = 643611097u32;
    let b = 2234849897u32;
    let mixed = lerp_color(a, b, 0.11624002218466423);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_387() {
    let a = 2504600194u32;
    let b = 2192045446u32;
    let mixed = lerp_color(a, b, 0.8086920831772372);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_388() {
    let a = 1947476917u32;
    let b = 2204382691u32;
    let mixed = lerp_color(a, b, 0.45679847571187604);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_389() {
    let a = 3465675062u32;
    let b = 3106464319u32;
    let mixed = lerp_color(a, b, 0.3959487099532575);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_390() {
    let a = 3506639908u32;
    let b = 3203205881u32;
    let mixed = lerp_color(a, b, 0.5783112650590354);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_391() {
    let a = 194518221u32;
    let b = 4269728610u32;
    let mixed = lerp_color(a, b, 0.9345827988849464);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_392() {
    let a = 4010535503u32;
    let b = 136300252u32;
    let mixed = lerp_color(a, b, 0.40886693581924827);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_393() {
    let a = 3302709858u32;
    let b = 1805440796u32;
    let mixed = lerp_color(a, b, 0.9928565985808789);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_394() {
    let a = 1642737456u32;
    let b = 3894535958u32;
    let mixed = lerp_color(a, b, 0.3756455338019876);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_395() {
    let a = 2316277000u32;
    let b = 1493660313u32;
    let mixed = lerp_color(a, b, 0.17847362900411168);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_396() {
    let a = 2307507627u32;
    let b = 2271361431u32;
    let mixed = lerp_color(a, b, 0.7278581409061281);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_397() {
    let a = 1281459294u32;
    let b = 2338374929u32;
    let mixed = lerp_color(a, b, 0.5319336084967587);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_398() {
    let a = 3536306171u32;
    let b = 1063056115u32;
    let mixed = lerp_color(a, b, 0.34615973498762675);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_399() {
    let a = 1183906581u32;
    let b = 484664056u32;
    let mixed = lerp_color(a, b, 0.8094781835391944);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_400() {
    let a = 67198189u32;
    let b = 885113834u32;
    let mixed = lerp_color(a, b, 0.10089671309250703);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_401() {
    let a = 144208994u32;
    let b = 209063208u32;
    let mixed = lerp_color(a, b, 0.7405410784798616);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_402() {
    let a = 1727716512u32;
    let b = 242425303u32;
    let mixed = lerp_color(a, b, 0.5038958489409345);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_403() {
    let a = 1242377075u32;
    let b = 1377246195u32;
    let mixed = lerp_color(a, b, 0.30176443514420326);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_404() {
    let a = 949371357u32;
    let b = 1290641764u32;
    let mixed = lerp_color(a, b, 0.060957637106762164);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_405() {
    let a = 3915196257u32;
    let b = 2128675098u32;
    let mixed = lerp_color(a, b, 0.9722902353436859);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_406() {
    let a = 2883394191u32;
    let b = 1788100692u32;
    let mixed = lerp_color(a, b, 0.1492176078251637);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_407() {
    let a = 1616884203u32;
    let b = 2033747850u32;
    let mixed = lerp_color(a, b, 0.8493409322600405);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_408() {
    let a = 3039019230u32;
    let b = 3460782270u32;
    let mixed = lerp_color(a, b, 0.9147411738159055);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_409() {
    let a = 2415429277u32;
    let b = 4156610039u32;
    let mixed = lerp_color(a, b, 0.5572867581992731);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_410() {
    let a = 575923974u32;
    let b = 1043069385u32;
    let mixed = lerp_color(a, b, 0.2033367330600544);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_411() {
    let a = 2777580509u32;
    let b = 3960930968u32;
    let mixed = lerp_color(a, b, 0.8471333859196118);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_412() {
    let a = 818112342u32;
    let b = 1153033730u32;
    let mixed = lerp_color(a, b, 0.6736719206345785);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_413() {
    let a = 2589530484u32;
    let b = 3752171298u32;
    let mixed = lerp_color(a, b, 0.18816329393275533);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_414() {
    let a = 2400244542u32;
    let b = 2058982440u32;
    let mixed = lerp_color(a, b, 0.8694738515245379);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_415() {
    let a = 1430070821u32;
    let b = 65857791u32;
    let mixed = lerp_color(a, b, 0.9371597632022477);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_416() {
    let a = 878377268u32;
    let b = 3930438209u32;
    let mixed = lerp_color(a, b, 0.5520792925478145);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_417() {
    let a = 3330806782u32;
    let b = 1634929736u32;
    let mixed = lerp_color(a, b, 0.533650127416263);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_418() {
    let a = 1543008060u32;
    let b = 1123398645u32;
    let mixed = lerp_color(a, b, 0.5128165400237735);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_419() {
    let a = 2135789708u32;
    let b = 3606617978u32;
    let mixed = lerp_color(a, b, 0.9143304988974891);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_420() {
    let a = 1592165525u32;
    let b = 1777816561u32;
    let mixed = lerp_color(a, b, 0.5625247274643543);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_421() {
    let a = 626733282u32;
    let b = 1793484162u32;
    let mixed = lerp_color(a, b, 0.15241141018414328);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_422() {
    let a = 1416760621u32;
    let b = 3579265601u32;
    let mixed = lerp_color(a, b, 0.4993014823693225);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_423() {
    let a = 2941393812u32;
    let b = 3528710502u32;
    let mixed = lerp_color(a, b, 0.9665082672503437);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_424() {
    let a = 2107091983u32;
    let b = 3414393842u32;
    let mixed = lerp_color(a, b, 0.16926571086018172);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_425() {
    let a = 2097302637u32;
    let b = 3636537575u32;
    let mixed = lerp_color(a, b, 0.9451881112008982);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_426() {
    let a = 2869963931u32;
    let b = 3282810353u32;
    let mixed = lerp_color(a, b, 0.4123922224155927);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_427() {
    let a = 993998848u32;
    let b = 3037270171u32;
    let mixed = lerp_color(a, b, 0.009141461690661767);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_428() {
    let a = 2172106337u32;
    let b = 1602884797u32;
    let mixed = lerp_color(a, b, 0.617835235876803);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_429() {
    let a = 2095318649u32;
    let b = 2369291047u32;
    let mixed = lerp_color(a, b, 0.011850968127892436);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_430() {
    let a = 4198241832u32;
    let b = 2894949501u32;
    let mixed = lerp_color(a, b, 0.8061676989474289);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_431() {
    let a = 3907446848u32;
    let b = 639509845u32;
    let mixed = lerp_color(a, b, 0.1919320569916132);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_432() {
    let a = 2261111254u32;
    let b = 3501319147u32;
    let mixed = lerp_color(a, b, 0.2673247366766358);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_433() {
    let a = 1704657157u32;
    let b = 1743874444u32;
    let mixed = lerp_color(a, b, 0.5650021824479691);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_434() {
    let a = 970049535u32;
    let b = 3641561499u32;
    let mixed = lerp_color(a, b, 0.6537357195591531);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_435() {
    let a = 3262396395u32;
    let b = 401581601u32;
    let mixed = lerp_color(a, b, 0.3792640222398159);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_436() {
    let a = 2373834610u32;
    let b = 736086849u32;
    let mixed = lerp_color(a, b, 0.499858393112792);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_437() {
    let a = 3368870594u32;
    let b = 182758417u32;
    let mixed = lerp_color(a, b, 0.21141705588454718);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_438() {
    let a = 2042258186u32;
    let b = 3975356499u32;
    let mixed = lerp_color(a, b, 0.8993116508650086);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_439() {
    let a = 141312095u32;
    let b = 1350701477u32;
    let mixed = lerp_color(a, b, 0.9614691898760058);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_440() {
    let a = 2521300895u32;
    let b = 330444012u32;
    let mixed = lerp_color(a, b, 0.16245025071470587);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_441() {
    let a = 1424768819u32;
    let b = 3110258855u32;
    let mixed = lerp_color(a, b, 0.5007928516377251);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_442() {
    let a = 4184686840u32;
    let b = 230624431u32;
    let mixed = lerp_color(a, b, 0.43708825284349917);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_443() {
    let a = 3602080228u32;
    let b = 3322393065u32;
    let mixed = lerp_color(a, b, 0.029625658945165112);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_444() {
    let a = 4263123881u32;
    let b = 2107125807u32;
    let mixed = lerp_color(a, b, 0.3558111977058479);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_445() {
    let a = 4042177742u32;
    let b = 1854772804u32;
    let mixed = lerp_color(a, b, 0.6796948580881589);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_446() {
    let a = 2837564236u32;
    let b = 2656935034u32;
    let mixed = lerp_color(a, b, 0.7980551738027466);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_447() {
    let a = 3062777850u32;
    let b = 352350576u32;
    let mixed = lerp_color(a, b, 0.15422096386551842);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_448() {
    let a = 2722583581u32;
    let b = 3176795294u32;
    let mixed = lerp_color(a, b, 0.31667822868153617);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_449() {
    let a = 457632732u32;
    let b = 1323998648u32;
    let mixed = lerp_color(a, b, 0.3599174973468966);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_450() {
    let a = 1158638062u32;
    let b = 569113257u32;
    let mixed = lerp_color(a, b, 0.18739178352787722);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_451() {
    let a = 1752536389u32;
    let b = 112794026u32;
    let mixed = lerp_color(a, b, 0.35391428734525887);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_452() {
    let a = 1654584280u32;
    let b = 1253474844u32;
    let mixed = lerp_color(a, b, 0.3877995593783937);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_453() {
    let a = 4201221330u32;
    let b = 1635231601u32;
    let mixed = lerp_color(a, b, 0.13884005895941676);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_454() {
    let a = 1293348937u32;
    let b = 2117951204u32;
    let mixed = lerp_color(a, b, 0.0632671502769544);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_455() {
    let a = 1866920369u32;
    let b = 1808620775u32;
    let mixed = lerp_color(a, b, 0.4842313139339285);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_456() {
    let a = 330374745u32;
    let b = 2684499242u32;
    let mixed = lerp_color(a, b, 0.5938063980390786);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_457() {
    let a = 839873216u32;
    let b = 459442845u32;
    let mixed = lerp_color(a, b, 0.30465799575125696);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_458() {
    let a = 4075165736u32;
    let b = 2663705160u32;
    let mixed = lerp_color(a, b, 0.8040764619573825);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_459() {
    let a = 1415370893u32;
    let b = 1437681124u32;
    let mixed = lerp_color(a, b, 0.8154754700030031);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_460() {
    let a = 584650163u32;
    let b = 862650571u32;
    let mixed = lerp_color(a, b, 0.31418328119544137);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_461() {
    let a = 4142816475u32;
    let b = 4160643151u32;
    let mixed = lerp_color(a, b, 0.2914481515800532);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_462() {
    let a = 1041204430u32;
    let b = 1615145225u32;
    let mixed = lerp_color(a, b, 0.8164945154329131);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_463() {
    let a = 1687643539u32;
    let b = 2421719519u32;
    let mixed = lerp_color(a, b, 0.5922270342503855);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_464() {
    let a = 2343459102u32;
    let b = 2362657890u32;
    let mixed = lerp_color(a, b, 0.953004611486296);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_465() {
    let a = 3042413312u32;
    let b = 2975704877u32;
    let mixed = lerp_color(a, b, 0.8189655680044585);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_466() {
    let a = 2144490990u32;
    let b = 2720157590u32;
    let mixed = lerp_color(a, b, 0.24202116767079884);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_467() {
    let a = 2828935922u32;
    let b = 3071916904u32;
    let mixed = lerp_color(a, b, 0.7890767632200629);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_468() {
    let a = 317677825u32;
    let b = 2970866955u32;
    let mixed = lerp_color(a, b, 0.5436452033874777);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_469() {
    let a = 364994639u32;
    let b = 3302632494u32;
    let mixed = lerp_color(a, b, 0.6576016445807656);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_470() {
    let a = 1524751277u32;
    let b = 3232747923u32;
    let mixed = lerp_color(a, b, 0.9657167777138282);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_471() {
    let a = 1848792488u32;
    let b = 45302356u32;
    let mixed = lerp_color(a, b, 0.25873837040365544);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_472() {
    let a = 2470617247u32;
    let b = 1914604319u32;
    let mixed = lerp_color(a, b, 0.39113416867750284);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_473() {
    let a = 2149484176u32;
    let b = 105495798u32;
    let mixed = lerp_color(a, b, 0.10454935800606169);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_474() {
    let a = 4130589741u32;
    let b = 608490241u32;
    let mixed = lerp_color(a, b, 0.31189034389754144);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_475() {
    let a = 2074151376u32;
    let b = 2045102506u32;
    let mixed = lerp_color(a, b, 0.4381659382730271);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_476() {
    let a = 2992575455u32;
    let b = 1369705770u32;
    let mixed = lerp_color(a, b, 0.3002640831819403);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_477() {
    let a = 494287462u32;
    let b = 3647200370u32;
    let mixed = lerp_color(a, b, 0.6479699172777137);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_478() {
    let a = 687777633u32;
    let b = 2404532947u32;
    let mixed = lerp_color(a, b, 0.9584626217339497);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_479() {
    let a = 792214339u32;
    let b = 1856003347u32;
    let mixed = lerp_color(a, b, 0.02919227434239058);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_480() {
    let a = 847501988u32;
    let b = 2543493201u32;
    let mixed = lerp_color(a, b, 0.3888357803557071);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_481() {
    let a = 3026816435u32;
    let b = 883837629u32;
    let mixed = lerp_color(a, b, 0.7523254953604916);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_482() {
    let a = 802986386u32;
    let b = 1400094541u32;
    let mixed = lerp_color(a, b, 0.45755042220618547);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_483() {
    let a = 3704995758u32;
    let b = 2744950470u32;
    let mixed = lerp_color(a, b, 0.5969708292829935);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_484() {
    let a = 2625549685u32;
    let b = 2521166052u32;
    let mixed = lerp_color(a, b, 0.3479246374367544);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_485() {
    let a = 3631471321u32;
    let b = 2651552513u32;
    let mixed = lerp_color(a, b, 0.8137382542609338);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_486() {
    let a = 575301286u32;
    let b = 506211965u32;
    let mixed = lerp_color(a, b, 0.3053800025354989);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_487() {
    let a = 786170238u32;
    let b = 2978287288u32;
    let mixed = lerp_color(a, b, 0.5108248694871609);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_488() {
    let a = 1648021756u32;
    let b = 797806061u32;
    let mixed = lerp_color(a, b, 0.6355016420586352);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_489() {
    let a = 4294535887u32;
    let b = 2383331379u32;
    let mixed = lerp_color(a, b, 0.48964202619220887);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_490() {
    let a = 602569046u32;
    let b = 41160563u32;
    let mixed = lerp_color(a, b, 0.1365347146624959);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_491() {
    let a = 3501325792u32;
    let b = 2125879326u32;
    let mixed = lerp_color(a, b, 0.6846966705599865);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_492() {
    let a = 3607307823u32;
    let b = 2098948446u32;
    let mixed = lerp_color(a, b, 0.08267062578646689);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_493() {
    let a = 3268713302u32;
    let b = 1254516608u32;
    let mixed = lerp_color(a, b, 0.274852918273534);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_494() {
    let a = 2309011435u32;
    let b = 3289599426u32;
    let mixed = lerp_color(a, b, 0.5497261845380513);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_495() {
    let a = 490513828u32;
    let b = 3087996613u32;
    let mixed = lerp_color(a, b, 0.5463532747219646);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_496() {
    let a = 4251054395u32;
    let b = 3227004325u32;
    let mixed = lerp_color(a, b, 0.29770893510289365);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_497() {
    let a = 4292015249u32;
    let b = 1931585714u32;
    let mixed = lerp_color(a, b, 0.3485769768223138);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_498() {
    let a = 3507822591u32;
    let b = 4269015757u32;
    let mixed = lerp_color(a, b, 0.7756316498807736);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_499() {
    let a = 1017675569u32;
    let b = 2717729159u32;
    let mixed = lerp_color(a, b, 0.1659816176902592);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_500() {
    let a = 2313993297u32;
    let b = 3023887882u32;
    let mixed = lerp_color(a, b, 0.2893332434649436);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_501() {
    let a = 408988968u32;
    let b = 3374517348u32;
    let mixed = lerp_color(a, b, 0.9187687118298253);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_502() {
    let a = 4262695885u32;
    let b = 3719780110u32;
    let mixed = lerp_color(a, b, 0.24967724193813978);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_503() {
    let a = 3055417606u32;
    let b = 3558302256u32;
    let mixed = lerp_color(a, b, 0.7614735874798569);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_504() {
    let a = 2904405303u32;
    let b = 2102209245u32;
    let mixed = lerp_color(a, b, 0.5774255293041615);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_505() {
    let a = 1779083221u32;
    let b = 1941289685u32;
    let mixed = lerp_color(a, b, 0.6336277633502977);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_506() {
    let a = 399839065u32;
    let b = 1585148616u32;
    let mixed = lerp_color(a, b, 0.9502540788653826);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_507() {
    let a = 3147025728u32;
    let b = 2295335613u32;
    let mixed = lerp_color(a, b, 0.21782993501520587);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_508() {
    let a = 909895115u32;
    let b = 1153356934u32;
    let mixed = lerp_color(a, b, 0.828343617048808);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_509() {
    let a = 2482206102u32;
    let b = 207916194u32;
    let mixed = lerp_color(a, b, 0.09957474191620586);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_510() {
    let a = 1973888646u32;
    let b = 3683585586u32;
    let mixed = lerp_color(a, b, 0.4412859488764266);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_511() {
    let a = 4114715114u32;
    let b = 2791716713u32;
    let mixed = lerp_color(a, b, 0.15897746290581938);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_512() {
    let a = 1176904638u32;
    let b = 2811433912u32;
    let mixed = lerp_color(a, b, 0.25038927854910886);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_513() {
    let a = 710924824u32;
    let b = 1005640129u32;
    let mixed = lerp_color(a, b, 0.655485228383535);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_514() {
    let a = 3022360089u32;
    let b = 4665657u32;
    let mixed = lerp_color(a, b, 0.4768067082609141);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_515() {
    let a = 2920503582u32;
    let b = 39887139u32;
    let mixed = lerp_color(a, b, 0.6955971072880487);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_516() {
    let a = 3509456565u32;
    let b = 567687951u32;
    let mixed = lerp_color(a, b, 0.0708283054005121);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_517() {
    let a = 1645272822u32;
    let b = 439921366u32;
    let mixed = lerp_color(a, b, 0.3133514774409062);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_518() {
    let a = 3783818927u32;
    let b = 588965831u32;
    let mixed = lerp_color(a, b, 0.7734604836506241);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_519() {
    let a = 613549255u32;
    let b = 2791815554u32;
    let mixed = lerp_color(a, b, 0.44009942077985187);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_520() {
    let a = 3102821948u32;
    let b = 2948779260u32;
    let mixed = lerp_color(a, b, 0.85996252460215);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_521() {
    let a = 431494396u32;
    let b = 3231729466u32;
    let mixed = lerp_color(a, b, 0.5895739177615131);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_522() {
    let a = 1649404491u32;
    let b = 4137121697u32;
    let mixed = lerp_color(a, b, 0.31450366818216935);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_523() {
    let a = 600566083u32;
    let b = 361845490u32;
    let mixed = lerp_color(a, b, 0.5533966317847301);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_524() {
    let a = 2609592494u32;
    let b = 2965572185u32;
    let mixed = lerp_color(a, b, 0.847892104439959);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_525() {
    let a = 1295574037u32;
    let b = 2188382776u32;
    let mixed = lerp_color(a, b, 0.7478436409812496);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_526() {
    let a = 4100282913u32;
    let b = 2125526570u32;
    let mixed = lerp_color(a, b, 0.11274366260380853);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_527() {
    let a = 2550908958u32;
    let b = 4199176431u32;
    let mixed = lerp_color(a, b, 0.9868825328431889);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_528() {
    let a = 4011174770u32;
    let b = 566862173u32;
    let mixed = lerp_color(a, b, 0.8608140039367475);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_529() {
    let a = 2441175185u32;
    let b = 2933213766u32;
    let mixed = lerp_color(a, b, 0.7627259378955857);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_530() {
    let a = 3308701294u32;
    let b = 290050198u32;
    let mixed = lerp_color(a, b, 0.2621852771620671);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_531() {
    let a = 3389974724u32;
    let b = 2175875968u32;
    let mixed = lerp_color(a, b, 0.628570696060576);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_532() {
    let a = 1784266819u32;
    let b = 3014253738u32;
    let mixed = lerp_color(a, b, 0.08242781192464588);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_533() {
    let a = 2645901955u32;
    let b = 1191714875u32;
    let mixed = lerp_color(a, b, 0.3099068856166419);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_534() {
    let a = 3470591645u32;
    let b = 2303778262u32;
    let mixed = lerp_color(a, b, 0.3907315029683497);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_535() {
    let a = 283962143u32;
    let b = 3000790068u32;
    let mixed = lerp_color(a, b, 0.7299583774315415);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_536() {
    let a = 3635552887u32;
    let b = 248704157u32;
    let mixed = lerp_color(a, b, 0.08621279839148932);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_537() {
    let a = 1866092821u32;
    let b = 2614915281u32;
    let mixed = lerp_color(a, b, 0.3092900638735262);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_538() {
    let a = 3181102664u32;
    let b = 513003815u32;
    let mixed = lerp_color(a, b, 0.7079006071180983);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_539() {
    let a = 3012917912u32;
    let b = 703655804u32;
    let mixed = lerp_color(a, b, 0.9530162017546976);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_540() {
    let a = 3095664338u32;
    let b = 717100421u32;
    let mixed = lerp_color(a, b, 0.12693060748112484);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_541() {
    let a = 3807122420u32;
    let b = 126084156u32;
    let mixed = lerp_color(a, b, 0.8071078466573698);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_542() {
    let a = 274328104u32;
    let b = 331013265u32;
    let mixed = lerp_color(a, b, 0.4551977776794275);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_543() {
    let a = 1546720356u32;
    let b = 2434757387u32;
    let mixed = lerp_color(a, b, 0.3676877778568117);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_544() {
    let a = 3104309491u32;
    let b = 2185386258u32;
    let mixed = lerp_color(a, b, 0.04403790726280954);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_545() {
    let a = 3706249669u32;
    let b = 1050340486u32;
    let mixed = lerp_color(a, b, 0.47176458957773815);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_546() {
    let a = 644608746u32;
    let b = 3682870880u32;
    let mixed = lerp_color(a, b, 0.5528647884958645);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_547() {
    let a = 1801177461u32;
    let b = 1382129132u32;
    let mixed = lerp_color(a, b, 0.41625659850131536);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_548() {
    let a = 3093613064u32;
    let b = 1601198885u32;
    let mixed = lerp_color(a, b, 0.5020409425595828);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_549() {
    let a = 3873807154u32;
    let b = 770278136u32;
    let mixed = lerp_color(a, b, 0.8043380194587567);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_550() {
    let a = 4215140451u32;
    let b = 4097739848u32;
    let mixed = lerp_color(a, b, 0.0689264377727451);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_551() {
    let a = 3628588115u32;
    let b = 1405746777u32;
    let mixed = lerp_color(a, b, 0.5530913953240676);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_552() {
    let a = 34227351u32;
    let b = 861876057u32;
    let mixed = lerp_color(a, b, 0.5638067408241869);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_553() {
    let a = 2674551397u32;
    let b = 1992549954u32;
    let mixed = lerp_color(a, b, 0.5916909349848162);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_554() {
    let a = 1052811909u32;
    let b = 1761091683u32;
    let mixed = lerp_color(a, b, 0.23299774185974298);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}
