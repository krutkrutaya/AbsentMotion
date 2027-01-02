//! Iterative radix-2 Cooley-Tukey FFT, Hann windowing, and log-frequency spectrum bands.

use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Complex {
    pub re: f32,
    pub im: f32,
}

impl Complex {
    #[inline]
    pub fn mag(self) -> f32 {
        (self.re * self.re + self.im * self.im).sqrt()
    }
}

/// Applies a Hann window to `samples` into a zero-padded power-of-two complex buffer.
pub fn hann_window_complex(samples: &[f32], fft_size: usize) -> Vec<Complex> {
    let n = fft_size.next_power_of_two().clamp(16, 8192);
    let mut out = vec![Complex::default(); n];
    let copy_len = samples.len().min(n);
    let denom = (copy_len.saturating_sub(1)).max(1) as f32;
    for i in 0..copy_len {
        let s = samples[i];
        let w = 0.5 - 0.5 * (TAU * i as f32 / denom).cos();
        out[i] = Complex {
            re: if s.is_finite() { s * w } else { 0.0 },
            im: 0.0,
        };
    }
    out
}

/// Performs an in-place iterative radix-2 FFT. `buf.len()` must be a power of two.
pub fn fft_in_place(buf: &mut [Complex]) {
    let n = buf.len();
    if n <= 1 || !n.is_power_of_two() {
        return;
    }

    // Bit-reversal permutation.
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            buf.swap(i, j);
        }
    }

    // Butterfly stages.
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let angle_step = -TAU / len as f32;
        for start in (0..n).step_by(len) {
            for k in 0..half {
                let (s, c) = (angle_step * k as f32).sin_cos();
                let u = buf[start + k];
                let t = buf[start + k + half];
                let v = Complex {
                    re: t.re * c - t.im * s,
                    im: t.re * s + t.im * c,
                };
                buf[start + k] = Complex {
                    re: u.re + v.re,
                    im: u.im + v.im,
                };
                buf[start + k + half] = Complex {
                    re: u.re - v.re,
                    im: u.im - v.im,
                };
            }
        }
        len <<= 1;
    }
}

/// Computes normalized magnitude spectrum (`fft_size / 2` bins) for real PCM audio.
pub fn magnitude_spectrum(samples: &[f32], fft_size: usize) -> Vec<f32> {
    let mut buf = hann_window_complex(samples, fft_size);
    let n = buf.len();
    fft_in_place(&mut buf);
    let norm = 2.0 / n as f32;
    buf.into_iter()
        .take(n / 2)
        .map(|c| (c.mag() * norm).clamp(0.0, 1.0))
        .collect()
}

/// Aggregates linear FFT bins into logarithmically spaced visualizer bars.
pub fn spectrum_to_log_bars(spectrum: &[f32], bar_count: usize) -> Vec<f32> {
    if spectrum.is_empty() || bar_count == 0 {
        return Vec::new();
    }
    let bars = bar_count.clamp(1, 256);
    let max_bin = spectrum.len() as f32;
    let mut out = Vec::with_capacity(bars);
    for b in 0..bars {
        let f0 = (b as f32 / bars as f32).powf(2.0);
        let f1 = ((b + 1) as f32 / bars as f32).powf(2.0);
        let i0 = (f0 * max_bin).floor() as usize;
        let i1 = ((f1 * max_bin).ceil() as usize)
            .max(i0 + 1)
            .min(spectrum.len());
        let peak = spectrum[i0..i1].iter().copied().fold(0.0f32, f32::max);
        out.push(peak.clamp(0.0, 1.0));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fft_detects_sine_peak_bin() {
        let sr = 1024.0;
        let freq = 64.0;
        let sig: Vec<f32> = (0..1024)
            .map(|i| (TAU * freq * i as f32 / sr).sin())
            .collect();
        let spec = magnitude_spectrum(&sig, 1024);
        let (peak_bin, _) = spec
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
            .unwrap();
        assert!((peak_bin as i32 - 64).abs() <= 1);
        assert_eq!(spectrum_to_log_bars(&spec, 16).len(), 16);
    }
}
