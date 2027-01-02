//! Audio DSP effects rack operating in-place on finite `f32` PCM buffers.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/audio/`.

/// Individual audio processing effect node.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AudioEffect {
    /// Linear gain multiplier (clamped to `[0.0, 8.0]`).
    Gain { linear: f32 },
    /// Soft limiter clamping output to `[-ceiling, ceiling]`.
    Limiter { ceiling: f32 },
    /// One-pole low-pass filter (`alpha` in `(0.0, 1.0]`).
    LowPass { alpha: f32 },
    /// One-pole high-pass filter (`alpha` in `(0.0, 1.0)`).
    HighPass { alpha: f32 },
    /// Linear fade-in / fade-out envelope over sample counts.
    Fade {
        fade_in_samples: usize,
        fade_out_samples: usize,
    },
    /// Simple single-tap feedback echo.
    Echo {
        delay_samples: usize,
        feedback: f32,
        mix: f32,
    },
}

/// Convert decibels to a linear gain factor (bounded to `[0.0, 8.0]`).
pub fn db_to_linear(db: f32) -> f32 {
    if !db.is_finite() {
        return 1.0;
    }
    10.0f32.powf(db.clamp(-96.0, 18.0) / 20.0).clamp(0.0, 8.0)
}

/// Apply one [`AudioEffect`] in-place on mono `f32` samples.
pub fn apply_effect(samples: &mut [f32], effect: AudioEffect) {
    if samples.is_empty() {
        return;
    }
    match effect {
        AudioEffect::Gain { linear } => {
            let g = if linear.is_finite() {
                linear.clamp(0.0, 8.0)
            } else {
                1.0
            };
            for s in samples {
                *s = sanitize(*s * g);
            }
        }
        AudioEffect::Limiter { ceiling } => {
            let c = if ceiling.is_finite() {
                ceiling.clamp(0.01, 1.0)
            } else {
                1.0
            };
            for s in samples {
                *s = sanitize(*s).clamp(-c, c);
            }
        }
        AudioEffect::LowPass { alpha } => {
            let a = if alpha.is_finite() {
                alpha.clamp(0.001, 1.0)
            } else {
                0.25
            };
            let mut prev = sanitize(samples[0]);
            for s in samples {
                let x = sanitize(*s);
                prev += a * (x - prev);
                *s = prev;
            }
        }
        AudioEffect::HighPass { alpha } => {
            let a = if alpha.is_finite() {
                alpha.clamp(0.001, 0.999)
            } else {
                0.9
            };
            let mut prev_in = sanitize(samples[0]);
            let mut prev_out = 0.0f32;
            for s in samples {
                let x = sanitize(*s);
                let y = a * (prev_out + x - prev_in);
                prev_in = x;
                prev_out = y;
                *s = sanitize(y);
            }
        }
        AudioEffect::Fade {
            fade_in_samples,
            fade_out_samples,
        } => {
            let len = samples.len();
            let fin = fade_in_samples.min(len);
            let fout = fade_out_samples.min(len);
            for (i, s) in samples.iter_mut().enumerate() {
                let mut env = 1.0f32;
                if fin > 0 && i < fin {
                    env *= i as f32 / fin as f32;
                }
                if fout > 0 && i >= len - fout {
                    env *= (len - 1 - i) as f32 / fout as f32;
                }
                *s = sanitize(*s * env);
            }
        }
        AudioEffect::Echo {
            delay_samples,
            feedback,
            mix,
        } => {
            let delay = delay_samples.min(96_000);
            if delay == 0 {
                return;
            }
            let fb = if feedback.is_finite() {
                feedback.clamp(0.0, 0.95)
            } else {
                0.35
            };
            let wet = if mix.is_finite() {
                mix.clamp(0.0, 1.0)
            } else {
                0.3
            };
            let mut buf = vec![0.0f32; delay];
            let mut idx = 0usize;
            for s in samples {
                let dry = sanitize(*s);
                let delayed = buf[idx];
                buf[idx] = (dry + delayed * fb).clamp(-2.0, 2.0);
                idx = (idx + 1) % delay;
                *s = sanitize(dry * (1.0 - wet) + delayed * wet);
            }
        }
    }
}

/// Ordered chain of audio effects processed sequentially.
#[derive(Debug, Clone, Default)]
pub struct AudioFxRack {
    effects: Vec<AudioEffect>,
}

impl AudioFxRack {
    /// Create an empty FX rack.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append an effect to the chain.
    pub fn push(&mut self, effect: AudioEffect) {
        self.effects.push(effect);
    }

    /// Process a mono PCM buffer through every effect in order.
    pub fn process(&self, samples: &mut [f32]) {
        for &fx in &self.effects {
            apply_effect(samples, fx);
        }
    }

    /// Number of effects in the rack.
    pub fn len(&self) -> usize {
        self.effects.len()
    }

    /// Whether the rack has no effects.
    pub fn is_empty(&self) -> bool {
        self.effects.is_empty()
    }
}

fn sanitize(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fx_rack_gain_limit_fade_and_nan_safety() {
        let mut pcm = vec![0.5, f32::NAN, 1.0, 0.8, 0.4];
        let mut rack = AudioFxRack::new();
        rack.push(AudioEffect::Gain {
            linear: db_to_linear(6.0),
        });
        rack.push(AudioEffect::Limiter { ceiling: 0.9 });
        rack.push(AudioEffect::Fade {
            fade_in_samples: 2,
            fade_out_samples: 2,
        });
        rack.process(&mut pcm);
        assert!(pcm.iter().all(|v| v.is_finite() && v.abs() <= 0.9001));
        assert_eq!(pcm[0], 0.0);
        assert_eq!(pcm[4], 0.0);
    }
}
