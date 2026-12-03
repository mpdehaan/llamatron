// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Tape (.claude/notes/synthesis/TAPE.md, 3.7 and 4): the machine's equalization before the tape and its
//! inverse after, the tape's magnetism between them, then the play head's bump and losses.

use std::f64::consts::TAU;

use llamatron_names::spec;
use rmpv::Value;

use super::bump::Bump;
use super::magnetic::Magnetic;
use super::names;
use crate::dsp::first_order_shelf::{FirstOrderShelf, ShelfCorners};
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::oversample::Halfband;
use crate::dsp::{flushed, signed_draw, Biquad, DECIBELS_A_DECADE, DECIBEL_BASE};
use crate::protocol::values::{number, word};

const LEAST_DRIVE_DECIBELS: f64 = -4.0;
const MOST_DRIVE_DECIBELS: f64 = 26.0;
const DC_HERTZ: f64 = 5.0;
/// What holds the rest of the sound below the bass before the tape, so that the bass thickens first.
const BASS: ShelfCorners = ShelfCorners {
    zero_hertz: 190.0,
    pole_hertz: 110.0,
};
/// How fast the loudness is matched, and the power under which it waits.
const MATCH_SECONDS: f64 = 0.8;
const LEAST_POWER: f64 = 1e-7;
const MOST_MATCH: f64 = 8.0;
/// The noise that rides on the sound, and the band that it is in.
const ASPERITY_HERTZ: f64 = 1_800.0;
const ASPERITY_QUALITY: f64 = 0.5;
const ASPERITY_SEED: u64 = 7_919;

/// What a tape's speed decides.
struct Machine {
    /// The treble's lift before the tape, undone after it.
    treble: ShelfCorners,
    /// Where the play head's losses have taken half the power.
    top_hertz: f64,
    bump_hertz: f64,
    asperity: f64,
}

// The bump scales with the speed, as a wavelength at the head does. The equalization's corners are near the standards'
// time constants of 70, 35 and 17.5 microseconds.
const SLOW: Machine = Machine {
    treble: ShelfCorners {
        zero_hertz: 2_300.0,
        pole_hertz: 11_000.0,
    },
    top_hertz: 13_000.0,
    bump_hertz: 34.0,
    asperity: 0.03,
};
const MIDDLE: Machine = Machine {
    treble: ShelfCorners {
        zero_hertz: 3_600.0,
        pole_hertz: 13_000.0,
    },
    top_hertz: 24_000.0,
    bump_hertz: 56.0,
    asperity: 0.02,
};
const FAST: Machine = Machine {
    treble: ShelfCorners {
        zero_hertz: 7_000.0,
        pole_hertz: 18_000.0,
    },
    top_hertz: 60_000.0,
    bump_hertz: 98.0,
    asperity: 0.013,
};

pub struct Tape {
    drive: f64,
    bass: FirstOrderShelf,
    bass_undone: FirstOrderShelf,
    treble: FirstOrderShelf,
    treble_undone: FirstOrderShelf,
    blocker: OnePoleHighpass,
    magnetic: Magnetic,
    outer: Halfband,
    earlier: Halfband,
    matched: Matched,
    bump: Bump,
    top_share: f64,
    top: f64,
    asperity: Asperity,
    /// The plain sound that Mix needs, or none if only the tape is heard.
    plain: Option<Plain>,
}

/// What came out, and what went in as late as it.
#[derive(Clone, Copy)]
pub struct TapeSample {
    pub wet: f64,
    pub dry: f64,
}

/// The sound with only the oversampling's delay.
#[derive(Default)]
struct Plain {
    outer: Halfband,
    earlier: Halfband,
}

/// What keeps the sound as loud as it went in.
struct Matched {
    share: f64,
    before: f64,
    after: f64,
    gain: f64,
}

struct Asperity {
    amount: f64,
    band: Biquad,
    state: u64,
}

impl Tape {
    pub fn compiled(spec: &Value, rate: f64) -> Tape {
        let machine = match word(spec, names::SPEED, names::IPS_15) {
            names::IPS_7 => &SLOW,
            names::IPS_30 => &FAST,
            _ => &MIDDLE,
        };
        let drive = number(spec, names::DRIVE, 0.0).clamp(0.0, 1.0);
        let bump = number(spec, names::BUMP, 0.0).clamp(0.0, 1.0);
        let decibels = LEAST_DRIVE_DECIBELS + (MOST_DRIVE_DECIBELS - LEAST_DRIVE_DECIBELS) * drive;
        Tape {
            drive: DECIBEL_BASE.powf(decibels / DECIBELS_A_DECADE),
            bass: FirstOrderShelf::new(BASS, rate),
            bass_undone: FirstOrderShelf::new(BASS.turned_round(), rate),
            treble: FirstOrderShelf::new(machine.treble, rate),
            treble_undone: FirstOrderShelf::new(machine.treble.turned_round(), rate),
            blocker: OnePoleHighpass::new(DC_HERTZ, rate),
            magnetic: Magnetic::default(),
            outer: Halfband::default(),
            earlier: Halfband::default(),
            matched: Matched {
                share: 1.0 - (-1.0 / (MATCH_SECONDS * rate)).exp(),
                before: 0.0,
                after: 0.0,
                gain: 1.0,
            },
            bump: Bump::new(machine.bump_hertz, bump, rate),
            top_share: 1.0 - (-TAU * machine.top_hertz / rate).exp(),
            top: 0.0,
            asperity: Asperity {
                amount: machine.asperity,
                band: Biquad::band_pass(ASPERITY_HERTZ, ASPERITY_QUALITY, rate),
                state: ASPERITY_SEED,
            },
            plain: (number(spec, spec::MIX, 1.0) < 1.0).then(Plain::default),
        }
    }

    pub fn seed(&mut self, number: u64) {
        self.asperity.state = ASPERITY_SEED + number;
    }

    pub fn reset(&mut self) {
        for shelf in [
            &mut self.bass,
            &mut self.bass_undone,
            &mut self.treble,
            &mut self.treble_undone,
        ] {
            shelf.reset();
        }
        self.magnetic.reset();
        self.outer = Halfband::default();
        self.earlier = Halfband::default();
        if let Some(plain) = self.plain.as_mut() {
            *plain = Plain::default();
        }
        self.bump.reset();
        self.top = 0.0;
    }

    #[inline]
    pub fn process(&mut self, input: f64) -> TapeSample {
        let lifted = self.treble.process(self.bass.process(input)) * self.drive;
        let taped = self.saturated(lifted);
        let restored = self.bass_undone.process(self.treble_undone.process(taped));
        let played = self.blocker.process(restored) / self.drive;
        let level = self.matched.process(input, played);
        let rough = self.asperity.process(level);
        let bumped = self.bump.process(rough);
        self.top = flushed(self.top + (bumped - self.top) * self.top_share);
        TapeSample {
            wet: self.top,
            dry: match self.plain.as_mut() {
                Some(plain) => plain.process(input),
                None => input,
            },
        }
    }

    /// The magnetism, at four times the rate.
    #[inline]
    fn saturated(&mut self, input: f64) -> f64 {
        let (first, second) = self.outer.up(input);
        let first = self.saturated_pair(first);
        let second = self.saturated_pair(second);
        self.outer.down(first, second)
    }

    #[inline]
    fn saturated_pair(&mut self, input: f64) -> f64 {
        let (first, second) = self.earlier.up(input);
        let first = self.magnetic.process(first);
        let second = self.magnetic.process(second);
        self.earlier.down(first, second)
    }
}

impl Plain {
    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        let (first, second) = self.outer.up(input);
        let first = self.pair(first);
        let second = self.pair(second);
        self.outer.down(first, second)
    }

    #[inline]
    fn pair(&mut self, input: f64) -> f64 {
        let (first, second) = self.earlier.up(input);
        self.earlier.down(first, second)
    }
}

impl Matched {
    #[inline]
    fn process(&mut self, before: f64, after: f64) -> f64 {
        self.before = flushed(self.before + (before * before - self.before) * self.share);
        self.after = flushed(self.after + (after * after - self.after) * self.share);
        if self.before > LEAST_POWER && self.after > LEAST_POWER {
            self.gain = (self.before / self.after).sqrt().min(MOST_MATCH);
        }
        after * self.gain
    }
}

impl Asperity {
    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        let noise = signed_draw(&mut self.state, ASPERITY_SEED);
        input * (1.0 + self.amount * self.band.process(noise))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::spectrum::harmonic_decibels;
    use crate::dsp::testing::{decibels, rms, sine, RATE, SECOND, TENTH_SECOND};

    const SPEEDS: [&str; 3] = [names::IPS_7, names::IPS_15, names::IPS_30];
    const LEVELS: [f64; 3] = [0.05, 0.3, 0.8];
    const HEARD_SECONDS: usize = 5;

    fn tape(drive: f64, bump: f64, speed: &str) -> Tape {
        let spec = Value::Map(vec![
            (names::DRIVE.into(), drive.into()),
            (names::BUMP.into(), bump.into()),
            (names::SPEED.into(), speed.into()),
        ]);
        Tape::compiled(&spec, RATE)
    }

    /// The last second of a tone played for some seconds.
    fn played(tape: &mut Tape, hertz: f64, level: f64) -> Vec<f32> {
        let all: Vec<f32> = (0..HEARD_SECONDS * SECOND)
            .map(|place| tape.process(sine(hertz, level, place)).wet as f32)
            .collect();
        all[(HEARD_SECONDS - 1) * SECOND..].to_vec()
    }

    fn change(tape: &mut Tape, hertz: f64, level: f64) -> f64 {
        let full = std::f64::consts::FRAC_1_SQRT_2 * level;
        decibels(rms(&played(tape, hertz, level)) / full)
    }

    #[test]
    fn the_loudness_is_kept_at_every_drive_and_level() {
        let (hertz, near, half) = (700.0, 1.2, 0.5);
        for drive in [0.0, half, 1.0] {
            for level in LEVELS {
                let moved = change(&mut tape(drive, 0.0, names::IPS_15), hertz, level);
                assert!(moved.abs() < near, "{drive} at {level}: {moved:.2} dB");
            }
        }
    }

    #[test]
    fn the_start_is_rich_and_the_least_drive_is_clean() {
        let (hertz, level, half) = (110.0, 0.3, 0.5);
        let third = 3;
        let heard = |drive: f64| {
            let out = played(&mut tape(drive, 0.0, names::IPS_15), hertz, level);
            harmonic_decibels(&out, SECOND, hertz as usize, third)
        };
        let (clean, least, most) = (-34.0, -28.0, -14.0);
        assert!(heard(0.0) < clean, "{}", heard(0.0));
        let rich = heard(half);
        assert!((least..most).contains(&rich), "{rich}");
    }

    #[test]
    fn the_bump_lifts_at_its_speed_and_dips_beside_it() {
        let (quiet, whole) = (0.02, 1.0);
        for (speed, machine) in SPEEDS.iter().zip([&SLOW, &MIDDLE, &FAST]) {
            let response = |hertz: f64| {
                let mut bump = Bump::new(machine.bump_hertz, whole, RATE);
                let out: Vec<f32> = (0..SECOND)
                    .map(|place| bump.process(sine(hertz, quiet, place)) as f32)
                    .collect();
                let full = std::f64::consts::FRAC_1_SQRT_2 * quiet;
                decibels(rms(&out[SECOND / 2..]) / full)
            };
            let (least, below) = (3.0, -2.0);
            let times_lower = 3.0;
            let under = machine.bump_hertz / times_lower;
            assert!(response(machine.bump_hertz) > least, "{speed}");
            assert!(response(under) < below, "{speed}");
        }
    }

    #[test]
    fn a_slower_tape_is_darker() {
        let (hertz, quiet) = (12_000.0, 0.01);
        let levels: Vec<f64> = SPEEDS
            .iter()
            .map(|speed| change(&mut tape(0.0, 0.0, speed), hertz, quiet))
            .collect();
        assert!(levels.is_sorted(), "{levels:?}");
    }

    #[test]
    fn silence_stays_silent_and_a_loud_sound_stays_bounded() {
        let mut quiet = tape(1.0, 1.0, names::IPS_7);
        let silent = 1e-6;
        let silence: Vec<f32> = (0..SECOND).map(|_| quiet.process(0.0).wet as f32).collect();
        assert!(rms(&silence[TENTH_SECOND..]) < silent);
        let (hertz, most) = (60.0, 4.0);
        let loud = played(&mut tape(1.0, 1.0, names::IPS_15), hertz, 1.0);
        assert!(loud.iter().all(|sample| sample.abs() < most));
    }
}
