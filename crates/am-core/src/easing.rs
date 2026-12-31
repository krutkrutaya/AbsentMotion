#[derive(Clone, Debug, PartialEq)]
pub enum Easing {
    Linear,
    CubicBezier(f64, f64, f64, f64),
    Bounce(f64, f64),
    Elastic(f64, f64, f64, f64),
    Step(f64, f64),
    ElasticStep(f64, f64),
    Cyclic(Vec<f64>),
    Random(Vec<f64>),
    Hold,
    Reverse(Box<Easing>),
}

impl Easing {
    pub fn parse(text: Option<&str>) -> Easing {
        let Some(raw) = text else {
            return Easing::Linear;
        };
        let mut words: Vec<&str> = raw.split_whitespace().collect();
        if words.is_empty() {
            return Easing::Linear;
        }
        let mut reverse = false;
        while let Some(first) = words.first().copied() {
            match first {
                "local" => {
                    words.remove(0);
                }
                "reverse" => {
                    reverse = true;
                    words.remove(0);
                }
                _ => break,
            }
        }
        if words.is_empty() {
            return Easing::Linear;
        }
        let kind = words.remove(0);
        let numbers: Vec<f64> = words.iter().filter_map(|w| w.parse::<f64>().ok()).collect();
        let inner = match kind {
            "linear" => Easing::Linear,
            "hold" => Easing::Hold,
            "cubicBezier" if numbers.len() >= 4 => {
                Easing::CubicBezier(numbers[0], numbers[1], numbers[2], numbers[3])
            }
            "bounce" if numbers.len() >= 2 => Easing::Bounce(numbers[0], numbers[1]),
            "elastic" if numbers.len() >= 4 => {
                Easing::Elastic(numbers[0], numbers[1], numbers[2], numbers[3])
            }
            "step" if numbers.len() >= 2 => Easing::Step(numbers[0], numbers[1]),
            "elasticStep" if numbers.len() >= 2 => Easing::ElasticStep(numbers[0], numbers[1]),
            "cyclic" if !numbers.is_empty() => Easing::Cyclic(numbers),
            "random" if !numbers.is_empty() => Easing::Random(numbers),
            _ => Easing::Linear,
        };
        if reverse {
            Easing::Reverse(Box::new(inner))
        } else {
            inner
        }
    }

    pub fn at(&self, u: f32) -> f32 {
        let x = if u.is_finite() {
            u as f64
        } else if u > 0.0 {
            1.0
        } else {
            0.0
        };
        match self {
            Easing::Linear => x as f32,
            Easing::Hold => 0.0,
            Easing::CubicBezier(x1, y1, x2, y2) => cubic_bezier(*x1, *y1, *x2, *y2, x) as f32,
            Easing::Reverse(inner) => 1.0 - inner.at(1.0 - x as f32),
            Easing::Bounce(a, b) => {
                let t = x;
                let n1 = 7.5625;
                let d1 = 2.75;
                let amplitude = if a.is_finite() && *a > 0.0 { *a } else { 0.3 };
                let decay = if b.is_finite() && *b > 0.0 { *b } else { 0.8 };
                let base = if t < 1.0 / d1 {
                    n1 * t * t
                } else if t < 2.0 / d1 {
                    let t = t - 1.5 / d1;
                    n1 * t * t + 0.75
                } else if t < 2.5 / d1 {
                    let t = t - 2.25 / d1;
                    n1 * t * t + 0.9375
                } else {
                    let t = t - 2.625 / d1;
                    n1 * t * t + 0.984375
                };
                (base * (1.0 - amplitude) + (1.0 - (1.0 - t).powf(1.0 / decay)) * amplitude)
                    .clamp(-10.0, 10.0) as f32
            }
            Easing::Elastic(a, b, c, d) => {
                let t = x.clamp(0.0, 1.0);
                let amplitude = if a.is_finite() && *a > 0.0 { *a } else { 0.25 };
                let period = if b.is_finite() && *b > 0.0 { *b } else { 1.0 };
                let decay = if c.is_finite() && *c > 0.0 { *c } else { 0.5 };
                let shift = if d.is_finite() { *d } else { 1.0 };
                let value = 1.0
                    - (1.0 - t).powf(decay)
                        * (shift * std::f64::consts::TAU * (t - 1.0) / period).cos();
                (t + (value - t) * amplitude).clamp(-10.0, 10.0) as f32
            }
            Easing::Step(a, b) => {
                let steps = a.max(1.0).round();
                let start = b.clamp(0.0, 1.0);
                let v = ((x * steps).floor() / steps).clamp(0.0, 1.0);
                (start + v * (1.0 - start)) as f32
            }
            Easing::ElasticStep(a, b) => {
                let steps = a.max(1.0).round();
                let strength = if b.is_finite() { *b } else { 0.5 };
                let v = (x * steps).floor() / steps;
                let wave = (v * std::f64::consts::TAU).sin() * strength;
                (v + wave * (1.0 - v)).clamp(-10.0, 10.0) as f32
            }
            Easing::Cyclic(p) => {
                let amp = p.first().copied().unwrap_or(0.2857);
                let cycles = p.get(1).copied().unwrap_or(1.0).max(1.0);
                let phase = x * cycles;
                let wave = (phase * std::f64::consts::TAU).sin() * amp;
                (wave + 0.5).clamp(-10.0, 10.0) as f32
            }
            Easing::Random(p) => {
                let seed = p.iter().sum::<f64>().abs() + x * 13.37;
                let frac = seed.fract().abs();
                frac as f32
            }
        }
    }
}

fn bezier_at(a: f64, b: f64, s: f64) -> f64 {
    let c1 = 3.0 * a;
    let c2 = 3.0 * (b - a) - c1;
    let c3 = 1.0 - c1 - c2;
    ((c3 * s + c2) * s + c1) * s
}

fn bezier_slope(a: f64, b: f64, s: f64) -> f64 {
    let c1 = 3.0 * a;
    let c2 = 3.0 * (b - a) - c1;
    let c3 = 1.0 - c1 - c2;
    (3.0 * c3 * s + 2.0 * c2) * s + c1
}

pub fn cubic_bezier(x1: f64, y1: f64, x2: f64, y2: f64, u: f64) -> f64 {
    let cx1 = x1.clamp(0.0, 1.0);
    let cx2 = x2.clamp(0.0, 1.0);
    if u <= 0.0 {
        return u
            * (if cx1 > 0.0 {
                y1 / cx1
            } else if y1 == 0.0 && cx2 > 0.0 {
                y2 / cx2
            } else {
                0.0
            });
    }
    if u >= 1.0 {
        return 1.0
            + (u - 1.0)
                * (if cx2 < 1.0 {
                    (y2 - 1.0) / (cx2 - 1.0)
                } else if y2 == 1.0 && cx1 < 1.0 {
                    (y1 - 1.0) / (cx1 - 1.0)
                } else {
                    0.0
                });
    }
    let mut s = u;
    let mut found = false;
    for _ in 0..8 {
        let miss = bezier_at(cx1, cx2, s) - u;
        if miss.abs() < 1e-5 {
            found = s >= 0.0 && s <= 1.0;
            break;
        }
        let slope = bezier_slope(cx1, cx2, s);
        if slope.abs() < 1e-6 {
            break;
        }
        s -= miss / slope;
    }
    if !found {
        let mut lo = 0.0;
        let mut hi = 1.0;
        for _ in 0..60 {
            s = (lo + hi) / 2.0;
            if bezier_at(cx1, cx2, s) < u {
                lo = s;
            } else {
                hi = s;
            }
        }
    }
    bezier_at(y1, y2, s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_and_cubic_bezier_hit_expected_points() {
        let linear = Easing::parse(Some("linear"));
        assert!((linear.at(0.25) - 0.25).abs() < 1e-6);
        let ease = Easing::parse(Some("cubicBezier 0.42 0 0.58 1"));
        assert!(ease.at(0.0).abs() < 1e-4);
        assert!((ease.at(1.0) - 1.0).abs() < 1e-4);
        assert!((ease.at(0.5) - 0.5).abs() < 1e-3);
        assert!(ease.at(0.25) < 0.25);
    }

    #[test]
    fn reverse_flips_values_and_hold_keeps_start() {
        let rev = Easing::parse(Some("reverse cubicBezier 0.42 0 0.58 1"));
        let fwd = Easing::parse(Some("cubicBezier 0.42 0 0.58 1"));
        assert!((rev.at(0.25) - (1.0 - fwd.at(0.75))).abs() < 1e-5);
        assert_eq!(Easing::parse(Some("hold")).at(0.9), 0.0);
    }
}
