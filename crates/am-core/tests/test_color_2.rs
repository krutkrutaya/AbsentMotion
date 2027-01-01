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
fn color_mix_fuchsia_yellow_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_yellow_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_yellow_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_yellow_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_yellow_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_cyan_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_cyan_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_cyan_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_cyan_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_cyan_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_magenta_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_magenta_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_magenta_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_magenta_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_magenta_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_gray_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_gray_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_gray_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_gray_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_gray_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_silver_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_silver_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_silver_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_silver_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_silver_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_maroon_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_maroon_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_maroon_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_maroon_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_maroon_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_olive_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_olive_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_olive_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_olive_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_olive_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_lime_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_lime_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_lime_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_lime_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_lime_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_aqua_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_aqua_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_aqua_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_aqua_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_aqua_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_teal_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_teal_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_teal_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_teal_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_teal_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_navy_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_navy_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_navy_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_navy_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_navy_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_purple_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_purple_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_purple_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_purple_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_purple_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_fuchsia_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_fuchsia_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_fuchsia_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_fuchsia_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_fuchsia_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_orange_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_orange_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_orange_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_orange_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_orange_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_coral_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_coral_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_coral_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_coral_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_coral_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_brown_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_brown_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_brown_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_brown_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_brown_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_gold_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_gold_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_gold_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_gold_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_gold_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_pink_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_pink_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_pink_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_pink_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_pink_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_indigo_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_indigo_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_indigo_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_indigo_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_indigo_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_violet_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_violet_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_violet_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_violet_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_violet_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_tan_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_tan_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_tan_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_tan_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_tan_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_salmon_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_salmon_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_salmon_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_salmon_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_salmon_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_khaki_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_khaki_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_khaki_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_khaki_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_khaki_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_plum_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_plum_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_plum_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_plum_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_plum_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_orchid_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_orchid_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_orchid_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_orchid_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_orchid_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_crimson_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_crimson_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_crimson_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_crimson_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_crimson_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_darkblue_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_darkblue_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_darkblue_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_darkblue_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_darkblue_t100() {
    let a = 4294902015u32;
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
fn color_mix_orange_transparent_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_transparent_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_transparent_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_transparent_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_transparent_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_black_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_black_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_black_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_black_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_black_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_white_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_white_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_white_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_white_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_white_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_red_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_red_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_red_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_red_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_red_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_green_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_green_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_green_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_green_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_green_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_blue_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_blue_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_blue_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_blue_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_blue_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_yellow_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_yellow_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_yellow_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_yellow_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_yellow_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_cyan_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_cyan_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_cyan_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_cyan_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_cyan_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_magenta_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_magenta_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_magenta_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_magenta_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_magenta_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_gray_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_gray_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_gray_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_gray_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_gray_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_silver_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_silver_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_silver_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_silver_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_silver_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_maroon_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_maroon_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_maroon_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_maroon_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_maroon_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_olive_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_olive_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_olive_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_olive_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_olive_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_lime_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_lime_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_lime_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_lime_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_lime_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_aqua_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_aqua_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_aqua_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_aqua_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_aqua_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_teal_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_teal_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_teal_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_teal_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_teal_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_navy_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_navy_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_navy_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_navy_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_navy_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_purple_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_purple_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_purple_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_purple_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_purple_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_fuchsia_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_fuchsia_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_fuchsia_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_fuchsia_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_fuchsia_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_orange_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_orange_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_orange_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_orange_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_orange_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_coral_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_coral_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_coral_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_coral_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_coral_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_brown_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_brown_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_brown_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_brown_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_brown_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_gold_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_gold_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_gold_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_gold_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_gold_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_pink_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_pink_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_pink_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_pink_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_pink_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_indigo_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_indigo_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_indigo_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_indigo_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_indigo_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_violet_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_violet_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_violet_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_violet_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_violet_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_tan_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_tan_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_tan_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_tan_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_tan_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_salmon_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_salmon_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_salmon_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_salmon_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_salmon_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_khaki_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_khaki_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_khaki_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_khaki_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_khaki_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_plum_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_plum_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_plum_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_plum_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_plum_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_orchid_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_orchid_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_orchid_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_orchid_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_orchid_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_crimson_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_crimson_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_crimson_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_crimson_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_crimson_t100() {
    let a = 4294944000u32;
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
fn color_mix_orange_darkblue_t00() {
    let a = 4294944000u32;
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
fn color_mix_orange_darkblue_t25() {
    let a = 4294944000u32;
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
fn color_mix_orange_darkblue_t50() {
    let a = 4294944000u32;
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
fn color_mix_orange_darkblue_t75() {
    let a = 4294944000u32;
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
fn color_mix_orange_darkblue_t100() {
    let a = 4294944000u32;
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
fn color_mix_coral_transparent_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_transparent_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_transparent_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_transparent_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_transparent_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_black_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_black_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_black_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_black_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_black_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_white_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_white_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_white_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_white_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_white_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_red_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_red_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_red_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_red_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_red_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_green_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_green_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_green_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_green_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_green_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_blue_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_blue_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_blue_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_blue_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_blue_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_yellow_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_yellow_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_yellow_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_yellow_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_yellow_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_cyan_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_cyan_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_cyan_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_cyan_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_cyan_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_magenta_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_magenta_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_magenta_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_magenta_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_magenta_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_gray_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_gray_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_gray_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_gray_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_gray_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_silver_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_silver_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_silver_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_silver_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_silver_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_maroon_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_maroon_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_maroon_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_maroon_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_maroon_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_olive_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_olive_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_olive_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_olive_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_olive_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_lime_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_lime_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_lime_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_lime_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_lime_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_aqua_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_aqua_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_aqua_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_aqua_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_aqua_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_teal_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_teal_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_teal_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_teal_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_teal_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_navy_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_navy_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_navy_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_navy_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_navy_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_purple_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_purple_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_purple_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_purple_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_purple_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_fuchsia_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_fuchsia_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_fuchsia_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_fuchsia_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_fuchsia_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_orange_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_orange_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_orange_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_orange_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_orange_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_coral_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_coral_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_coral_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_coral_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_coral_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_brown_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_brown_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_brown_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_brown_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_brown_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_gold_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_gold_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_gold_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_gold_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_gold_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_pink_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_pink_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_pink_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_pink_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_pink_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_indigo_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_indigo_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_indigo_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_indigo_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_indigo_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_violet_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_violet_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_violet_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_violet_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_violet_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_tan_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_tan_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_tan_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_tan_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_tan_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_salmon_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_salmon_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_salmon_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_salmon_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_salmon_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_khaki_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_khaki_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_khaki_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_khaki_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_khaki_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_plum_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_plum_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_plum_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_plum_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_plum_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_orchid_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_orchid_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_orchid_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_orchid_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_orchid_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_crimson_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_crimson_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_crimson_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_crimson_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_crimson_t100() {
    let a = 4294934352u32;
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
fn color_mix_coral_darkblue_t00() {
    let a = 4294934352u32;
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
fn color_mix_coral_darkblue_t25() {
    let a = 4294934352u32;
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
fn color_mix_coral_darkblue_t50() {
    let a = 4294934352u32;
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
fn color_mix_coral_darkblue_t75() {
    let a = 4294934352u32;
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
fn color_mix_coral_darkblue_t100() {
    let a = 4294934352u32;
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
fn color_mix_brown_transparent_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_transparent_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_transparent_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_transparent_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_transparent_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_black_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_black_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_black_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_black_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_black_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_white_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_white_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_white_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_white_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_white_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_red_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_red_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_red_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_red_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_red_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_green_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_green_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_green_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_green_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_green_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_blue_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_blue_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_blue_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_blue_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_blue_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_yellow_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_yellow_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_yellow_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_yellow_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_yellow_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_cyan_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_cyan_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_cyan_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_cyan_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_cyan_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_magenta_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_magenta_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_magenta_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_magenta_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_magenta_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_gray_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_gray_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_gray_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_gray_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_gray_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_silver_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_silver_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_silver_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_silver_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_silver_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_maroon_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_maroon_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_maroon_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_maroon_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_maroon_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_olive_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_olive_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_olive_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_olive_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_olive_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_lime_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_lime_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_lime_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_lime_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_lime_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_aqua_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_aqua_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_aqua_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_aqua_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_aqua_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_teal_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_teal_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_teal_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_teal_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_teal_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_navy_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_navy_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_navy_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_navy_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_navy_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_purple_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_purple_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_purple_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_purple_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_purple_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_fuchsia_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_fuchsia_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_fuchsia_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_fuchsia_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_fuchsia_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_orange_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_orange_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_orange_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_orange_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_orange_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_coral_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_coral_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_coral_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_coral_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_coral_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_brown_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_brown_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_brown_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_brown_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_brown_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_gold_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_gold_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_gold_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_gold_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_gold_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_pink_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_pink_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_pink_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_pink_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_pink_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_indigo_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_indigo_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_indigo_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_indigo_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_indigo_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_violet_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_violet_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_violet_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_violet_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_violet_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_tan_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_tan_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_tan_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_tan_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_tan_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_salmon_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_salmon_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_salmon_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_salmon_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_salmon_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_khaki_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_khaki_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_khaki_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_khaki_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_khaki_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_plum_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_plum_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_plum_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_plum_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_plum_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_orchid_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_orchid_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_orchid_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_orchid_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_orchid_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_crimson_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_crimson_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_crimson_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_crimson_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_crimson_t100() {
    let a = 4289014314u32;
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
fn color_mix_brown_darkblue_t00() {
    let a = 4289014314u32;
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
fn color_mix_brown_darkblue_t25() {
    let a = 4289014314u32;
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
fn color_mix_brown_darkblue_t50() {
    let a = 4289014314u32;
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
fn color_mix_brown_darkblue_t75() {
    let a = 4289014314u32;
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
fn color_mix_brown_darkblue_t100() {
    let a = 4289014314u32;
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
fn color_mix_gold_transparent_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_transparent_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_transparent_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_transparent_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_transparent_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_black_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_black_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_black_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_black_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_black_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_white_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_white_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_white_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_white_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_white_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_red_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_red_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_red_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_red_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_red_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_green_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_green_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_green_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_green_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_green_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_blue_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_blue_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_blue_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_blue_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_blue_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_yellow_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_yellow_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_yellow_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_yellow_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_yellow_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_cyan_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_cyan_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_cyan_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_cyan_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_cyan_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_magenta_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_magenta_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_magenta_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_magenta_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_magenta_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_gray_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_gray_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_gray_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_gray_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_gray_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_silver_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_silver_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_silver_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_silver_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_silver_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_maroon_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_maroon_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_maroon_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_maroon_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_maroon_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_olive_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_olive_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_olive_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_olive_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_olive_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_lime_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_lime_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_lime_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_lime_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_lime_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_aqua_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_aqua_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_aqua_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_aqua_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_aqua_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_teal_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_teal_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_teal_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_teal_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_teal_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_navy_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_navy_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_navy_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_navy_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_navy_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_purple_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_purple_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_purple_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_purple_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_purple_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_fuchsia_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_fuchsia_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_fuchsia_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_fuchsia_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_fuchsia_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_orange_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_orange_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_orange_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_orange_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_orange_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_coral_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_coral_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_coral_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_coral_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_coral_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_brown_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_brown_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_brown_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_brown_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_brown_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_gold_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_gold_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_gold_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_gold_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_gold_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_pink_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_pink_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_pink_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_pink_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_pink_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_indigo_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_indigo_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_indigo_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_indigo_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_indigo_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_violet_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_violet_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_violet_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_violet_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_violet_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_tan_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_tan_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_tan_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_tan_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_tan_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_salmon_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_salmon_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_salmon_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_salmon_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_salmon_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_khaki_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_khaki_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_khaki_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_khaki_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_khaki_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_plum_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_plum_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_plum_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_plum_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_plum_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_orchid_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_orchid_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_orchid_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_orchid_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_orchid_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_crimson_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_crimson_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_crimson_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_crimson_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_crimson_t100() {
    let a = 4294956800u32;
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
fn color_mix_gold_darkblue_t00() {
    let a = 4294956800u32;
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
fn color_mix_gold_darkblue_t25() {
    let a = 4294956800u32;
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
fn color_mix_gold_darkblue_t50() {
    let a = 4294956800u32;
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
fn color_mix_gold_darkblue_t75() {
    let a = 4294956800u32;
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
fn color_mix_gold_darkblue_t100() {
    let a = 4294956800u32;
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
fn color_mix_pink_transparent_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_transparent_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_transparent_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_transparent_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_transparent_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_black_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_black_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_black_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_black_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_black_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_white_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_white_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_white_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_white_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_white_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_red_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_red_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_red_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_red_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_red_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_green_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_green_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_green_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_green_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_green_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_blue_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_blue_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_blue_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_blue_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_blue_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_yellow_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_yellow_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_yellow_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_yellow_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_yellow_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_cyan_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_cyan_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_cyan_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_cyan_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_cyan_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_magenta_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_magenta_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_magenta_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_magenta_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_magenta_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_gray_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_gray_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_gray_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_gray_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_gray_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_silver_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_silver_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_silver_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_silver_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_silver_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_maroon_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_maroon_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_maroon_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_maroon_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_maroon_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_olive_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_olive_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_olive_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_olive_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_olive_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_lime_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_lime_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_lime_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_lime_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_lime_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_aqua_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_aqua_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_aqua_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_aqua_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_aqua_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_teal_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_teal_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_teal_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_teal_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_teal_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_navy_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_navy_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_navy_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_navy_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_navy_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_purple_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_purple_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_purple_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_purple_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_purple_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_fuchsia_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_fuchsia_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_fuchsia_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_fuchsia_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_fuchsia_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_orange_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_orange_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_orange_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_orange_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_orange_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_coral_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_coral_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_coral_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_coral_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_coral_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_brown_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_brown_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_brown_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_brown_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_brown_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_gold_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_gold_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_gold_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_gold_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_gold_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_pink_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_pink_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_pink_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_pink_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_pink_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_indigo_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_indigo_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_indigo_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_indigo_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_indigo_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_violet_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_violet_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_violet_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_violet_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_violet_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_tan_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_tan_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_tan_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_tan_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_tan_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_salmon_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_salmon_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_salmon_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_salmon_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_salmon_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_khaki_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_khaki_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_khaki_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_khaki_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_khaki_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_plum_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_plum_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_plum_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_plum_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_plum_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_orchid_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_orchid_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_orchid_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_orchid_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_orchid_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_crimson_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_crimson_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_crimson_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_crimson_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_crimson_t100() {
    let a = 4294951115u32;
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
fn color_mix_pink_darkblue_t00() {
    let a = 4294951115u32;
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
fn color_mix_pink_darkblue_t25() {
    let a = 4294951115u32;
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
fn color_mix_pink_darkblue_t50() {
    let a = 4294951115u32;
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
fn color_mix_pink_darkblue_t75() {
    let a = 4294951115u32;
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
fn color_mix_pink_darkblue_t100() {
    let a = 4294951115u32;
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
fn color_mix_indigo_transparent_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_transparent_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_transparent_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_transparent_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_transparent_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_black_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_black_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_black_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_black_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_black_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_white_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_white_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_white_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_white_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_white_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_red_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_red_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_red_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_red_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_red_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_green_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_green_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_green_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_green_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_green_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_blue_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_blue_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_blue_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_blue_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_blue_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_yellow_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_yellow_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_yellow_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_yellow_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_yellow_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_cyan_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_cyan_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_cyan_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_cyan_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_cyan_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_magenta_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_magenta_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_magenta_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_magenta_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_magenta_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_gray_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_gray_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_gray_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_gray_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_gray_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_silver_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_silver_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_silver_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_silver_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_silver_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_maroon_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_maroon_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_maroon_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_maroon_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_maroon_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_olive_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_olive_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_olive_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_olive_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_olive_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_lime_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_lime_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_lime_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_lime_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_lime_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_aqua_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_aqua_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_aqua_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_aqua_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_aqua_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_teal_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_teal_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_teal_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_teal_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_teal_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_navy_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_navy_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_navy_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_navy_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_navy_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_purple_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_purple_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_purple_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_purple_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_purple_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_fuchsia_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_fuchsia_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_fuchsia_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_fuchsia_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_fuchsia_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_orange_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_orange_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_orange_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_orange_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_orange_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_coral_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_coral_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_coral_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_coral_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_coral_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_brown_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_brown_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_brown_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_brown_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_brown_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_gold_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_gold_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_gold_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_gold_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_gold_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_pink_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_pink_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_pink_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_pink_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_pink_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_indigo_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_indigo_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_indigo_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_indigo_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_indigo_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_violet_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_violet_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_violet_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_violet_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_violet_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_tan_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_tan_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_tan_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_tan_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_tan_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_salmon_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_salmon_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_salmon_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_salmon_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_salmon_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_khaki_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_khaki_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_khaki_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_khaki_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_khaki_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_plum_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_plum_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_plum_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_plum_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_plum_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_orchid_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_orchid_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_orchid_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_orchid_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_orchid_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_crimson_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_crimson_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_crimson_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_crimson_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_crimson_t100() {
    let a = 4283105410u32;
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
fn color_mix_indigo_darkblue_t00() {
    let a = 4283105410u32;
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
fn color_mix_indigo_darkblue_t25() {
    let a = 4283105410u32;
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
fn color_mix_indigo_darkblue_t50() {
    let a = 4283105410u32;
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
fn color_mix_indigo_darkblue_t75() {
    let a = 4283105410u32;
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
fn color_mix_indigo_darkblue_t100() {
    let a = 4283105410u32;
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
fn color_mix_violet_transparent_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_transparent_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_transparent_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_transparent_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_transparent_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_black_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_black_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_black_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_black_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_black_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_white_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_white_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_white_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_white_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_white_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_red_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_red_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_red_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_red_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_red_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_green_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_green_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_green_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_green_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_green_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_blue_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_blue_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_blue_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_blue_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_blue_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_yellow_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_yellow_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_yellow_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_yellow_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_yellow_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_cyan_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_cyan_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_cyan_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_cyan_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_cyan_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_magenta_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_magenta_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_magenta_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_magenta_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_magenta_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_gray_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_gray_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_gray_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_gray_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_gray_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_silver_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_silver_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_silver_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_silver_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_silver_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_maroon_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_maroon_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_maroon_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_maroon_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_maroon_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_olive_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_olive_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_olive_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_olive_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_olive_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_lime_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_lime_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_lime_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_lime_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_lime_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_aqua_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_aqua_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_aqua_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_aqua_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_aqua_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_teal_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_teal_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_teal_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_teal_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_teal_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_navy_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_navy_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_navy_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_navy_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_navy_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_purple_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_purple_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_purple_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_purple_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_purple_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_fuchsia_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_fuchsia_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_fuchsia_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_fuchsia_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_fuchsia_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_orange_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_orange_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_orange_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_orange_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_orange_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_coral_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_coral_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_coral_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_coral_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_coral_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_brown_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_brown_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_brown_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_brown_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_brown_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_gold_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_gold_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_gold_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_gold_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_gold_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_pink_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_pink_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_pink_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_pink_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_pink_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_indigo_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_indigo_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_indigo_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_indigo_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_indigo_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_violet_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_violet_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_violet_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_violet_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_violet_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_tan_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_tan_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_tan_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_tan_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_tan_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_salmon_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_salmon_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_salmon_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_salmon_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_salmon_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_khaki_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_khaki_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_khaki_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_khaki_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_khaki_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_plum_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_plum_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_plum_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_plum_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_plum_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_orchid_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_orchid_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_orchid_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_orchid_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_orchid_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_crimson_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_crimson_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_crimson_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_crimson_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_crimson_t100() {
    let a = 4293821166u32;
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
fn color_mix_violet_darkblue_t00() {
    let a = 4293821166u32;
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
fn color_mix_violet_darkblue_t25() {
    let a = 4293821166u32;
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
fn color_mix_violet_darkblue_t50() {
    let a = 4293821166u32;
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
fn color_mix_violet_darkblue_t75() {
    let a = 4293821166u32;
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
fn color_mix_violet_darkblue_t100() {
    let a = 4293821166u32;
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
fn color_mix_tan_transparent_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_transparent_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_transparent_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_transparent_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_transparent_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_black_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_black_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_black_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_black_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_black_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_white_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_white_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_white_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_white_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_white_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_red_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_red_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_red_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_red_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_red_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_green_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_green_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_green_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_green_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_green_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_blue_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_blue_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_blue_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_blue_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_blue_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_yellow_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_yellow_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_yellow_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_yellow_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_yellow_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_cyan_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_cyan_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_cyan_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_cyan_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_cyan_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_magenta_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_magenta_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_magenta_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_magenta_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_magenta_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_gray_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_gray_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_gray_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_gray_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_gray_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_silver_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_silver_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_silver_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_silver_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_silver_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_maroon_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_maroon_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_maroon_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_maroon_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_maroon_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_olive_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_olive_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_olive_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_olive_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_olive_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_lime_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_lime_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_lime_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_lime_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_lime_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_aqua_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_aqua_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_aqua_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_aqua_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_aqua_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_teal_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_teal_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_teal_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_teal_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_teal_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_navy_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_navy_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_navy_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_navy_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_navy_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_purple_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_purple_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_purple_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_purple_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_purple_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_fuchsia_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_fuchsia_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_fuchsia_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_fuchsia_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_fuchsia_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_orange_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_orange_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_orange_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_orange_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_orange_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_coral_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_coral_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_coral_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_coral_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_coral_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_brown_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_brown_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_brown_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_brown_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_brown_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_gold_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_gold_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_gold_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_gold_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_gold_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_pink_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_pink_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_pink_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_pink_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_pink_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_indigo_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_indigo_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_indigo_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_indigo_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_indigo_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_violet_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_violet_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_violet_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_violet_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_violet_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_tan_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_tan_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_tan_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_tan_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_tan_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_salmon_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_salmon_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_salmon_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_salmon_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_salmon_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_khaki_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_khaki_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_khaki_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_khaki_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_khaki_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_plum_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_plum_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_plum_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_plum_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_plum_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_orchid_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_orchid_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_orchid_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_orchid_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_orchid_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_crimson_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_crimson_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_crimson_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_crimson_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_crimson_t100() {
    let a = 4291998860u32;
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
fn color_mix_tan_darkblue_t00() {
    let a = 4291998860u32;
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
fn color_mix_tan_darkblue_t25() {
    let a = 4291998860u32;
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
fn color_mix_tan_darkblue_t50() {
    let a = 4291998860u32;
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
fn color_mix_tan_darkblue_t75() {
    let a = 4291998860u32;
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
fn color_mix_tan_darkblue_t100() {
    let a = 4291998860u32;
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
fn color_mix_salmon_transparent_t00() {
    let a = 4294606962u32;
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
fn color_mix_salmon_transparent_t25() {
    let a = 4294606962u32;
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
fn color_mix_salmon_transparent_t50() {
    let a = 4294606962u32;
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
fn color_mix_salmon_transparent_t75() {
    let a = 4294606962u32;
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
fn color_mix_salmon_transparent_t100() {
    let a = 4294606962u32;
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
fn color_mix_salmon_black_t00() {
    let a = 4294606962u32;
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
fn color_mix_salmon_black_t25() {
    let a = 4294606962u32;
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
fn color_mix_salmon_black_t50() {
    let a = 4294606962u32;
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
fn color_mix_salmon_black_t75() {
    let a = 4294606962u32;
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
fn color_mix_salmon_black_t100() {
    let a = 4294606962u32;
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
fn color_mix_salmon_white_t00() {
    let a = 4294606962u32;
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
fn color_mix_salmon_white_t25() {
    let a = 4294606962u32;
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
fn color_mix_salmon_white_t50() {
    let a = 4294606962u32;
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
fn color_mix_salmon_white_t75() {
    let a = 4294606962u32;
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
fn color_mix_salmon_white_t100() {
    let a = 4294606962u32;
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
fn color_mix_salmon_red_t00() {
    let a = 4294606962u32;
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
fn color_mix_salmon_red_t25() {
    let a = 4294606962u32;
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
fn color_mix_salmon_red_t50() {
    let a = 4294606962u32;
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
fn color_mix_salmon_red_t75() {
    let a = 4294606962u32;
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
fn color_mix_salmon_red_t100() {
    let a = 4294606962u32;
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
fn color_mix_salmon_green_t00() {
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
fn color_mix_salmon_green_t25() {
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
fn color_mix_salmon_green_t50() {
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
fn color_mix_salmon_green_t75() {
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
fn color_mix_salmon_green_t100() {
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
fn color_mix_salmon_blue_t00() {
    let a = 4294606962u32;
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
fn color_mix_salmon_blue_t25() {
    let a = 4294606962u32;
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
fn color_mix_salmon_blue_t50() {
    let a = 4294606962u32;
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
fn color_mix_salmon_blue_t75() {
    let a = 4294606962u32;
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
fn color_mix_salmon_blue_t100() {
    let a = 4294606962u32;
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
fn color_mix_salmon_yellow_t00() {
    let a = 4294606962u32;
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
fn color_mix_salmon_yellow_t25() {
    let a = 4294606962u32;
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
fn color_mix_salmon_yellow_t50() {
    let a = 4294606962u32;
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
fn color_mix_salmon_yellow_t75() {
    let a = 4294606962u32;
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
fn color_mix_salmon_yellow_t100() {
    let a = 4294606962u32;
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
fn color_mix_salmon_cyan_t00() {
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
fn color_mix_salmon_cyan_t25() {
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
fn color_mix_salmon_cyan_t50() {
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
fn color_mix_salmon_cyan_t75() {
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
fn color_mix_salmon_cyan_t100() {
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
fn color_mix_salmon_magenta_t00() {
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
fn color_mix_salmon_magenta_t25() {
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
fn color_mix_salmon_magenta_t50() {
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
fn color_mix_salmon_magenta_t75() {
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
fn color_mix_salmon_magenta_t100() {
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
