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
fn color_mix_transparent_transparent_t00() {
    let a = 0u32;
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
fn color_mix_transparent_transparent_t25() {
    let a = 0u32;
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
fn color_mix_transparent_transparent_t50() {
    let a = 0u32;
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
fn color_mix_transparent_transparent_t75() {
    let a = 0u32;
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
fn color_mix_transparent_transparent_t100() {
    let a = 0u32;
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
fn color_mix_transparent_black_t00() {
    let a = 0u32;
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
fn color_mix_transparent_black_t25() {
    let a = 0u32;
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
fn color_mix_transparent_black_t50() {
    let a = 0u32;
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
fn color_mix_transparent_black_t75() {
    let a = 0u32;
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
fn color_mix_transparent_black_t100() {
    let a = 0u32;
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
fn color_mix_transparent_white_t00() {
    let a = 0u32;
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
fn color_mix_transparent_white_t25() {
    let a = 0u32;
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
fn color_mix_transparent_white_t50() {
    let a = 0u32;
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
fn color_mix_transparent_white_t75() {
    let a = 0u32;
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
fn color_mix_transparent_white_t100() {
    let a = 0u32;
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
fn color_mix_transparent_red_t00() {
    let a = 0u32;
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
fn color_mix_transparent_red_t25() {
    let a = 0u32;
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
fn color_mix_transparent_red_t50() {
    let a = 0u32;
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
fn color_mix_transparent_red_t75() {
    let a = 0u32;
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
fn color_mix_transparent_red_t100() {
    let a = 0u32;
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
fn color_mix_transparent_green_t00() {
    let a = 0u32;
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
fn color_mix_transparent_green_t25() {
    let a = 0u32;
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
fn color_mix_transparent_green_t50() {
    let a = 0u32;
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
fn color_mix_transparent_green_t75() {
    let a = 0u32;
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
fn color_mix_transparent_green_t100() {
    let a = 0u32;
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
fn color_mix_transparent_blue_t00() {
    let a = 0u32;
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
fn color_mix_transparent_blue_t25() {
    let a = 0u32;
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
fn color_mix_transparent_blue_t50() {
    let a = 0u32;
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
fn color_mix_transparent_blue_t75() {
    let a = 0u32;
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
fn color_mix_transparent_blue_t100() {
    let a = 0u32;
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
fn color_mix_transparent_yellow_t00() {
    let a = 0u32;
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
fn color_mix_transparent_yellow_t25() {
    let a = 0u32;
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
fn color_mix_transparent_yellow_t50() {
    let a = 0u32;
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
fn color_mix_transparent_yellow_t75() {
    let a = 0u32;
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
fn color_mix_transparent_yellow_t100() {
    let a = 0u32;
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
fn color_mix_transparent_cyan_t00() {
    let a = 0u32;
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
fn color_mix_transparent_cyan_t25() {
    let a = 0u32;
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
fn color_mix_transparent_cyan_t50() {
    let a = 0u32;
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
fn color_mix_transparent_cyan_t75() {
    let a = 0u32;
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
fn color_mix_transparent_cyan_t100() {
    let a = 0u32;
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
fn color_mix_transparent_magenta_t00() {
    let a = 0u32;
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
fn color_mix_transparent_magenta_t25() {
    let a = 0u32;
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
fn color_mix_transparent_magenta_t50() {
    let a = 0u32;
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
fn color_mix_transparent_magenta_t75() {
    let a = 0u32;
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
fn color_mix_transparent_magenta_t100() {
    let a = 0u32;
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
fn color_mix_transparent_gray_t00() {
    let a = 0u32;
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
fn color_mix_transparent_gray_t25() {
    let a = 0u32;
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
fn color_mix_transparent_gray_t50() {
    let a = 0u32;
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
fn color_mix_transparent_gray_t75() {
    let a = 0u32;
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
fn color_mix_transparent_gray_t100() {
    let a = 0u32;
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
fn color_mix_transparent_silver_t00() {
    let a = 0u32;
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
fn color_mix_transparent_silver_t25() {
    let a = 0u32;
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
fn color_mix_transparent_silver_t50() {
    let a = 0u32;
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
fn color_mix_transparent_silver_t75() {
    let a = 0u32;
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
fn color_mix_transparent_silver_t100() {
    let a = 0u32;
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
fn color_mix_transparent_maroon_t00() {
    let a = 0u32;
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
fn color_mix_transparent_maroon_t25() {
    let a = 0u32;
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
fn color_mix_transparent_maroon_t50() {
    let a = 0u32;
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
fn color_mix_transparent_maroon_t75() {
    let a = 0u32;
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
fn color_mix_transparent_maroon_t100() {
    let a = 0u32;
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
fn color_mix_transparent_olive_t00() {
    let a = 0u32;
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
fn color_mix_transparent_olive_t25() {
    let a = 0u32;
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
fn color_mix_transparent_olive_t50() {
    let a = 0u32;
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
fn color_mix_transparent_olive_t75() {
    let a = 0u32;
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
fn color_mix_transparent_olive_t100() {
    let a = 0u32;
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
fn color_mix_transparent_lime_t00() {
    let a = 0u32;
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
fn color_mix_transparent_lime_t25() {
    let a = 0u32;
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
fn color_mix_transparent_lime_t50() {
    let a = 0u32;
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
fn color_mix_transparent_lime_t75() {
    let a = 0u32;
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
fn color_mix_transparent_lime_t100() {
    let a = 0u32;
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
fn color_mix_transparent_aqua_t00() {
    let a = 0u32;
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
fn color_mix_transparent_aqua_t25() {
    let a = 0u32;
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
fn color_mix_transparent_aqua_t50() {
    let a = 0u32;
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
fn color_mix_transparent_aqua_t75() {
    let a = 0u32;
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
fn color_mix_transparent_aqua_t100() {
    let a = 0u32;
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
fn color_mix_transparent_teal_t00() {
    let a = 0u32;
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
fn color_mix_transparent_teal_t25() {
    let a = 0u32;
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
fn color_mix_transparent_teal_t50() {
    let a = 0u32;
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
fn color_mix_transparent_teal_t75() {
    let a = 0u32;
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
fn color_mix_transparent_teal_t100() {
    let a = 0u32;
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
fn color_mix_transparent_navy_t00() {
    let a = 0u32;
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
fn color_mix_transparent_navy_t25() {
    let a = 0u32;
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
fn color_mix_transparent_navy_t50() {
    let a = 0u32;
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
fn color_mix_transparent_navy_t75() {
    let a = 0u32;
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
fn color_mix_transparent_navy_t100() {
    let a = 0u32;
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
fn color_mix_transparent_purple_t00() {
    let a = 0u32;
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
fn color_mix_transparent_purple_t25() {
    let a = 0u32;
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
fn color_mix_transparent_purple_t50() {
    let a = 0u32;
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
fn color_mix_transparent_purple_t75() {
    let a = 0u32;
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
fn color_mix_transparent_purple_t100() {
    let a = 0u32;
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
fn color_mix_transparent_fuchsia_t00() {
    let a = 0u32;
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
fn color_mix_transparent_fuchsia_t25() {
    let a = 0u32;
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
fn color_mix_transparent_fuchsia_t50() {
    let a = 0u32;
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
fn color_mix_transparent_fuchsia_t75() {
    let a = 0u32;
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
fn color_mix_transparent_fuchsia_t100() {
    let a = 0u32;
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
fn color_mix_transparent_orange_t00() {
    let a = 0u32;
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
fn color_mix_transparent_orange_t25() {
    let a = 0u32;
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
fn color_mix_transparent_orange_t50() {
    let a = 0u32;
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
fn color_mix_transparent_orange_t75() {
    let a = 0u32;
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
fn color_mix_transparent_orange_t100() {
    let a = 0u32;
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
fn color_mix_transparent_coral_t00() {
    let a = 0u32;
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
fn color_mix_transparent_coral_t25() {
    let a = 0u32;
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
fn color_mix_transparent_coral_t50() {
    let a = 0u32;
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
fn color_mix_transparent_coral_t75() {
    let a = 0u32;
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
fn color_mix_transparent_coral_t100() {
    let a = 0u32;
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
fn color_mix_transparent_brown_t00() {
    let a = 0u32;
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
fn color_mix_transparent_brown_t25() {
    let a = 0u32;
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
fn color_mix_transparent_brown_t50() {
    let a = 0u32;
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
fn color_mix_transparent_brown_t75() {
    let a = 0u32;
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
fn color_mix_transparent_brown_t100() {
    let a = 0u32;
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
fn color_mix_transparent_gold_t00() {
    let a = 0u32;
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
fn color_mix_transparent_gold_t25() {
    let a = 0u32;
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
fn color_mix_transparent_gold_t50() {
    let a = 0u32;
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
fn color_mix_transparent_gold_t75() {
    let a = 0u32;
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
fn color_mix_transparent_gold_t100() {
    let a = 0u32;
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
fn color_mix_transparent_pink_t00() {
    let a = 0u32;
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
fn color_mix_transparent_pink_t25() {
    let a = 0u32;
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
fn color_mix_transparent_pink_t50() {
    let a = 0u32;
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
fn color_mix_transparent_pink_t75() {
    let a = 0u32;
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
fn color_mix_transparent_pink_t100() {
    let a = 0u32;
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
fn color_mix_transparent_indigo_t00() {
    let a = 0u32;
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
fn color_mix_transparent_indigo_t25() {
    let a = 0u32;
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
fn color_mix_transparent_indigo_t50() {
    let a = 0u32;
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
fn color_mix_transparent_indigo_t75() {
    let a = 0u32;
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
fn color_mix_transparent_indigo_t100() {
    let a = 0u32;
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
fn color_mix_transparent_violet_t00() {
    let a = 0u32;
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
fn color_mix_transparent_violet_t25() {
    let a = 0u32;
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
fn color_mix_transparent_violet_t50() {
    let a = 0u32;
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
fn color_mix_transparent_violet_t75() {
    let a = 0u32;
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
fn color_mix_transparent_violet_t100() {
    let a = 0u32;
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
fn color_mix_transparent_tan_t00() {
    let a = 0u32;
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
fn color_mix_transparent_tan_t25() {
    let a = 0u32;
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
fn color_mix_transparent_tan_t50() {
    let a = 0u32;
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
fn color_mix_transparent_tan_t75() {
    let a = 0u32;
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
fn color_mix_transparent_tan_t100() {
    let a = 0u32;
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
fn color_mix_transparent_salmon_t00() {
    let a = 0u32;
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
fn color_mix_transparent_salmon_t25() {
    let a = 0u32;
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
fn color_mix_transparent_salmon_t50() {
    let a = 0u32;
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
fn color_mix_transparent_salmon_t75() {
    let a = 0u32;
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
fn color_mix_transparent_salmon_t100() {
    let a = 0u32;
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
fn color_mix_transparent_khaki_t00() {
    let a = 0u32;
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
fn color_mix_transparent_khaki_t25() {
    let a = 0u32;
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
fn color_mix_transparent_khaki_t50() {
    let a = 0u32;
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
fn color_mix_transparent_khaki_t75() {
    let a = 0u32;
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
fn color_mix_transparent_khaki_t100() {
    let a = 0u32;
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
fn color_mix_transparent_plum_t00() {
    let a = 0u32;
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
fn color_mix_transparent_plum_t25() {
    let a = 0u32;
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
fn color_mix_transparent_plum_t50() {
    let a = 0u32;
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
fn color_mix_transparent_plum_t75() {
    let a = 0u32;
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
fn color_mix_transparent_plum_t100() {
    let a = 0u32;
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
fn color_mix_transparent_orchid_t00() {
    let a = 0u32;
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
fn color_mix_transparent_orchid_t25() {
    let a = 0u32;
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
fn color_mix_transparent_orchid_t50() {
    let a = 0u32;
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
fn color_mix_transparent_orchid_t75() {
    let a = 0u32;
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
fn color_mix_transparent_orchid_t100() {
    let a = 0u32;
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
fn color_mix_transparent_crimson_t00() {
    let a = 0u32;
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
fn color_mix_transparent_crimson_t25() {
    let a = 0u32;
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
fn color_mix_transparent_crimson_t50() {
    let a = 0u32;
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
fn color_mix_transparent_crimson_t75() {
    let a = 0u32;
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
fn color_mix_transparent_crimson_t100() {
    let a = 0u32;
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
fn color_mix_transparent_darkblue_t00() {
    let a = 0u32;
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
fn color_mix_transparent_darkblue_t25() {
    let a = 0u32;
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
fn color_mix_transparent_darkblue_t50() {
    let a = 0u32;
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
fn color_mix_transparent_darkblue_t75() {
    let a = 0u32;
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
fn color_mix_transparent_darkblue_t100() {
    let a = 0u32;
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
fn color_mix_black_transparent_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_transparent_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_transparent_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_transparent_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_transparent_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_black_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_black_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_black_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_black_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_black_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_white_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_white_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_white_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_white_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_white_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_red_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_red_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_red_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_red_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_red_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_green_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_green_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_green_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_green_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_green_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_blue_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_blue_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_blue_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_blue_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_blue_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_yellow_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_yellow_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_yellow_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_yellow_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_yellow_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_cyan_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_cyan_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_cyan_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_cyan_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_cyan_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_magenta_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_magenta_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_magenta_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_magenta_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_magenta_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_gray_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_gray_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_gray_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_gray_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_gray_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_silver_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_silver_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_silver_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_silver_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_silver_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_maroon_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_maroon_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_maroon_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_maroon_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_maroon_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_olive_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_olive_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_olive_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_olive_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_olive_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_lime_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_lime_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_lime_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_lime_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_lime_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_aqua_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_aqua_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_aqua_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_aqua_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_aqua_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_teal_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_teal_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_teal_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_teal_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_teal_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_navy_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_navy_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_navy_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_navy_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_navy_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_purple_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_purple_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_purple_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_purple_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_purple_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_fuchsia_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_fuchsia_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_fuchsia_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_fuchsia_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_fuchsia_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_orange_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_orange_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_orange_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_orange_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_orange_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_coral_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_coral_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_coral_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_coral_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_coral_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_brown_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_brown_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_brown_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_brown_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_brown_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_gold_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_gold_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_gold_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_gold_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_gold_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_pink_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_pink_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_pink_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_pink_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_pink_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_indigo_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_indigo_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_indigo_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_indigo_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_indigo_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_violet_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_violet_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_violet_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_violet_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_violet_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_tan_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_tan_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_tan_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_tan_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_tan_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_salmon_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_salmon_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_salmon_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_salmon_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_salmon_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_khaki_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_khaki_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_khaki_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_khaki_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_khaki_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_plum_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_plum_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_plum_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_plum_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_plum_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_orchid_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_orchid_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_orchid_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_orchid_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_orchid_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_crimson_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_crimson_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_crimson_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_crimson_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_crimson_t100() {
    let a = 4278190080u32;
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
fn color_mix_black_darkblue_t00() {
    let a = 4278190080u32;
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
fn color_mix_black_darkblue_t25() {
    let a = 4278190080u32;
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
fn color_mix_black_darkblue_t50() {
    let a = 4278190080u32;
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
fn color_mix_black_darkblue_t75() {
    let a = 4278190080u32;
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
fn color_mix_black_darkblue_t100() {
    let a = 4278190080u32;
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
fn color_mix_white_transparent_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_transparent_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_transparent_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_transparent_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_transparent_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_black_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_black_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_black_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_black_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_black_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_white_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_white_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_white_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_white_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_white_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_red_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_red_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_red_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_red_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_red_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_green_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_green_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_green_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_green_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_green_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_blue_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_blue_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_blue_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_blue_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_blue_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_yellow_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_yellow_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_yellow_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_yellow_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_yellow_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_cyan_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_cyan_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_cyan_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_cyan_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_cyan_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_magenta_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_magenta_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_magenta_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_magenta_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_magenta_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_gray_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_gray_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_gray_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_gray_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_gray_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_silver_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_silver_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_silver_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_silver_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_silver_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_maroon_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_maroon_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_maroon_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_maroon_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_maroon_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_olive_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_olive_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_olive_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_olive_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_olive_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_lime_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_lime_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_lime_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_lime_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_lime_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_aqua_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_aqua_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_aqua_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_aqua_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_aqua_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_teal_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_teal_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_teal_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_teal_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_teal_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_navy_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_navy_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_navy_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_navy_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_navy_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_purple_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_purple_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_purple_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_purple_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_purple_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_fuchsia_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_fuchsia_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_fuchsia_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_fuchsia_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_fuchsia_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_orange_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_orange_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_orange_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_orange_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_orange_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_coral_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_coral_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_coral_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_coral_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_coral_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_brown_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_brown_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_brown_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_brown_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_brown_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_gold_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_gold_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_gold_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_gold_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_gold_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_pink_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_pink_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_pink_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_pink_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_pink_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_indigo_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_indigo_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_indigo_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_indigo_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_indigo_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_violet_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_violet_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_violet_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_violet_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_violet_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_tan_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_tan_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_tan_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_tan_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_tan_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_salmon_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_salmon_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_salmon_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_salmon_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_salmon_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_khaki_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_khaki_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_khaki_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_khaki_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_khaki_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_plum_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_plum_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_plum_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_plum_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_plum_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_orchid_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_orchid_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_orchid_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_orchid_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_orchid_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_crimson_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_crimson_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_crimson_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_crimson_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_crimson_t100() {
    let a = 4294967295u32;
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
fn color_mix_white_darkblue_t00() {
    let a = 4294967295u32;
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
fn color_mix_white_darkblue_t25() {
    let a = 4294967295u32;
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
fn color_mix_white_darkblue_t50() {
    let a = 4294967295u32;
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
fn color_mix_white_darkblue_t75() {
    let a = 4294967295u32;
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
fn color_mix_white_darkblue_t100() {
    let a = 4294967295u32;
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
fn color_mix_red_transparent_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_transparent_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_transparent_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_transparent_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_transparent_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_black_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_black_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_black_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_black_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_black_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_white_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_white_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_white_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_white_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_white_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_red_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_red_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_red_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_red_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_red_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_green_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_green_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_green_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_green_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_green_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_blue_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_blue_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_blue_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_blue_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_blue_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_yellow_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_yellow_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_yellow_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_yellow_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_yellow_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_cyan_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_cyan_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_cyan_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_cyan_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_cyan_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_magenta_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_magenta_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_magenta_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_magenta_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_magenta_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_gray_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_gray_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_gray_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_gray_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_gray_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_silver_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_silver_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_silver_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_silver_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_silver_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_maroon_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_maroon_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_maroon_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_maroon_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_maroon_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_olive_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_olive_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_olive_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_olive_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_olive_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_lime_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_lime_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_lime_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_lime_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_lime_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_aqua_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_aqua_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_aqua_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_aqua_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_aqua_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_teal_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_teal_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_teal_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_teal_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_teal_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_navy_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_navy_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_navy_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_navy_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_navy_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_purple_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_purple_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_purple_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_purple_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_purple_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_fuchsia_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_fuchsia_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_fuchsia_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_fuchsia_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_fuchsia_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_orange_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_orange_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_orange_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_orange_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_orange_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_coral_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_coral_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_coral_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_coral_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_coral_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_brown_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_brown_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_brown_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_brown_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_brown_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_gold_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_gold_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_gold_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_gold_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_gold_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_pink_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_pink_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_pink_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_pink_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_pink_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_indigo_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_indigo_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_indigo_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_indigo_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_indigo_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_violet_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_violet_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_violet_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_violet_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_violet_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_tan_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_tan_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_tan_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_tan_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_tan_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_salmon_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_salmon_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_salmon_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_salmon_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_salmon_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_khaki_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_khaki_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_khaki_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_khaki_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_khaki_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_plum_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_plum_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_plum_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_plum_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_plum_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_orchid_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_orchid_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_orchid_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_orchid_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_orchid_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_crimson_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_crimson_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_crimson_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_crimson_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_crimson_t100() {
    let a = 4294901760u32;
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
fn color_mix_red_darkblue_t00() {
    let a = 4294901760u32;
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
fn color_mix_red_darkblue_t25() {
    let a = 4294901760u32;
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
fn color_mix_red_darkblue_t50() {
    let a = 4294901760u32;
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
fn color_mix_red_darkblue_t75() {
    let a = 4294901760u32;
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
fn color_mix_red_darkblue_t100() {
    let a = 4294901760u32;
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
fn color_mix_green_transparent_t00() {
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
fn color_mix_green_transparent_t25() {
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
fn color_mix_green_transparent_t50() {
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
fn color_mix_green_transparent_t75() {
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
fn color_mix_green_transparent_t100() {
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
fn color_mix_green_black_t00() {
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
fn color_mix_green_black_t25() {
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
fn color_mix_green_black_t50() {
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
fn color_mix_green_black_t75() {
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
fn color_mix_green_black_t100() {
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
fn color_mix_green_white_t00() {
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
fn color_mix_green_white_t25() {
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
fn color_mix_green_white_t50() {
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
fn color_mix_green_white_t75() {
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
fn color_mix_green_white_t100() {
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
fn color_mix_green_red_t00() {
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
fn color_mix_green_red_t25() {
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
fn color_mix_green_red_t50() {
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
fn color_mix_green_red_t75() {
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
fn color_mix_green_red_t100() {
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
fn color_mix_green_green_t00() {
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
fn color_mix_green_green_t25() {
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
fn color_mix_green_green_t50() {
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
fn color_mix_green_green_t75() {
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
fn color_mix_green_green_t100() {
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
fn color_mix_green_blue_t00() {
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
fn color_mix_green_blue_t25() {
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
fn color_mix_green_blue_t50() {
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
fn color_mix_green_blue_t75() {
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
fn color_mix_green_blue_t100() {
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
fn color_mix_green_yellow_t00() {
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
fn color_mix_green_yellow_t25() {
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
fn color_mix_green_yellow_t50() {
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
fn color_mix_green_yellow_t75() {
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
fn color_mix_green_yellow_t100() {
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
fn color_mix_green_cyan_t00() {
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
fn color_mix_green_cyan_t25() {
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
fn color_mix_green_cyan_t50() {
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
fn color_mix_green_cyan_t75() {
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
fn color_mix_green_cyan_t100() {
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
fn color_mix_green_magenta_t00() {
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
fn color_mix_green_magenta_t25() {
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
fn color_mix_green_magenta_t50() {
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
fn color_mix_green_magenta_t75() {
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
fn color_mix_green_magenta_t100() {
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
fn color_mix_green_gray_t00() {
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
fn color_mix_green_gray_t25() {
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
fn color_mix_green_gray_t50() {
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
fn color_mix_green_gray_t75() {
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
fn color_mix_green_gray_t100() {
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
fn color_mix_green_silver_t00() {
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
fn color_mix_green_silver_t25() {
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
fn color_mix_green_silver_t50() {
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
fn color_mix_green_silver_t75() {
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
fn color_mix_green_silver_t100() {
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
fn color_mix_green_maroon_t00() {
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
fn color_mix_green_maroon_t25() {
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
fn color_mix_green_maroon_t50() {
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
fn color_mix_green_maroon_t75() {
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
fn color_mix_green_maroon_t100() {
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
fn color_mix_green_olive_t00() {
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
fn color_mix_green_olive_t25() {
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
fn color_mix_green_olive_t50() {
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
fn color_mix_green_olive_t75() {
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
fn color_mix_green_olive_t100() {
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
fn color_mix_green_lime_t00() {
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
fn color_mix_green_lime_t25() {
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
fn color_mix_green_lime_t50() {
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
fn color_mix_green_lime_t75() {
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
fn color_mix_green_lime_t100() {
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
fn color_mix_green_aqua_t00() {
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
fn color_mix_green_aqua_t25() {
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
fn color_mix_green_aqua_t50() {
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
fn color_mix_green_aqua_t75() {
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
fn color_mix_green_aqua_t100() {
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
fn color_mix_green_teal_t00() {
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
fn color_mix_green_teal_t25() {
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
fn color_mix_green_teal_t50() {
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
fn color_mix_green_teal_t75() {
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
fn color_mix_green_teal_t100() {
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
fn color_mix_green_navy_t00() {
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
fn color_mix_green_navy_t25() {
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
fn color_mix_green_navy_t50() {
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
fn color_mix_green_navy_t75() {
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
fn color_mix_green_navy_t100() {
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
fn color_mix_green_purple_t00() {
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
fn color_mix_green_purple_t25() {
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
fn color_mix_green_purple_t50() {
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
fn color_mix_green_purple_t75() {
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
fn color_mix_green_purple_t100() {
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
fn color_mix_green_fuchsia_t00() {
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
fn color_mix_green_fuchsia_t25() {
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
fn color_mix_green_fuchsia_t50() {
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
fn color_mix_green_fuchsia_t75() {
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
fn color_mix_green_fuchsia_t100() {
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
fn color_mix_green_orange_t00() {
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
fn color_mix_green_orange_t25() {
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
fn color_mix_green_orange_t50() {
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
fn color_mix_green_orange_t75() {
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
fn color_mix_green_orange_t100() {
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
fn color_mix_green_coral_t00() {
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
fn color_mix_green_coral_t25() {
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
fn color_mix_green_coral_t50() {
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
fn color_mix_green_coral_t75() {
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
fn color_mix_green_coral_t100() {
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
fn color_mix_green_brown_t00() {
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
fn color_mix_green_brown_t25() {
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
fn color_mix_green_brown_t50() {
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
fn color_mix_green_brown_t75() {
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
fn color_mix_green_brown_t100() {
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
fn color_mix_green_gold_t00() {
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
fn color_mix_green_gold_t25() {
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
fn color_mix_green_gold_t50() {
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
fn color_mix_green_gold_t75() {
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
fn color_mix_green_gold_t100() {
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
fn color_mix_green_pink_t00() {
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
fn color_mix_green_pink_t25() {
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
fn color_mix_green_pink_t50() {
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
fn color_mix_green_pink_t75() {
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
fn color_mix_green_pink_t100() {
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
fn color_mix_green_indigo_t00() {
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
fn color_mix_green_indigo_t25() {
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
fn color_mix_green_indigo_t50() {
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
fn color_mix_green_indigo_t75() {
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
fn color_mix_green_indigo_t100() {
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
fn color_mix_green_violet_t00() {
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
fn color_mix_green_violet_t25() {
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
fn color_mix_green_violet_t50() {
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
fn color_mix_green_violet_t75() {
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
fn color_mix_green_violet_t100() {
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
fn color_mix_green_tan_t00() {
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
fn color_mix_green_tan_t25() {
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
fn color_mix_green_tan_t50() {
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
fn color_mix_green_tan_t75() {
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
fn color_mix_green_tan_t100() {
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
fn color_mix_green_salmon_t00() {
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
fn color_mix_green_salmon_t25() {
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
fn color_mix_green_salmon_t50() {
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
fn color_mix_green_salmon_t75() {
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
fn color_mix_green_salmon_t100() {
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
fn color_mix_green_khaki_t00() {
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
fn color_mix_green_khaki_t25() {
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
fn color_mix_green_khaki_t50() {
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
fn color_mix_green_khaki_t75() {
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
fn color_mix_green_khaki_t100() {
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
fn color_mix_green_plum_t00() {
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
fn color_mix_green_plum_t25() {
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
fn color_mix_green_plum_t50() {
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
fn color_mix_green_plum_t75() {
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
fn color_mix_green_plum_t100() {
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
fn color_mix_green_orchid_t00() {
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
fn color_mix_green_orchid_t25() {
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
fn color_mix_green_orchid_t50() {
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
fn color_mix_green_orchid_t75() {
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
fn color_mix_green_orchid_t100() {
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
fn color_mix_green_crimson_t00() {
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
fn color_mix_green_crimson_t25() {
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
fn color_mix_green_crimson_t50() {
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
fn color_mix_green_crimson_t75() {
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
fn color_mix_green_crimson_t100() {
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
fn color_mix_green_darkblue_t00() {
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
fn color_mix_green_darkblue_t25() {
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
fn color_mix_green_darkblue_t50() {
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
fn color_mix_green_darkblue_t75() {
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
fn color_mix_green_darkblue_t100() {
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
fn color_mix_blue_transparent_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_transparent_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_transparent_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_transparent_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_transparent_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_black_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_black_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_black_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_black_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_black_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_white_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_white_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_white_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_white_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_white_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_red_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_red_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_red_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_red_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_red_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_green_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_green_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_green_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_green_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_green_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_blue_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_blue_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_blue_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_blue_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_blue_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_yellow_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_yellow_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_yellow_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_yellow_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_yellow_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_cyan_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_cyan_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_cyan_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_cyan_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_cyan_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_magenta_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_magenta_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_magenta_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_magenta_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_magenta_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_gray_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_gray_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_gray_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_gray_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_gray_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_silver_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_silver_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_silver_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_silver_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_silver_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_maroon_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_maroon_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_maroon_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_maroon_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_maroon_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_olive_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_olive_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_olive_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_olive_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_olive_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_lime_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_lime_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_lime_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_lime_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_lime_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_aqua_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_aqua_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_aqua_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_aqua_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_aqua_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_teal_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_teal_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_teal_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_teal_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_teal_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_navy_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_navy_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_navy_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_navy_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_navy_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_purple_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_purple_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_purple_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_purple_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_purple_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_fuchsia_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_fuchsia_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_fuchsia_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_fuchsia_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_fuchsia_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_orange_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_orange_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_orange_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_orange_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_orange_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_coral_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_coral_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_coral_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_coral_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_coral_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_brown_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_brown_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_brown_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_brown_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_brown_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_gold_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_gold_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_gold_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_gold_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_gold_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_pink_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_pink_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_pink_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_pink_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_pink_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_indigo_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_indigo_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_indigo_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_indigo_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_indigo_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_violet_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_violet_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_violet_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_violet_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_violet_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_tan_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_tan_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_tan_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_tan_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_tan_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_salmon_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_salmon_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_salmon_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_salmon_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_salmon_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_khaki_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_khaki_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_khaki_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_khaki_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_khaki_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_plum_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_plum_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_plum_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_plum_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_plum_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_orchid_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_orchid_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_orchid_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_orchid_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_orchid_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_crimson_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_crimson_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_crimson_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_crimson_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_crimson_t100() {
    let a = 4278190335u32;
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
fn color_mix_blue_darkblue_t00() {
    let a = 4278190335u32;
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
fn color_mix_blue_darkblue_t25() {
    let a = 4278190335u32;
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
fn color_mix_blue_darkblue_t50() {
    let a = 4278190335u32;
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
fn color_mix_blue_darkblue_t75() {
    let a = 4278190335u32;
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
fn color_mix_blue_darkblue_t100() {
    let a = 4278190335u32;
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
fn color_mix_yellow_transparent_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_transparent_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_transparent_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_transparent_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_transparent_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_black_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_black_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_black_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_black_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_black_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_white_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_white_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_white_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_white_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_white_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_red_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_red_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_red_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_red_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_red_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_green_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_green_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_green_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_green_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_green_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_blue_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_blue_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_blue_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_blue_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_blue_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_yellow_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_yellow_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_yellow_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_yellow_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_yellow_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_cyan_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_cyan_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_cyan_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_cyan_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_cyan_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_magenta_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_magenta_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_magenta_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_magenta_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_magenta_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_gray_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_gray_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_gray_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_gray_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_gray_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_silver_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_silver_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_silver_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_silver_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_silver_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_maroon_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_maroon_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_maroon_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_maroon_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_maroon_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_olive_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_olive_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_olive_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_olive_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_olive_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_lime_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_lime_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_lime_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_lime_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_lime_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_aqua_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_aqua_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_aqua_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_aqua_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_aqua_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_teal_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_teal_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_teal_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_teal_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_teal_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_navy_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_navy_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_navy_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_navy_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_navy_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_purple_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_purple_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_purple_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_purple_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_purple_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_fuchsia_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_fuchsia_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_fuchsia_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_fuchsia_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_fuchsia_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_orange_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_orange_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_orange_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_orange_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_orange_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_coral_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_coral_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_coral_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_coral_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_coral_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_brown_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_brown_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_brown_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_brown_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_brown_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_gold_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_gold_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_gold_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_gold_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_gold_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_pink_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_pink_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_pink_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_pink_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_pink_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_indigo_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_indigo_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_indigo_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_indigo_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_indigo_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_violet_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_violet_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_violet_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_violet_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_violet_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_tan_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_tan_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_tan_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_tan_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_tan_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_salmon_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_salmon_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_salmon_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_salmon_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_salmon_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_khaki_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_khaki_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_khaki_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_khaki_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_khaki_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_plum_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_plum_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_plum_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_plum_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_plum_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_orchid_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_orchid_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_orchid_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_orchid_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_orchid_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_crimson_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_crimson_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_crimson_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_crimson_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_crimson_t100() {
    let a = 4294967040u32;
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
fn color_mix_yellow_darkblue_t00() {
    let a = 4294967040u32;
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
fn color_mix_yellow_darkblue_t25() {
    let a = 4294967040u32;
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
fn color_mix_yellow_darkblue_t50() {
    let a = 4294967040u32;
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
fn color_mix_yellow_darkblue_t75() {
    let a = 4294967040u32;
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
fn color_mix_yellow_darkblue_t100() {
    let a = 4294967040u32;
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
fn color_mix_cyan_transparent_t00() {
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
fn color_mix_cyan_transparent_t25() {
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
fn color_mix_cyan_transparent_t50() {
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
fn color_mix_cyan_transparent_t75() {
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
fn color_mix_cyan_transparent_t100() {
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
fn color_mix_cyan_black_t00() {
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
fn color_mix_cyan_black_t25() {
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
fn color_mix_cyan_black_t50() {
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
fn color_mix_cyan_black_t75() {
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
fn color_mix_cyan_black_t100() {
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
fn color_mix_cyan_white_t00() {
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
fn color_mix_cyan_white_t25() {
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
fn color_mix_cyan_white_t50() {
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
fn color_mix_cyan_white_t75() {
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
fn color_mix_cyan_white_t100() {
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
fn color_mix_cyan_red_t00() {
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
fn color_mix_cyan_red_t25() {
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
fn color_mix_cyan_red_t50() {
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
fn color_mix_cyan_red_t75() {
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
fn color_mix_cyan_red_t100() {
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
fn color_mix_cyan_green_t00() {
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
fn color_mix_cyan_green_t25() {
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
fn color_mix_cyan_green_t50() {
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
fn color_mix_cyan_green_t75() {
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
fn color_mix_cyan_green_t100() {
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
fn color_mix_cyan_blue_t00() {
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
fn color_mix_cyan_blue_t25() {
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
fn color_mix_cyan_blue_t50() {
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
fn color_mix_cyan_blue_t75() {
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
fn color_mix_cyan_blue_t100() {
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
fn color_mix_cyan_yellow_t00() {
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
fn color_mix_cyan_yellow_t25() {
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
fn color_mix_cyan_yellow_t50() {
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
fn color_mix_cyan_yellow_t75() {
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
fn color_mix_cyan_yellow_t100() {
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
fn color_mix_cyan_cyan_t00() {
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
fn color_mix_cyan_cyan_t25() {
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
fn color_mix_cyan_cyan_t50() {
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
fn color_mix_cyan_cyan_t75() {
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
fn color_mix_cyan_cyan_t100() {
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
fn color_mix_cyan_magenta_t00() {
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
fn color_mix_cyan_magenta_t25() {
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
fn color_mix_cyan_magenta_t50() {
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
fn color_mix_cyan_magenta_t75() {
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
fn color_mix_cyan_magenta_t100() {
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
fn color_mix_cyan_gray_t00() {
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
fn color_mix_cyan_gray_t25() {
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
fn color_mix_cyan_gray_t50() {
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
fn color_mix_cyan_gray_t75() {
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
fn color_mix_cyan_gray_t100() {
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
fn color_mix_cyan_silver_t00() {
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
fn color_mix_cyan_silver_t25() {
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
fn color_mix_cyan_silver_t50() {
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
fn color_mix_cyan_silver_t75() {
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
fn color_mix_cyan_silver_t100() {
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
fn color_mix_cyan_maroon_t00() {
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
fn color_mix_cyan_maroon_t25() {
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
fn color_mix_cyan_maroon_t50() {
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
fn color_mix_cyan_maroon_t75() {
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
fn color_mix_cyan_maroon_t100() {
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
fn color_mix_cyan_olive_t00() {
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
fn color_mix_cyan_olive_t25() {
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
fn color_mix_cyan_olive_t50() {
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
fn color_mix_cyan_olive_t75() {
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
fn color_mix_cyan_olive_t100() {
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
fn color_mix_cyan_lime_t00() {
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
fn color_mix_cyan_lime_t25() {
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
fn color_mix_cyan_lime_t50() {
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
fn color_mix_cyan_lime_t75() {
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
fn color_mix_cyan_lime_t100() {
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
fn color_mix_cyan_aqua_t00() {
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
fn color_mix_cyan_aqua_t25() {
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
fn color_mix_cyan_aqua_t50() {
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
fn color_mix_cyan_aqua_t75() {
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
fn color_mix_cyan_aqua_t100() {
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
fn color_mix_cyan_teal_t00() {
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
fn color_mix_cyan_teal_t25() {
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
fn color_mix_cyan_teal_t50() {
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
fn color_mix_cyan_teal_t75() {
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
fn color_mix_cyan_teal_t100() {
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
fn color_mix_cyan_navy_t00() {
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
fn color_mix_cyan_navy_t25() {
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
fn color_mix_cyan_navy_t50() {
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
fn color_mix_cyan_navy_t75() {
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
fn color_mix_cyan_navy_t100() {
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
fn color_mix_cyan_purple_t00() {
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
fn color_mix_cyan_purple_t25() {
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
fn color_mix_cyan_purple_t50() {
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
fn color_mix_cyan_purple_t75() {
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
fn color_mix_cyan_purple_t100() {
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
fn color_mix_cyan_fuchsia_t00() {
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
fn color_mix_cyan_fuchsia_t25() {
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
fn color_mix_cyan_fuchsia_t50() {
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
fn color_mix_cyan_fuchsia_t75() {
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
fn color_mix_cyan_fuchsia_t100() {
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
fn color_mix_cyan_orange_t00() {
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
fn color_mix_cyan_orange_t25() {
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
fn color_mix_cyan_orange_t50() {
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
fn color_mix_cyan_orange_t75() {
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
fn color_mix_cyan_orange_t100() {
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
fn color_mix_cyan_coral_t00() {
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
fn color_mix_cyan_coral_t25() {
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
fn color_mix_cyan_coral_t50() {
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
fn color_mix_cyan_coral_t75() {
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
fn color_mix_cyan_coral_t100() {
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
fn color_mix_cyan_brown_t00() {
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
fn color_mix_cyan_brown_t25() {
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
fn color_mix_cyan_brown_t50() {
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
fn color_mix_cyan_brown_t75() {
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
fn color_mix_cyan_brown_t100() {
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
fn color_mix_cyan_gold_t00() {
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
fn color_mix_cyan_gold_t25() {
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
fn color_mix_cyan_gold_t50() {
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
fn color_mix_cyan_gold_t75() {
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
fn color_mix_cyan_gold_t100() {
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
fn color_mix_cyan_pink_t00() {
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
fn color_mix_cyan_pink_t25() {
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
fn color_mix_cyan_pink_t50() {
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
fn color_mix_cyan_pink_t75() {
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
fn color_mix_cyan_pink_t100() {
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
fn color_mix_cyan_indigo_t00() {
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
fn color_mix_cyan_indigo_t25() {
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
fn color_mix_cyan_indigo_t50() {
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
fn color_mix_cyan_indigo_t75() {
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
fn color_mix_cyan_indigo_t100() {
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
fn color_mix_cyan_violet_t00() {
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
fn color_mix_cyan_violet_t25() {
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
fn color_mix_cyan_violet_t50() {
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
fn color_mix_cyan_violet_t75() {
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
fn color_mix_cyan_violet_t100() {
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
fn color_mix_cyan_tan_t00() {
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
fn color_mix_cyan_tan_t25() {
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
fn color_mix_cyan_tan_t50() {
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
fn color_mix_cyan_tan_t75() {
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
fn color_mix_cyan_tan_t100() {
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
fn color_mix_cyan_salmon_t00() {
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
fn color_mix_cyan_salmon_t25() {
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
fn color_mix_cyan_salmon_t50() {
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
fn color_mix_cyan_salmon_t75() {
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
fn color_mix_cyan_salmon_t100() {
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
fn color_mix_cyan_khaki_t00() {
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
fn color_mix_cyan_khaki_t25() {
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
fn color_mix_cyan_khaki_t50() {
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
fn color_mix_cyan_khaki_t75() {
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
fn color_mix_cyan_khaki_t100() {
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
fn color_mix_cyan_plum_t00() {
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
fn color_mix_cyan_plum_t25() {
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
fn color_mix_cyan_plum_t50() {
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
fn color_mix_cyan_plum_t75() {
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
fn color_mix_cyan_plum_t100() {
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
fn color_mix_cyan_orchid_t00() {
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
fn color_mix_cyan_orchid_t25() {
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
fn color_mix_cyan_orchid_t50() {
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
fn color_mix_cyan_orchid_t75() {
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
fn color_mix_cyan_orchid_t100() {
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
fn color_mix_cyan_crimson_t00() {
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
fn color_mix_cyan_crimson_t25() {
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
fn color_mix_cyan_crimson_t50() {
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
fn color_mix_cyan_crimson_t75() {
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
fn color_mix_cyan_crimson_t100() {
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
fn color_mix_cyan_darkblue_t00() {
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
fn color_mix_cyan_darkblue_t25() {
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
fn color_mix_cyan_darkblue_t50() {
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
fn color_mix_cyan_darkblue_t75() {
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
fn color_mix_cyan_darkblue_t100() {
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
fn color_mix_magenta_transparent_t00() {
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
fn color_mix_magenta_transparent_t25() {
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
fn color_mix_magenta_transparent_t50() {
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
fn color_mix_magenta_transparent_t75() {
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
fn color_mix_magenta_transparent_t100() {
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
fn color_mix_magenta_black_t00() {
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
fn color_mix_magenta_black_t25() {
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
fn color_mix_magenta_black_t50() {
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
fn color_mix_magenta_black_t75() {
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
fn color_mix_magenta_black_t100() {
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
fn color_mix_magenta_white_t00() {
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
fn color_mix_magenta_white_t25() {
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
fn color_mix_magenta_white_t50() {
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
fn color_mix_magenta_white_t75() {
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
fn color_mix_magenta_white_t100() {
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
fn color_mix_magenta_red_t00() {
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
fn color_mix_magenta_red_t25() {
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
fn color_mix_magenta_red_t50() {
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
fn color_mix_magenta_red_t75() {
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
fn color_mix_magenta_red_t100() {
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
fn color_mix_magenta_green_t00() {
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
fn color_mix_magenta_green_t25() {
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
fn color_mix_magenta_green_t50() {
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
fn color_mix_magenta_green_t75() {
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
fn color_mix_magenta_green_t100() {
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
fn color_mix_magenta_blue_t00() {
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
fn color_mix_magenta_blue_t25() {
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
fn color_mix_magenta_blue_t50() {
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
fn color_mix_magenta_blue_t75() {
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
fn color_mix_magenta_blue_t100() {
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

#[test]
fn color_mix_magenta_yellow_t00() {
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
fn color_mix_magenta_yellow_t25() {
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
fn color_mix_magenta_yellow_t50() {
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
fn color_mix_magenta_yellow_t75() {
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
fn color_mix_magenta_yellow_t100() {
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
fn color_mix_magenta_cyan_t00() {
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
fn color_mix_magenta_cyan_t25() {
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
fn color_mix_magenta_cyan_t50() {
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
fn color_mix_magenta_cyan_t75() {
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
fn color_mix_magenta_cyan_t100() {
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
fn color_mix_magenta_magenta_t00() {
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
fn color_mix_magenta_magenta_t25() {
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
fn color_mix_magenta_magenta_t50() {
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
fn color_mix_magenta_magenta_t75() {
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
fn color_mix_magenta_magenta_t100() {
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
fn color_mix_magenta_gray_t00() {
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
fn color_mix_magenta_gray_t25() {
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
fn color_mix_magenta_gray_t50() {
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
fn color_mix_magenta_gray_t75() {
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
fn color_mix_magenta_gray_t100() {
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
fn color_mix_magenta_silver_t00() {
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
fn color_mix_magenta_silver_t25() {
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
fn color_mix_magenta_silver_t50() {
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
fn color_mix_magenta_silver_t75() {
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
fn color_mix_magenta_silver_t100() {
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
fn color_mix_magenta_maroon_t00() {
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
fn color_mix_magenta_maroon_t25() {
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
fn color_mix_magenta_maroon_t50() {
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
fn color_mix_magenta_maroon_t75() {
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
fn color_mix_magenta_maroon_t100() {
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
fn color_mix_magenta_olive_t00() {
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
fn color_mix_magenta_olive_t25() {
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
fn color_mix_magenta_olive_t50() {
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
fn color_mix_magenta_olive_t75() {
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
fn color_mix_magenta_olive_t100() {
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
fn color_mix_magenta_lime_t00() {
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
fn color_mix_magenta_lime_t25() {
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
fn color_mix_magenta_lime_t50() {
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
fn color_mix_magenta_lime_t75() {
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
fn color_mix_magenta_lime_t100() {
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
fn color_mix_magenta_aqua_t00() {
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
fn color_mix_magenta_aqua_t25() {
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
fn color_mix_magenta_aqua_t50() {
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
fn color_mix_magenta_aqua_t75() {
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
fn color_mix_magenta_aqua_t100() {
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
fn color_mix_magenta_teal_t00() {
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
fn color_mix_magenta_teal_t25() {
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
fn color_mix_magenta_teal_t50() {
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
fn color_mix_magenta_teal_t75() {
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
fn color_mix_magenta_teal_t100() {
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
fn color_mix_magenta_navy_t00() {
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
fn color_mix_magenta_navy_t25() {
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
fn color_mix_magenta_navy_t50() {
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
fn color_mix_magenta_navy_t75() {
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
fn color_mix_magenta_navy_t100() {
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
fn color_mix_magenta_purple_t00() {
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
fn color_mix_magenta_purple_t25() {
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
fn color_mix_magenta_purple_t50() {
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
fn color_mix_magenta_purple_t75() {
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
fn color_mix_magenta_purple_t100() {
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
fn color_mix_magenta_fuchsia_t00() {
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
fn color_mix_magenta_fuchsia_t25() {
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
fn color_mix_magenta_fuchsia_t50() {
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
fn color_mix_magenta_fuchsia_t75() {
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
fn color_mix_magenta_fuchsia_t100() {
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
fn color_mix_magenta_orange_t00() {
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
fn color_mix_magenta_orange_t25() {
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
fn color_mix_magenta_orange_t50() {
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
fn color_mix_magenta_orange_t75() {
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
fn color_mix_magenta_orange_t100() {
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
fn color_mix_magenta_coral_t00() {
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
fn color_mix_magenta_coral_t25() {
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
fn color_mix_magenta_coral_t50() {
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
fn color_mix_magenta_coral_t75() {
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
fn color_mix_magenta_coral_t100() {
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
fn color_mix_magenta_brown_t00() {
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
fn color_mix_magenta_brown_t25() {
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
fn color_mix_magenta_brown_t50() {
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
fn color_mix_magenta_brown_t75() {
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
fn color_mix_magenta_brown_t100() {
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
fn color_mix_magenta_gold_t00() {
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
fn color_mix_magenta_gold_t25() {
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
fn color_mix_magenta_gold_t50() {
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
fn color_mix_magenta_gold_t75() {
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
fn color_mix_magenta_gold_t100() {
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
fn color_mix_magenta_pink_t00() {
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
fn color_mix_magenta_pink_t25() {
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
fn color_mix_magenta_pink_t50() {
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
fn color_mix_magenta_pink_t75() {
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
fn color_mix_magenta_pink_t100() {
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
fn color_mix_magenta_indigo_t00() {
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
fn color_mix_magenta_indigo_t25() {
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
fn color_mix_magenta_indigo_t50() {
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
fn color_mix_magenta_indigo_t75() {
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
fn color_mix_magenta_indigo_t100() {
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
fn color_mix_magenta_violet_t00() {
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
fn color_mix_magenta_violet_t25() {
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
fn color_mix_magenta_violet_t50() {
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
fn color_mix_magenta_violet_t75() {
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
fn color_mix_magenta_violet_t100() {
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
fn color_mix_magenta_tan_t00() {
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
fn color_mix_magenta_tan_t25() {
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
fn color_mix_magenta_tan_t50() {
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
fn color_mix_magenta_tan_t75() {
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
fn color_mix_magenta_tan_t100() {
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
fn color_mix_magenta_salmon_t00() {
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
fn color_mix_magenta_salmon_t25() {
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
fn color_mix_magenta_salmon_t50() {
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
fn color_mix_magenta_salmon_t75() {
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
fn color_mix_magenta_salmon_t100() {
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
fn color_mix_magenta_khaki_t00() {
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
fn color_mix_magenta_khaki_t25() {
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
fn color_mix_magenta_khaki_t50() {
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
fn color_mix_magenta_khaki_t75() {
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
fn color_mix_magenta_khaki_t100() {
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
fn color_mix_magenta_plum_t00() {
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
fn color_mix_magenta_plum_t25() {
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
fn color_mix_magenta_plum_t50() {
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
fn color_mix_magenta_plum_t75() {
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
fn color_mix_magenta_plum_t100() {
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
fn color_mix_magenta_orchid_t00() {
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
fn color_mix_magenta_orchid_t25() {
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
fn color_mix_magenta_orchid_t50() {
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
fn color_mix_magenta_orchid_t75() {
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
fn color_mix_magenta_orchid_t100() {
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
fn color_mix_magenta_crimson_t00() {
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
fn color_mix_magenta_crimson_t25() {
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
fn color_mix_magenta_crimson_t50() {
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
fn color_mix_magenta_crimson_t75() {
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
fn color_mix_magenta_crimson_t100() {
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
fn color_mix_magenta_darkblue_t00() {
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
fn color_mix_magenta_darkblue_t25() {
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
fn color_mix_magenta_darkblue_t50() {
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
fn color_mix_magenta_darkblue_t75() {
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
fn color_mix_magenta_darkblue_t100() {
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
fn color_mix_gray_transparent_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_transparent_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_transparent_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_transparent_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_transparent_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_black_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_black_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_black_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_black_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_black_t100() {
    let a = 4286611584u32;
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
fn color_mix_gray_white_t00() {
    let a = 4286611584u32;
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
fn color_mix_gray_white_t25() {
    let a = 4286611584u32;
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
fn color_mix_gray_white_t50() {
    let a = 4286611584u32;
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
fn color_mix_gray_white_t75() {
    let a = 4286611584u32;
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
fn color_mix_gray_white_t100() {
    let a = 4286611584u32;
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
