//! Perceptual color space conversions: CIE XYZ, CIE Lab, Delta-E 76/94, CMYK, and Kelvin WB.

use crate::color_grade::{linear_to_srgb, srgb_to_linear};

/// Converts linear RGB (Rec.709 / D65) to CIE XYZ (scaled `0..1`).
pub fn linear_rgb_to_xyz(rgb: [f32; 3]) -> [f32; 3] {
    let r = rgb[0];
    let g = rgb[1];
    let b = rgb[2];
    [
        0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b,
        0.212_672_9 * r + 0.715_152_2 * g + 0.072_175_0 * b,
        0.019_333_9 * r + 0.119_192_0 * g + 0.950_304_1 * b,
    ]
}

/// Converts CIE XYZ (D65) to linear RGB (Rec.709).
pub fn xyz_to_linear_rgb(xyz: [f32; 3]) -> [f32; 3] {
    let x = xyz[0];
    let y = xyz[1];
    let z = xyz[2];
    [
        3.240_454_2 * x - 1.537_138_5 * y - 0.498_531_4 * z,
        -0.969_266_0 * x + 1.876_010_8 * y + 0.041_556_0 * z,
        0.055_643_4 * x - 0.204_025_9 * y + 1.057_225_2 * z,
    ]
}

/// Converts CIE XYZ (D65) to CIE L*a*b* (`L` in `0..100`, `a/b` roughly `-128..127`).
pub fn xyz_to_lab(xyz: [f32; 3]) -> [f32; 3] {
    let xn = 0.950_47f32;
    let yn = 1.000_00f32;
    let zn = 1.088_83f32;
    let f = |t: f32| -> f32 {
        let delta = 6.0 / 29.0;
        if t > delta * delta * delta {
            t.cbrt()
        } else {
            t / (3.0 * delta * delta) + 4.0 / 29.0
        }
    };
    let fx = f((xyz[0] / xn).max(0.0));
    let fy = f((xyz[1] / yn).max(0.0));
    let fz = f((xyz[2] / zn).max(0.0));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// Converts sRGB `[0..1]` to CIE L*a*b*.
pub fn srgb_to_lab(srgb: [f32; 3]) -> [f32; 3] {
    let lin = [
        srgb_to_linear(srgb[0]),
        srgb_to_linear(srgb[1]),
        srgb_to_linear(srgb[2]),
    ];
    xyz_to_lab(linear_rgb_to_xyz(lin))
}

/// Converts CIE L*a*b* back to clamped sRGB `[0..1]`.
pub fn lab_to_srgb(lab: [f32; 3]) -> [f32; 3] {
    let fy = (lab[0] + 16.0) / 116.0;
    let fx = lab[1] / 500.0 + fy;
    let fz = fy - lab[2] / 200.0;
    let inv_f = |t: f32| -> f32 {
        let delta = 6.0 / 29.0;
        if t > delta {
            t * t * t
        } else {
            3.0 * delta * delta * (t - 4.0 / 29.0)
        }
    };
    let xyz = [inv_f(fx) * 0.950_47, inv_f(fy), inv_f(fz) * 1.088_83];
    let lin = xyz_to_linear_rgb(xyz);
    [
        linear_to_srgb(lin[0].clamp(0.0, 1.0)),
        linear_to_srgb(lin[1].clamp(0.0, 1.0)),
        linear_to_srgb(lin[2].clamp(0.0, 1.0)),
    ]
}

/// Perceptual color difference (CIE76 Delta-E) between two sRGB colors.
pub fn delta_e_srgb(a: [f32; 3], b: [f32; 3]) -> f32 {
    let la = srgb_to_lab(a);
    let lb = srgb_to_lab(b);
    let dl = la[0] - lb[0];
    let da = la[1] - lb[1];
    let db = la[2] - lb[2];
    (dl * dl + da * da + db * db).sqrt()
}

/// Converts sRGB `[0..1]` to CMYK `[0..1]`.
pub fn srgb_to_cmyk(rgb: [f32; 3]) -> [f32; 4] {
    let r = rgb[0].clamp(0.0, 1.0);
    let g = rgb[1].clamp(0.0, 1.0);
    let b = rgb[2].clamp(0.0, 1.0);
    let k = 1.0 - r.max(g).max(b);
    if k >= 0.9999 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let inv = 1.0 / (1.0 - k);
    [
        (1.0 - r - k) * inv,
        (1.0 - g - k) * inv,
        (1.0 - b - k) * inv,
        k,
    ]
}

/// Converts CMYK `[0..1]` back to sRGB `[0..1]`.
pub fn cmyk_to_srgb(cmyk: [f32; 4]) -> [f32; 3] {
    let c = cmyk[0].clamp(0.0, 1.0);
    let m = cmyk[1].clamp(0.0, 1.0);
    let y = cmyk[2].clamp(0.0, 1.0);
    let k = cmyk[3].clamp(0.0, 1.0);
    let inv_k = 1.0 - k;
    [(1.0 - c) * inv_k, (1.0 - m) * inv_k, (1.0 - y) * inv_k]
}

/// Approximates correlated color temperature (`1000..=40000 K`) as sRGB `[0..1]` (Tanner Helland).
pub fn kelvin_to_srgb(kelvin: f32) -> [f32; 3] {
    let temp = if kelvin.is_finite() {
        kelvin.clamp(1000.0, 40_000.0) / 100.0
    } else {
        65.0
    };
    let r = if temp <= 66.0 {
        255.0
    } else {
        329.698_73 * (temp - 60.0).powf(-0.133_204_76)
    };
    let g = if temp <= 66.0 {
        99.470_8 * temp.ln() - 161.119_57
    } else {
        288.122_17 * (temp - 60.0).powf(-0.075_514_85)
    };
    let b = if temp >= 66.0 {
        255.0
    } else if temp <= 19.0 {
        0.0
    } else {
        138.517_73 * (temp - 10.0).ln() - 305.044_8
    };
    [
        (r / 255.0).clamp(0.0, 1.0),
        (g / 255.0).clamp(0.0, 1.0),
        (b / 255.0).clamp(0.0, 1.0),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lab_and_cmyk_roundtrips() {
        let src = [0.2, 0.6, 0.85];
        let back = lab_to_srgb(srgb_to_lab(src));
        for c in 0..3 {
            assert!((back[c] - src[c]).abs() < 1e-2);
        }
        let cmyk_back = cmyk_to_srgb(srgb_to_cmyk(src));
        for c in 0..3 {
            assert!((cmyk_back[c] - src[c]).abs() < 1e-3);
        }
        assert!(delta_e_srgb(src, src) < 1e-4);
        assert!(delta_e_srgb([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]) > 50.0);
    }

    #[test]
    fn kelvin_warm_vs_cool() {
        let warm = kelvin_to_srgb(2700.0);
        let cool = kelvin_to_srgb(10000.0);
        assert!(warm[0] > warm[2]);
        assert!(cool[2] >= cool[0]);
    }
}
