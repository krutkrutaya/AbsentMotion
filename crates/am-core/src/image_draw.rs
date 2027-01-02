//! Software RGBA8 drawing primitives: lines, circles, triangles, rects, flood fill, and blit.

/// Blends a single straight-alpha RGBA8 pixel onto `buf` at `(x, y)`.
#[inline]
pub fn blend_pixel(buf: &mut [u8], w: u32, h: u32, x: i32, y: i32, color: [u8; 4]) {
    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
        return;
    }
    let idx = ((y as u32 * w + x as u32) * 4) as usize;
    if idx + 4 > buf.len() {
        return;
    }
    let sa = color[3] as u32;
    if sa == 0 {
        return;
    }
    if sa == 255 {
        buf[idx..idx + 4].copy_from_slice(&color);
        return;
    }
    let inv = 255 - sa;
    for c in 0..3 {
        buf[idx + c] =
            ((color[c] as u32 * sa + buf[idx + c] as u32 * inv + 127) / 255).min(255) as u8;
    }
    buf[idx + 3] = (sa + (buf[idx + 3] as u32 * inv + 127) / 255).min(255) as u8;
}

/// Draws a Bresenham integer line from `(x0, y0)` to `(x1, y1)`.
pub fn draw_line(
    buf: &mut [u8],
    w: u32,
    h: u32,
    mut x0: i32,
    mut y0: i32,
    x1: i32,
    y1: i32,
    color: [u8; 4],
) {
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut steps = 0usize;
    let max_steps = (w as usize + h as usize + 16).min(32_768);

    while steps < max_steps {
        blend_pixel(buf, w, h, x0, y0, color);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
        steps += 1;
    }
}

/// Draws a filled axis-aligned rectangle.
pub fn fill_rect(buf: &mut [u8], w: u32, h: u32, x: i32, y: i32, rw: i32, rh: i32, color: [u8; 4]) {
    if rw <= 0 || rh <= 0 {
        return;
    }
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = x.saturating_add(rw).min(w as i32);
    let y1 = y.saturating_add(rh).min(h as i32);
    for py in y0..y1 {
        for px in x0..x1 {
            blend_pixel(buf, w, h, px, py, color);
        }
    }
}

/// Draws a stroked rectangle outline of thickness 1px.
pub fn stroke_rect(
    buf: &mut [u8],
    w: u32,
    h: u32,
    x: i32,
    y: i32,
    rw: i32,
    rh: i32,
    color: [u8; 4],
) {
    if rw <= 0 || rh <= 0 {
        return;
    }
    let x1 = x.saturating_add(rw - 1);
    let y1 = y.saturating_add(rh - 1);
    draw_line(buf, w, h, x, y, x1, y, color);
    draw_line(buf, w, h, x, y1, x1, y1, color);
    draw_line(buf, w, h, x, y, x, y1, color);
    draw_line(buf, w, h, x1, y, x1, y1, color);
}

/// Draws a filled circle using squared-distance clipping.
pub fn fill_circle(buf: &mut [u8], w: u32, h: u32, cx: i32, cy: i32, r: i32, color: [u8; 4]) {
    if r <= 0 {
        return;
    }
    let r2 = (r as i64) * (r as i64);
    let y0 = (cy - r).max(0);
    let y1 = (cy + r).min(h as i32 - 1);
    let x0 = (cx - r).max(0);
    let x1 = (cx + r).min(w as i32 - 1);
    for py in y0..=y1 {
        let dy = (py - cy) as i64;
        for px in x0..=x1 {
            let dx = (px - cx) as i64;
            if dx * dx + dy * dy <= r2 {
                blend_pixel(buf, w, h, px, py, color);
            }
        }
    }
}

/// Draws a filled triangle using edge functions.
pub fn fill_triangle(
    buf: &mut [u8],
    w: u32,
    h: u32,
    a: [f32; 2],
    b: [f32; 2],
    c: [f32; 2],
    color: [u8; 4],
) {
    let min_x = a[0].min(b[0]).min(c[0]).floor().max(0.0) as i32;
    let max_x = a[0].max(b[0]).max(c[0]).ceil().min(w as f32 - 1.0) as i32;
    let min_y = a[1].min(b[1]).min(c[1]).floor().max(0.0) as i32;
    let max_y = a[1].max(b[1]).max(c[1]).ceil().min(h as f32 - 1.0) as i32;

    let edge = |p0: [f32; 2], p1: [f32; 2], p: [f32; 2]| {
        (p[0] - p0[0]) * (p1[1] - p0[1]) - (p[1] - p0[1]) * (p1[0] - p0[0])
    };
    let area = edge(a, b, c);
    if area.abs() <= 1e-4 {
        return;
    }
    let sign = area.signum();

    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let p = [px as f32 + 0.5, py as f32 + 0.5];
            let w0 = edge(b, c, p) * sign;
            let w1 = edge(c, a, p) * sign;
            let w2 = edge(a, b, p) * sign;
            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                blend_pixel(buf, w, h, px, py, color);
            }
        }
    }
}

/// Iterative bounded 4-neighbor flood fill replacing pixels within `tolerance` of seed color.
pub fn flood_fill(
    buf: &mut [u8],
    w: u32,
    h: u32,
    seed_x: u32,
    seed_y: u32,
    replacement: [u8; 4],
    tolerance: u8,
) -> usize {
    if seed_x >= w || seed_y >= h || buf.len() < (w as usize * h as usize * 4) {
        return 0;
    }
    let si = ((seed_y * w + seed_x) * 4) as usize;
    let target = [buf[si], buf[si + 1], buf[si + 2], buf[si + 3]];
    if target == replacement {
        return 0;
    }
    let tol = tolerance as u16;
    let matches = |px: &[u8]| -> bool {
        px[0].abs_diff(target[0]) as u16 <= tol
            && px[1].abs_diff(target[1]) as u16 <= tol
            && px[2].abs_diff(target[2]) as u16 <= tol
            && px[3].abs_diff(target[3]) as u16 <= tol
    };
    let mut visited = vec![false; (w as usize) * (h as usize)];
    let mut stack = vec![(seed_x, seed_y)];
    let mut filled = 0usize;
    let max_pixels = (w as usize) * (h as usize);

    while let Some((x, y)) = stack.pop() {
        let p = (y * w + x) as usize;
        if visited[p] {
            continue;
        }
        visited[p] = true;
        let idx = p * 4;
        if !matches(&buf[idx..idx + 4]) {
            continue;
        }
        buf[idx..idx + 4].copy_from_slice(&replacement);
        filled += 1;
        if filled >= max_pixels {
            break;
        }
        if x > 0 {
            stack.push((x - 1, y));
        }
        if x + 1 < w {
            stack.push((x + 1, y));
        }
        if y > 0 {
            stack.push((x, y - 1));
        }
        if y + 1 < h {
            stack.push((x, y + 1));
        }
    }
    filled
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draw_shapes_and_flood_fill() {
        let mut buf = vec![0u8; 20 * 20 * 4];
        fill_rect(&mut buf, 20, 20, 2, 2, 6, 6, [255, 0, 0, 255]);
        assert_eq!(buf[((4 * 20 + 4) * 4) as usize], 255);
        let filled = flood_fill(&mut buf, 20, 20, 4, 4, [0, 255, 0, 255], 0);
        assert_eq!(filled, 36);
        fill_circle(&mut buf, 20, 20, 14, 14, 3, [0, 0, 255, 255]);
        assert_eq!(buf[((14 * 20 + 14) * 4 + 2) as usize], 255);
    }
}
