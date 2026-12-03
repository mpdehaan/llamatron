// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of the tape saturator (.claude/notes/synthesis/TAPE.md, 13): a gentle compressor, a bump in the bass, a soft
//! curve between an emphasis of the treble and its inverse, and a top that closes as the level rises.

use std::f64::consts::TAU;

use rmpv::Value;

use super::names;
use crate::dsp::first_order_shelf::{FirstOrderShelf, ShelfCorners};
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::saturation::{soft_limit, SmoothTanh};
use crate::dsp::{flushed, Biquad, DECIBELS_A_DECADE, DECIBEL_BASE};
use crate::protocol::values::number;

const TENTHS: f64 = 10.0;
const SETTING_TOP: f64 = 10.0;
const MOST_DRIVE_DECIBELS: f64 = 26.0;
const LEAST_DRIVE: f64 = 0.35;
/// The level whose loudness the drive leaves alone.
const REFERENCE: f64 = 0.3;
const EMPHASIS_HERTZ: f64 = 2_200.0;
/// The curve's lean with no bias, and what the bias adds or takes.
const LEAN: f64 = 0.1;
const MOST_LEAN: f64 = 0.45;
const BIAS_DRIVE_DECIBELS: f64 = 4.0;
const DC_HERTZ: f64 = 5.0;
const TOP_HERTZ: f64 = 18_000.0;
/// How many octaves a whole bias lowers the top by.
const BIAS_TOP_OCTAVES: f64 = 1.3;
const CLOSING: f64 = 1.6;
const CLOSING_ATTACK_SECONDS: f64 = 0.003;
const CLOSING_RELEASE_SECONDS: f64 = 0.1;
const BUMP_QUALITY: f64 = 1.0;
/// How loud the bump's own band may grow before it saturates.
const BUMP_HEADROOM: f64 = 0.8;
const THRESHOLD_DECIBELS: f64 = -22.0;
const KNEE_DECIBELS: f64 = 14.0;
const DETECTOR_SECONDS: f64 = 0.02;
const GLUE_ATTACK_SECONDS: f64 = 0.02;
const GLUE_RELEASE_SECONDS: f64 = 0.2;
const LEAST_POWER: f64 = 1e-9;
/// How many samples the slow parts are worked out once for.
const CONTROL_SAMPLES: usize = 16;

pub struct TapeSaturator {
    glue: Glue,
    bump: Bump,
    emphasis: FirstOrderShelf,
    inverse: FirstOrderShelf,
    curve: Curve,
    top: Top,
}

/// The compressor.
struct Glue {
    /// How much less of each decibel over the threshold comes out.
    slope: f64,
    makeup_decibels: f64,
    power: f64,
    power_share: f64,
    reduction: f64,
    attack_share: f64,
    release_share: f64,
    gain: f64,
    gain_step: f64,
    until_worked_out: usize,
}

struct Bump {
    band: Biquad,
    amount: f64,
}

struct Curve {
    drive: f64,
    lean: f64,
    level: f64,
    smooth: SmoothTanh,
    blocker: OnePoleHighpass,
}

/// The top of the band, which closes as the level rises.
struct Top {
    hertz: f64,
    closing: f64,
    level: f64,
    attack_share: f64,
    release_share: f64,
    share: f64,
    state: f64,
    until_worked_out: usize,
    rate: f64,
}

fn gain_of(decibels: f64) -> f64 {
    DECIBEL_BASE.powf(decibels / DECIBELS_A_DECADE)
}

/// How much of the way a one-pole goes over some samples.
fn share_over(samples: f64, seconds: f64, rate: f64) -> f64 {
    1.0 - (-samples / (seconds * rate)).exp()
}

impl TapeSaturator {
    pub fn compiled(spec: &Value, rate: f64) -> TapeSaturator {
        let of = |key: &str| number(spec, key, 0.0);
        let bias = (of(names::BIAS) / SETTING_TOP).clamp(-1.0, 1.0);
        let drive = of(names::DRIVE).clamp(0.0, 1.0);
        let corners = ShelfCorners {
            zero_hertz: EMPHASIS_HERTZ,
            pole_hertz: EMPHASIS_HERTZ * gain_of(of(names::SOFT_TOP)),
        };
        TapeSaturator {
            glue: Glue::new(of(names::GLUE).clamp(0.0, 1.0), rate),
            bump: Bump {
                band: Biquad::band_pass(of(names::BUMP_HERTZ).max(1.0), BUMP_QUALITY, rate),
                amount: gain_of(of(names::BUMP) / TENTHS) - 1.0,
            },
            emphasis: FirstOrderShelf::new(corners, rate),
            inverse: FirstOrderShelf::new(corners.turned_round(), rate),
            curve: Curve::new(drive, bias, rate),
            top: Top::new(drive, bias, rate),
        }
    }

    pub fn reset(&mut self) {
        self.glue.power = 0.0;
        self.bump.band.reset();
        self.emphasis.reset();
        self.inverse.reset();
        self.curve.smooth = SmoothTanh::default();
        self.top.level = 0.0;
        self.top.state = 0.0;
    }

    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        let glued = self.glue.process(input);
        let bumped = self.bump.process(glued);
        let lifted = self.emphasis.process(bumped);
        let curved = self.curve.process(lifted);
        let restored = self.inverse.process(curved);
        self.top.process(restored)
    }
}

impl Glue {
    fn new(amount: f64, rate: f64) -> Glue {
        // A whole amount is two to one.
        let slope = amount / 2.0;
        let control = CONTROL_SAMPLES as f64;
        let reference = DECIBELS_A_DECADE * REFERENCE.log10();
        Glue {
            slope,
            makeup_decibels: (reference - THRESHOLD_DECIBELS).max(0.0) * slope,
            power: 0.0,
            power_share: share_over(1.0, DETECTOR_SECONDS, rate),
            reduction: 0.0,
            attack_share: share_over(control, GLUE_ATTACK_SECONDS, rate),
            release_share: share_over(control, GLUE_RELEASE_SECONDS, rate),
            gain: 1.0,
            gain_step: 0.0,
            until_worked_out: 0,
        }
    }

    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        if self.slope == 0.0 {
            return input;
        }
        self.power = flushed(self.power + (input * input - self.power) * self.power_share);
        if self.until_worked_out == 0 {
            self.until_worked_out = CONTROL_SAMPLES;
            self.work_out();
        }
        self.until_worked_out -= 1;
        self.gain += self.gain_step;
        input * self.gain
    }

    fn work_out(&mut self) {
        let level = DECIBELS_A_DECADE / 2.0 * self.power.max(LEAST_POWER).log10();
        let wanted = self.slope * over_the_knee(level - THRESHOLD_DECIBELS);
        let share = if wanted > self.reduction {
            self.attack_share
        } else {
            self.release_share
        };
        self.reduction += (wanted - self.reduction) * share;
        let target = gain_of(self.makeup_decibels - self.reduction);
        self.gain_step = (target - self.gain) / CONTROL_SAMPLES as f64;
    }
}

/// How many decibels over the threshold count, round the knee.
fn over_the_knee(over: f64) -> f64 {
    let half = KNEE_DECIBELS / 2.0;
    if over <= -half {
        0.0
    } else if over >= half {
        over
    } else {
        (over + half) * (over + half) / (2.0 * KNEE_DECIBELS)
    }
}

impl Bump {
    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        let band = self.band.process(input);
        self.band.flush();
        input + self.amount * BUMP_HEADROOM * soft_limit(band / BUMP_HEADROOM)
    }
}

impl Curve {
    fn new(drive: f64, bias: f64, rate: f64) -> Curve {
        let decibels = MOST_DRIVE_DECIBELS * drive - BIAS_DRIVE_DECIBELS * bias;
        let drive = LEAST_DRIVE * gain_of(decibels);
        let lean = LEAN + MOST_LEAN * (-bias).max(0.0);
        // The level that a sine of the reference comes out at.
        let at_reference = (drive * REFERENCE).tanh() / REFERENCE;
        Curve {
            drive,
            lean,
            level: 1.0 / at_reference,
            smooth: SmoothTanh::default(),
            blocker: OnePoleHighpass::new(DC_HERTZ, rate),
        }
    }

    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        let bent = self.smooth.process(input * self.drive + self.lean) - self.lean.tanh();
        self.blocker.process(bent) * self.level
    }
}

impl Top {
    fn new(drive: f64, bias: f64, rate: f64) -> Top {
        let control = CONTROL_SAMPLES as f64;
        let hertz = TOP_HERTZ * (-BIAS_TOP_OCTAVES * bias.max(0.0)).exp2();
        Top {
            hertz,
            closing: CLOSING * drive,
            level: 0.0,
            attack_share: share_over(control, CLOSING_ATTACK_SECONDS, rate),
            release_share: share_over(control, CLOSING_RELEASE_SECONDS, rate),
            share: 1.0 - (-TAU * hertz / rate).exp(),
            state: 0.0,
            until_worked_out: 0,
            rate,
        }
    }

    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        if self.until_worked_out == 0 {
            self.until_worked_out = CONTROL_SAMPLES;
            self.work_out(input.abs());
        }
        self.until_worked_out -= 1;
        self.state = flushed(self.state + (input - self.state) * self.share);
        self.state
    }

    fn work_out(&mut self, heard: f64) {
        let share = if heard > self.level {
            self.attack_share
        } else {
            self.release_share
        };
        self.level += (heard - self.level) * share;
        let closed = self.hertz / (1.0 + self.closing * self.level);
        self.share = 1.0 - (-TAU * closed / self.rate).exp();
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::FRAC_1_SQRT_2;

    use super::*;
    use crate::dsp::testing::{decibels, rms, sine, RATE, SECOND, TENTH_SECOND};

    fn played(pairs: &[(&str, f64)], hertz: f64, level: f64) -> Vec<f32> {
        let bump_hertz = 60.0;
        let mut spec = vec![(Value::from(names::BUMP_HERTZ), Value::from(bump_hertz))];
        for (key, value) in pairs {
            spec.push(((*key).into(), (*value).into()));
        }
        let mut tape = TapeSaturator::compiled(&Value::Map(spec), RATE);
        (0..SECOND)
            .map(|place| tape.process(sine(hertz, level, place)) as f32)
            .collect()
    }

    /// How much louder than it went in a tone comes out, in decibels.
    fn change(pairs: &[(&str, f64)], hertz: f64, level: f64) -> f64 {
        let out = played(pairs, hertz, level);
        let full = FRAC_1_SQRT_2 * level;
        decibels(rms(&out[SECOND / 2..]) / full)
    }

    #[test]
    fn the_drive_leaves_the_loudness_about_as_it_was() {
        let (hertz, near) = (400.0, 2.5);
        let half = 0.5;
        for drive in [0.0, half, 1.0] {
            let moved = change(&[(names::DRIVE, drive)], hertz, REFERENCE);
            assert!(moved.abs() < near, "{drive}: {moved:.2} dB");
        }
    }

    #[test]
    fn a_loud_treble_dulls_and_a_quiet_one_does_not() {
        let settings = [(names::DRIVE, 0.6), (names::SOFT_TOP, 12.0)];
        let (hertz, loud, quiet) = (8_000.0, 0.6, 0.01);
        let dulled = change(&settings, hertz, quiet) - change(&settings, hertz, loud);
        let least = 4.0;
        assert!(dulled > least, "{dulled:.2} dB");
    }

    #[test]
    fn the_bump_lifts_its_own_frequency() {
        let (hertz, quiet) = (60.0, 0.02);
        let most_bump = 30.0;
        let lift = change(&[(names::BUMP, most_bump)], hertz, quiet) - change(&[], hertz, quiet);
        let (least, most) = (2.5, 3.2);
        assert!((least..most).contains(&lift), "{lift:.2} dB");
    }

    #[test]
    fn glue_brings_loud_and_quiet_nearer() {
        let (hertz, loud, quiet) = (400.0, 0.3, 0.1);
        let spread = |glue: f64| {
            let settings = [(names::GLUE, glue)];
            change(&settings, hertz, loud) - change(&settings, hertz, quiet)
        };
        let least = 2.0;
        assert!(spread(0.0) - spread(1.0) > least);
    }

    #[test]
    fn silence_stays_silent_and_a_full_drive_stays_bounded() {
        let settings = [
            (names::DRIVE, 1.0),
            (names::SOFT_TOP, 15.0),
            (names::GLUE, 1.0),
        ];
        let silence = played(&settings, 1.0, 0.0);
        let silent = 1e-6;
        assert!(rms(&silence[TENTH_SECOND..]) < silent);
        let (hertz, most) = (200.0, 2.0);
        let loud = played(&settings, hertz, 1.0);
        assert!(loud.iter().all(|sample| sample.abs() < most));
    }
}
