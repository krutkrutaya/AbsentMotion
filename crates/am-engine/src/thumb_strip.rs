//! Timeline thumbnail strip planner and RGBA filmstrip packing helpers.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbSlot {
    pub index: usize,
    pub time_ms: u64,
    pub x_offset: u32,
    pub width: u32,
    pub height: u32,
}

/// Plans evenly distributed thumbnail slots across a clip of `duration_ms`.
pub fn plan_thumb_strip(
    clip_start_ms: u64,
    duration_ms: u64,
    strip_width_px: u32,
    thumb_h: u32,
    aspect: f32,
) -> Vec<ThumbSlot> {
    if duration_ms == 0 || strip_width_px == 0 || thumb_h == 0 {
        return Vec::new();
    }
    let asp = if aspect.is_finite() && aspect > 0.1 {
        aspect.clamp(0.25, 4.0)
    } else {
        16.0 / 9.0
    };
    let thumb_w = ((thumb_h as f32 * asp).round() as u32).clamp(16, 512);
    let count = ((strip_width_px + thumb_w - 1) / thumb_w).clamp(1, 256) as usize;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let frac = if count == 1 {
            0.0
        } else {
            i as f64 / (count - 1) as f64
        };
        let time_ms = clip_start_ms.saturating_add((duration_ms as f64 * frac).round() as u64);
        out.push(ThumbSlot {
            index: i,
            time_ms,
            x_offset: (i as u32).saturating_mul(thumb_w),
            width: thumb_w,
            height: thumb_h,
        });
    }
    out
}

/// Blits an RGBA8 thumbnail into a horizontal filmstrip buffer at `dst_x`.
pub fn blit_thumb_into_strip(
    strip: &mut [u8],
    strip_w: u32,
    strip_h: u32,
    thumb: &[u8],
    thumb_w: u32,
    thumb_h: u32,
    dst_x: u32,
) {
    let copy_h = strip_h.min(thumb_h) as usize;
    let avail_w = strip_w.saturating_sub(dst_x).min(thumb_w) as usize;
    if copy_h == 0 || avail_w == 0 {
        return;
    }
    for y in 0..copy_h {
        let src_start = y * (thumb_w as usize) * 4;
        let dst_start = (y * (strip_w as usize) + dst_x as usize) * 4;
        let bytes = avail_w * 4;
        if src_start + bytes <= thumb.len() && dst_start + bytes <= strip.len() {
            strip[dst_start..dst_start + bytes]
                .copy_from_slice(&thumb[src_start..src_start + bytes]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_expected_slots() {
        let slots = plan_thumb_strip(1000, 4000, 320, 45, 16.0 / 9.0);
        assert_eq!(slots.len(), 4);
        assert_eq!(slots[0].time_ms, 1000);
        assert_eq!(slots.last().unwrap().time_ms, 5000);
    }

    #[test]
    fn blit_copies_into_expected_offset() {
        let mut strip = vec![0u8; 8 * 2 * 4];
        let thumb = vec![255u8; 2 * 2 * 4];
        blit_thumb_into_strip(&mut strip, 8, 2, &thumb, 2, 2, 4);
        assert_eq!(strip[4 * 4], 255);
        assert_eq!(strip[0], 0);
    }
}
