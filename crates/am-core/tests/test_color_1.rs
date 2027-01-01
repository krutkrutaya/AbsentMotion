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
fn color_mix_gray_red_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_red_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_red_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_red_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_red_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_green_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_green_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_green_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_green_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_green_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_blue_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_blue_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_blue_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_blue_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_blue_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_yellow_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_yellow_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_yellow_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_yellow_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_yellow_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_cyan_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_cyan_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_cyan_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_cyan_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_cyan_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_magenta_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_magenta_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_magenta_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_magenta_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_magenta_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_gray_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_gray_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_gray_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_gray_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_gray_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_silver_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_silver_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_silver_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_silver_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_silver_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_maroon_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_maroon_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_maroon_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_maroon_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_maroon_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_olive_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_olive_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_olive_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_olive_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_olive_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_lime_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_lime_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_lime_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_lime_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_lime_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_aqua_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_aqua_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_aqua_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_aqua_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_aqua_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_teal_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_teal_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_teal_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_teal_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_teal_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_navy_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_navy_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_navy_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_navy_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_navy_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_purple_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_purple_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_purple_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_purple_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_purple_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_fuchsia_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_fuchsia_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_fuchsia_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_fuchsia_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_fuchsia_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_orange_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_orange_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_orange_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_orange_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_orange_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_coral_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_coral_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_coral_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_coral_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_coral_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_brown_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_brown_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_brown_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_brown_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_brown_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_gold_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_gold_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_gold_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_gold_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_gold_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_pink_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_pink_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_pink_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_pink_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_pink_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_indigo_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_indigo_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_indigo_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_indigo_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_indigo_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_violet_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_violet_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_violet_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_violet_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_violet_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_tan_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_tan_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_tan_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_tan_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_tan_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_salmon_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_salmon_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_salmon_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_salmon_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_salmon_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_khaki_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_khaki_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_khaki_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_khaki_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_khaki_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_plum_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_plum_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_plum_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_plum_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_plum_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_orchid_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_orchid_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_orchid_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_orchid_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_orchid_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_crimson_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_crimson_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_crimson_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_crimson_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_crimson_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_darkblue_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_darkblue_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_darkblue_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_darkblue_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_darkblue_t100() {
    let a = 4286611584u32;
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
fn color_mix_silver_transparent_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_transparent_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_transparent_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_transparent_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_transparent_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_black_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_black_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_black_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_black_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_black_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_white_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_white_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_white_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_white_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_white_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_red_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_red_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_red_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_red_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_red_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_green_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_green_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_green_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_green_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_green_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_blue_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_blue_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_blue_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_blue_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_blue_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_yellow_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_yellow_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_yellow_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_yellow_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_yellow_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_cyan_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_cyan_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_cyan_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_cyan_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_cyan_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_magenta_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_magenta_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_magenta_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_magenta_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_magenta_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_gray_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_gray_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_gray_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_gray_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_gray_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_silver_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_silver_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_silver_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_silver_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_silver_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_maroon_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_maroon_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_maroon_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_maroon_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_maroon_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_olive_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_olive_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_olive_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_olive_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_olive_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_lime_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_lime_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_lime_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_lime_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_lime_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_aqua_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_aqua_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_aqua_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_aqua_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_aqua_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_teal_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_teal_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_teal_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_teal_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_teal_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_navy_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_navy_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_navy_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_navy_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_navy_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_purple_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_purple_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_purple_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_purple_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_purple_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_fuchsia_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_fuchsia_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_fuchsia_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_fuchsia_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_fuchsia_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_orange_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_orange_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_orange_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_orange_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_orange_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_coral_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_coral_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_coral_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_coral_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_coral_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_brown_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_brown_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_brown_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_brown_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_brown_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_gold_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_gold_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_gold_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_gold_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_gold_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_pink_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_pink_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_pink_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_pink_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_pink_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_indigo_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_indigo_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_indigo_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_indigo_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_indigo_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_violet_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_violet_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_violet_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_violet_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_violet_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_tan_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_tan_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_tan_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_tan_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_tan_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_salmon_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_salmon_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_salmon_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_salmon_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_salmon_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_khaki_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_khaki_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_khaki_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_khaki_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_khaki_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_plum_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_plum_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_plum_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_plum_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_plum_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_orchid_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_orchid_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_orchid_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_orchid_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_orchid_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_crimson_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_crimson_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_crimson_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_crimson_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_crimson_t100() {
    let a = 4290822336u32;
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
fn color_mix_silver_darkblue_t00() {
    let a = 4290822336u32;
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
fn color_mix_silver_darkblue_t25() {
    let a = 4290822336u32;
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
fn color_mix_silver_darkblue_t50() {
    let a = 4290822336u32;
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
fn color_mix_silver_darkblue_t75() {
    let a = 4290822336u32;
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
fn color_mix_silver_darkblue_t100() {
    let a = 4290822336u32;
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
fn color_mix_maroon_transparent_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_transparent_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_transparent_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_transparent_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_transparent_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_black_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_black_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_black_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_black_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_black_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_white_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_white_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_white_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_white_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_white_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_red_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_red_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_red_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_red_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_red_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_green_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_green_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_green_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_green_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_green_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_blue_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_blue_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_blue_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_blue_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_blue_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_yellow_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_yellow_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_yellow_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_yellow_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_yellow_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_cyan_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_cyan_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_cyan_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_cyan_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_cyan_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_magenta_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_magenta_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_magenta_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_magenta_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_magenta_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_gray_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_gray_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_gray_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_gray_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_gray_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_silver_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_silver_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_silver_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_silver_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_silver_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_maroon_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_maroon_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_maroon_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_maroon_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_maroon_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_olive_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_olive_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_olive_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_olive_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_olive_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_lime_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_lime_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_lime_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_lime_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_lime_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_aqua_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_aqua_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_aqua_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_aqua_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_aqua_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_teal_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_teal_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_teal_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_teal_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_teal_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_navy_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_navy_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_navy_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_navy_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_navy_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_purple_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_purple_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_purple_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_purple_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_purple_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_fuchsia_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_fuchsia_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_fuchsia_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_fuchsia_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_fuchsia_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_orange_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_orange_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_orange_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_orange_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_orange_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_coral_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_coral_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_coral_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_coral_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_coral_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_brown_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_brown_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_brown_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_brown_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_brown_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_gold_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_gold_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_gold_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_gold_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_gold_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_pink_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_pink_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_pink_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_pink_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_pink_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_indigo_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_indigo_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_indigo_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_indigo_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_indigo_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_violet_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_violet_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_violet_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_violet_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_violet_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_tan_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_tan_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_tan_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_tan_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_tan_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_salmon_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_salmon_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_salmon_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_salmon_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_salmon_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_khaki_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_khaki_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_khaki_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_khaki_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_khaki_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_plum_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_plum_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_plum_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_plum_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_plum_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_orchid_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_orchid_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_orchid_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_orchid_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_orchid_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_crimson_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_crimson_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_crimson_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_crimson_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_crimson_t100() {
    let a = 4286578688u32;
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
fn color_mix_maroon_darkblue_t00() {
    let a = 4286578688u32;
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
fn color_mix_maroon_darkblue_t25() {
    let a = 4286578688u32;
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
fn color_mix_maroon_darkblue_t50() {
    let a = 4286578688u32;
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
fn color_mix_maroon_darkblue_t75() {
    let a = 4286578688u32;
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
fn color_mix_maroon_darkblue_t100() {
    let a = 4286578688u32;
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
fn color_mix_olive_transparent_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_transparent_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_transparent_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_transparent_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_transparent_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_black_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_black_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_black_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_black_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_black_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_white_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_white_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_white_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_white_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_white_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_red_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_red_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_red_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_red_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_red_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_green_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_green_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_green_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_green_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_green_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_blue_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_blue_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_blue_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_blue_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_blue_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_yellow_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_yellow_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_yellow_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_yellow_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_yellow_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_cyan_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_cyan_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_cyan_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_cyan_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_cyan_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_magenta_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_magenta_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_magenta_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_magenta_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_magenta_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_gray_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_gray_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_gray_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_gray_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_gray_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_silver_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_silver_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_silver_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_silver_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_silver_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_maroon_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_maroon_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_maroon_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_maroon_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_maroon_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_olive_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_olive_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_olive_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_olive_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_olive_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_lime_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_lime_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_lime_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_lime_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_lime_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_aqua_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_aqua_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_aqua_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_aqua_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_aqua_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_teal_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_teal_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_teal_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_teal_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_teal_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_navy_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_navy_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_navy_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_navy_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_navy_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_purple_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_purple_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_purple_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_purple_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_purple_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_fuchsia_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_fuchsia_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_fuchsia_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_fuchsia_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_fuchsia_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_orange_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_orange_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_orange_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_orange_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_orange_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_coral_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_coral_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_coral_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_coral_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_coral_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_brown_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_brown_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_brown_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_brown_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_brown_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_gold_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_gold_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_gold_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_gold_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_gold_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_pink_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_pink_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_pink_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_pink_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_pink_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_indigo_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_indigo_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_indigo_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_indigo_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_indigo_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_violet_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_violet_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_violet_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_violet_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_violet_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_tan_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_tan_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_tan_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_tan_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_tan_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_salmon_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_salmon_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_salmon_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_salmon_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_salmon_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_khaki_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_khaki_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_khaki_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_khaki_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_khaki_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_plum_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_plum_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_plum_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_plum_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_plum_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_orchid_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_orchid_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_orchid_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_orchid_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_orchid_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_crimson_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_crimson_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_crimson_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_crimson_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_crimson_t100() {
    let a = 4286611456u32;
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
fn color_mix_olive_darkblue_t00() {
    let a = 4286611456u32;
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
fn color_mix_olive_darkblue_t25() {
    let a = 4286611456u32;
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
fn color_mix_olive_darkblue_t50() {
    let a = 4286611456u32;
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
fn color_mix_olive_darkblue_t75() {
    let a = 4286611456u32;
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
fn color_mix_olive_darkblue_t100() {
    let a = 4286611456u32;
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
fn color_mix_lime_transparent_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_transparent_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_transparent_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_transparent_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_transparent_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_black_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_black_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_black_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_black_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_black_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_white_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_white_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_white_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_white_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_white_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_red_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_red_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_red_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_red_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_red_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_green_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_green_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_green_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_green_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_green_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_blue_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_blue_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_blue_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_blue_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_blue_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_yellow_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_yellow_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_yellow_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_yellow_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_yellow_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_cyan_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_cyan_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_cyan_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_cyan_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_cyan_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_magenta_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_magenta_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_magenta_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_magenta_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_magenta_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_gray_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_gray_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_gray_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_gray_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_gray_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_silver_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_silver_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_silver_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_silver_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_silver_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_maroon_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_maroon_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_maroon_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_maroon_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_maroon_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_olive_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_olive_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_olive_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_olive_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_olive_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_lime_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_lime_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_lime_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_lime_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_lime_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_aqua_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_aqua_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_aqua_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_aqua_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_aqua_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_teal_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_teal_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_teal_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_teal_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_teal_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_navy_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_navy_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_navy_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_navy_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_navy_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_purple_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_purple_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_purple_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_purple_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_purple_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_fuchsia_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_fuchsia_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_fuchsia_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_fuchsia_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_fuchsia_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_orange_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_orange_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_orange_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_orange_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_orange_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_coral_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_coral_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_coral_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_coral_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_coral_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_brown_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_brown_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_brown_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_brown_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_brown_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_gold_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_gold_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_gold_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_gold_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_gold_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_pink_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_pink_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_pink_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_pink_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_pink_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_indigo_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_indigo_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_indigo_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_indigo_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_indigo_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_violet_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_violet_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_violet_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_violet_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_violet_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_tan_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_tan_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_tan_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_tan_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_tan_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_salmon_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_salmon_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_salmon_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_salmon_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_salmon_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_khaki_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_khaki_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_khaki_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_khaki_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_khaki_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_plum_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_plum_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_plum_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_plum_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_plum_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_orchid_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_orchid_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_orchid_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_orchid_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_orchid_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_crimson_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_crimson_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_crimson_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_crimson_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_crimson_t100() {
    let a = 4278255360u32;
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
fn color_mix_lime_darkblue_t00() {
    let a = 4278255360u32;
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
fn color_mix_lime_darkblue_t25() {
    let a = 4278255360u32;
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
fn color_mix_lime_darkblue_t50() {
    let a = 4278255360u32;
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
fn color_mix_lime_darkblue_t75() {
    let a = 4278255360u32;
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
fn color_mix_lime_darkblue_t100() {
    let a = 4278255360u32;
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
fn color_mix_aqua_transparent_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_transparent_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_transparent_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_transparent_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_transparent_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_black_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_black_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_black_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_black_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_black_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_white_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_white_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_white_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_white_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_white_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_red_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_red_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_red_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_red_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_red_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_green_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_green_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_green_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_green_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_green_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_blue_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_blue_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_blue_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_blue_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_blue_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_yellow_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_yellow_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_yellow_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_yellow_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_yellow_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_cyan_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_cyan_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_cyan_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_cyan_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_cyan_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_magenta_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_magenta_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_magenta_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_magenta_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_magenta_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_gray_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_gray_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_gray_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_gray_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_gray_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_silver_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_silver_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_silver_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_silver_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_silver_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_maroon_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_maroon_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_maroon_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_maroon_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_maroon_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_olive_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_olive_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_olive_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_olive_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_olive_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_lime_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_lime_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_lime_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_lime_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_lime_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_aqua_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_aqua_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_aqua_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_aqua_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_aqua_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_teal_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_teal_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_teal_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_teal_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_teal_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_navy_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_navy_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_navy_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_navy_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_navy_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_purple_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_purple_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_purple_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_purple_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_purple_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_fuchsia_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_fuchsia_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_fuchsia_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_fuchsia_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_fuchsia_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_orange_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_orange_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_orange_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_orange_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_orange_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_coral_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_coral_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_coral_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_coral_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_coral_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_brown_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_brown_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_brown_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_brown_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_brown_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_gold_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_gold_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_gold_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_gold_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_gold_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_pink_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_pink_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_pink_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_pink_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_pink_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_indigo_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_indigo_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_indigo_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_indigo_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_indigo_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_violet_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_violet_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_violet_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_violet_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_violet_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_tan_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_tan_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_tan_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_tan_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_tan_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_salmon_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_salmon_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_salmon_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_salmon_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_salmon_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_khaki_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_khaki_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_khaki_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_khaki_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_khaki_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_plum_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_plum_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_plum_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_plum_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_plum_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_orchid_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_orchid_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_orchid_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_orchid_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_orchid_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_crimson_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_crimson_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_crimson_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_crimson_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_crimson_t100() {
    let a = 4278255615u32;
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
fn color_mix_aqua_darkblue_t00() {
    let a = 4278255615u32;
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
fn color_mix_aqua_darkblue_t25() {
    let a = 4278255615u32;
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
fn color_mix_aqua_darkblue_t50() {
    let a = 4278255615u32;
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
fn color_mix_aqua_darkblue_t75() {
    let a = 4278255615u32;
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
fn color_mix_aqua_darkblue_t100() {
    let a = 4278255615u32;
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
fn color_mix_teal_transparent_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_transparent_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_transparent_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_transparent_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_transparent_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_black_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_black_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_black_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_black_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_black_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_white_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_white_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_white_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_white_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_white_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_red_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_red_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_red_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_red_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_red_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_green_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_green_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_green_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_green_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_green_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_blue_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_blue_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_blue_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_blue_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_blue_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_yellow_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_yellow_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_yellow_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_yellow_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_yellow_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_cyan_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_cyan_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_cyan_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_cyan_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_cyan_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_magenta_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_magenta_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_magenta_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_magenta_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_magenta_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_gray_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_gray_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_gray_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_gray_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_gray_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_silver_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_silver_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_silver_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_silver_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_silver_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_maroon_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_maroon_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_maroon_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_maroon_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_maroon_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_olive_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_olive_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_olive_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_olive_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_olive_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_lime_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_lime_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_lime_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_lime_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_lime_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_aqua_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_aqua_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_aqua_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_aqua_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_aqua_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_teal_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_teal_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_teal_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_teal_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_teal_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_navy_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_navy_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_navy_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_navy_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_navy_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_purple_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_purple_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_purple_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_purple_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_purple_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_fuchsia_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_fuchsia_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_fuchsia_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_fuchsia_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_fuchsia_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_orange_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_orange_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_orange_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_orange_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_orange_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_coral_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_coral_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_coral_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_coral_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_coral_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_brown_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_brown_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_brown_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_brown_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_brown_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_gold_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_gold_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_gold_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_gold_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_gold_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_pink_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_pink_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_pink_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_pink_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_pink_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_indigo_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_indigo_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_indigo_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_indigo_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_indigo_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_violet_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_violet_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_violet_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_violet_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_violet_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_tan_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_tan_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_tan_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_tan_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_tan_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_salmon_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_salmon_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_salmon_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_salmon_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_salmon_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_khaki_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_khaki_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_khaki_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_khaki_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_khaki_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_plum_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_plum_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_plum_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_plum_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_plum_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_orchid_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_orchid_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_orchid_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_orchid_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_orchid_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_crimson_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_crimson_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_crimson_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_crimson_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_crimson_t100() {
    let a = 4278222976u32;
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
fn color_mix_teal_darkblue_t00() {
    let a = 4278222976u32;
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
fn color_mix_teal_darkblue_t25() {
    let a = 4278222976u32;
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
fn color_mix_teal_darkblue_t50() {
    let a = 4278222976u32;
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
fn color_mix_teal_darkblue_t75() {
    let a = 4278222976u32;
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
fn color_mix_teal_darkblue_t100() {
    let a = 4278222976u32;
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
fn color_mix_navy_transparent_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_transparent_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_transparent_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_transparent_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_transparent_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_black_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_black_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_black_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_black_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_black_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_white_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_white_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_white_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_white_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_white_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_red_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_red_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_red_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_red_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_red_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_green_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_green_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_green_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_green_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_green_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_blue_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_blue_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_blue_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_blue_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_blue_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_yellow_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_yellow_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_yellow_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_yellow_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_yellow_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_cyan_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_cyan_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_cyan_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_cyan_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_cyan_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_magenta_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_magenta_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_magenta_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_magenta_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_magenta_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_gray_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_gray_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_gray_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_gray_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_gray_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_silver_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_silver_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_silver_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_silver_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_silver_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_maroon_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_maroon_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_maroon_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_maroon_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_maroon_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_olive_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_olive_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_olive_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_olive_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_olive_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_lime_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_lime_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_lime_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_lime_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_lime_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_aqua_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_aqua_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_aqua_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_aqua_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_aqua_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_teal_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_teal_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_teal_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_teal_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_teal_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_navy_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_navy_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_navy_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_navy_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_navy_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_purple_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_purple_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_purple_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_purple_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_purple_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_fuchsia_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_fuchsia_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_fuchsia_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_fuchsia_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_fuchsia_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_orange_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_orange_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_orange_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_orange_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_orange_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_coral_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_coral_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_coral_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_coral_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_coral_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_brown_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_brown_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_brown_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_brown_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_brown_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_gold_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_gold_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_gold_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_gold_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_gold_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_pink_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_pink_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_pink_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_pink_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_pink_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_indigo_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_indigo_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_indigo_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_indigo_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_indigo_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_violet_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_violet_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_violet_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_violet_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_violet_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_tan_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_tan_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_tan_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_tan_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_tan_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_salmon_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_salmon_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_salmon_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_salmon_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_salmon_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_khaki_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_khaki_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_khaki_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_khaki_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_khaki_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_plum_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_plum_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_plum_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_plum_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_plum_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_orchid_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_orchid_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_orchid_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_orchid_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_orchid_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_crimson_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_crimson_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_crimson_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_crimson_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_crimson_t100() {
    let a = 4278190208u32;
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
fn color_mix_navy_darkblue_t00() {
    let a = 4278190208u32;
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
fn color_mix_navy_darkblue_t25() {
    let a = 4278190208u32;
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
fn color_mix_navy_darkblue_t50() {
    let a = 4278190208u32;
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
fn color_mix_navy_darkblue_t75() {
    let a = 4278190208u32;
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
fn color_mix_navy_darkblue_t100() {
    let a = 4278190208u32;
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
fn color_mix_purple_transparent_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_transparent_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_transparent_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_transparent_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_transparent_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_black_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_black_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_black_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_black_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_black_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_white_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_white_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_white_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_white_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_white_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_red_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_red_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_red_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_red_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_red_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_green_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_green_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_green_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_green_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_green_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_blue_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_blue_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_blue_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_blue_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_blue_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_yellow_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_yellow_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_yellow_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_yellow_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_yellow_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_cyan_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_cyan_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_cyan_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_cyan_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_cyan_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_magenta_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_magenta_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_magenta_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_magenta_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_magenta_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_gray_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_gray_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_gray_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_gray_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_gray_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_silver_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_silver_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_silver_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_silver_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_silver_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_maroon_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_maroon_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_maroon_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_maroon_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_maroon_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_olive_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_olive_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_olive_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_olive_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_olive_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_lime_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_lime_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_lime_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_lime_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_lime_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_aqua_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_aqua_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_aqua_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_aqua_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_aqua_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_teal_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_teal_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_teal_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_teal_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_teal_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_navy_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_navy_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_navy_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_navy_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_navy_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_purple_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_purple_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_purple_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_purple_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_purple_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_fuchsia_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_fuchsia_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_fuchsia_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_fuchsia_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_fuchsia_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_orange_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_orange_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_orange_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_orange_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_orange_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_coral_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_coral_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_coral_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_coral_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_coral_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_brown_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_brown_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_brown_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_brown_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_brown_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_gold_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_gold_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_gold_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_gold_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_gold_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_pink_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_pink_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_pink_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_pink_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_pink_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_indigo_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_indigo_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_indigo_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_indigo_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_indigo_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_violet_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_violet_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_violet_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_violet_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_violet_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_tan_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_tan_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_tan_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_tan_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_tan_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_salmon_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_salmon_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_salmon_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_salmon_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_salmon_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_khaki_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_khaki_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_khaki_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_khaki_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_khaki_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_plum_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_plum_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_plum_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_plum_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_plum_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_orchid_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_orchid_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_orchid_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_orchid_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_orchid_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_crimson_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_crimson_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_crimson_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_crimson_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_crimson_t100() {
    let a = 4286578816u32;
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
fn color_mix_purple_darkblue_t00() {
    let a = 4286578816u32;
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
fn color_mix_purple_darkblue_t25() {
    let a = 4286578816u32;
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
fn color_mix_purple_darkblue_t50() {
    let a = 4286578816u32;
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
fn color_mix_purple_darkblue_t75() {
    let a = 4286578816u32;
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
fn color_mix_purple_darkblue_t100() {
    let a = 4286578816u32;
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
fn color_mix_fuchsia_transparent_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_transparent_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_transparent_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_transparent_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_transparent_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_black_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_black_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_black_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_black_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_black_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_white_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_white_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_white_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_white_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_white_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_red_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_red_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_red_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_red_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_red_t100() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_green_t00() {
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
fn color_mix_fuchsia_green_t25() {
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
fn color_mix_fuchsia_green_t50() {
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
fn color_mix_fuchsia_green_t75() {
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
fn color_mix_fuchsia_green_t100() {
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
fn color_mix_fuchsia_blue_t00() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_blue_t25() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_blue_t50() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_blue_t75() {
    let a = 4294902015u32;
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
fn color_mix_fuchsia_blue_t100() {
    let a = 4294902015u32;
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
