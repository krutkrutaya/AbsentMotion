//! Lightweight statistics and signal smoothing helpers for motion tracking and audio metrics.

pub fn mean(values: &[f32]) -> f32 {
    let mut sum = 0.0f64;
    let mut count = 0usize;
    for &v in values {
        if v.is_finite() {
            sum += v as f64;
            count += 1;
        }
    }
    if count == 0 {
        0.0
    } else {
        (sum / count as f64) as f32
    }
}

pub fn variance(values: &[f32]) -> f32 {
    let m = mean(values) as f64;
    let mut sum_sq = 0.0f64;
    let mut count = 0usize;
    for &v in values {
        if v.is_finite() {
            let d = v as f64 - m;
            sum_sq += d * d;
            count += 1;
        }
    }
    if count == 0 {
        0.0
    } else {
        (sum_sq / count as f64) as f32
    }
}

pub fn std_dev(values: &[f32]) -> f32 {
    variance(values).max(0.0).sqrt()
}

pub fn median(values: &[f32]) -> f32 {
    let mut finite: Vec<f32> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if finite.is_empty() {
        return 0.0;
    }
    finite.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mid = finite.len() / 2;
    if finite.len() % 2 == 1 {
        finite[mid]
    } else {
        (finite[mid - 1] + finite[mid]) * 0.5
    }
}

/// Applies an exponential moving average (EMA) across `values`.
pub fn ema_smooth(values: &[f32], alpha: f32) -> Vec<f32> {
    if values.is_empty() {
        return Vec::new();
    }
    let a = if alpha.is_finite() {
        alpha.clamp(0.01, 1.0)
    } else {
        0.2
    };
    let mut out = Vec::with_capacity(values.len());
    let mut state = if values[0].is_finite() {
        values[0]
    } else {
        0.0
    };
    for &v in values {
        let x = if v.is_finite() { v } else { state };
        state = state + a * (x - state);
        out.push(state);
    }
    out
}

/// Computes ordinary least squares linear regression `(slope, intercept)` over `(x, y)` pairs.
pub fn linear_regression(points: &[(f32, f32)]) -> Option<(f32, f32)> {
    let n = points.len() as f64;
    if points.len() < 2 {
        return None;
    }
    let mut sx = 0.0f64;
    let mut sy = 0.0f64;
    let mut sxy = 0.0f64;
    let mut sxx = 0.0f64;
    for &(x, y) in points {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        let xd = x as f64;
        let yd = y as f64;
        sx += xd;
        sy += yd;
        sxy += xd * yd;
        sxx += xd * xd;
    }
    let denom = n * sxx - sx * sx;
    if denom.abs() <= 1e-10 {
        return None;
    }
    let slope = (n * sxy - sx * sy) / denom;
    let intercept = (sy - slope * sx) / n;
    Some((slope as f32, intercept as f32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_regression() {
        let vals = [1.0, 2.0, 3.0, 4.0, 5.0];
        assert!((mean(&vals) - 3.0).abs() < 1e-4);
        assert!((median(&vals) - 3.0).abs() < 1e-4);
        let (m, b) = linear_regression(&[(0.0, 2.0), (1.0, 4.0), (2.0, 6.0)]).unwrap();
        assert!((m - 2.0).abs() < 1e-4 && (b - 2.0).abs() < 1e-4);
    }
}
