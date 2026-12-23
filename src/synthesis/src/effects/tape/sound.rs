// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Tape: its machine for each side, and the tape's movement.

use llamatron_core::editing::described::HasSettings;

use super::settings::TapeEffect;
use super::side::{TapeSample, TapeSide};
use super::{FLUTTER, HISS, STEREO, WOW};
use crate::dsp::hiss::TAIL_SECONDS;
use crate::dsp::resample::StereoPair;
use crate::dsp::smoother::{EditShare, SETTLED};
use crate::dsp::tape_transport::{MotionAmounts, Passing, Sway, Transports, STUDIO_REEL};
use crate::dsp::PERCENT;
use crate::effects::sides::Side;

/// How long the movement's delay is heard after the sound.
const MOVEMENT_TAIL_SECONDS: f64 = 0.15;

pub(crate) struct Tape {
    left: TapeSide,
    right: TapeSide,
    transports: Transports,
    sides: TapeSides,
    tail_seconds: f64,
    rate: f64,
    /// How much of an edit's move is left, which the sides' drive, bump and wear glide through.
    edit: EditShare,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TapeSides {
    One,
    Two,
}

/// What came out on both sides, and what went in as late as it.
pub(crate) struct TapeStereo {
    pub(crate) wet: StereoPair,
    pub(crate) dry: StereoPair,
}

impl Tape {
    /// Tape from its object, at a sample rate.
    pub(crate) fn compiled(effect: &TapeEffect, rate: f64) -> Tape {
        let of = |percent: i64| percent as f64 / PERCENT;
        let movement = MotionAmounts {
            wow: of(effect.get(&WOW)).clamp(0.0, 1.0),
            flutter: of(effect.get(&FLUTTER)).clamp(0.0, 1.0),
            ..MotionAmounts::default()
        };
        let hisses = of(effect.get(&HISS)) > 0.0;
        let sides = if effect.get(&STEREO) { TapeSides::Two } else { TapeSides::One };
        let mut left = TapeSide::compiled(effect, rate);
        let mut right = TapeSide::compiled(effect, rate);
        if sides == TapeSides::Two {
            left.place_on(Side::Left);
            right.place_on(Side::Right);
        }
        Tape {
            left,
            right,
            transports: Transports::new(&STUDIO_REEL, &movement, Passing::WhenStill, rate),
            sides,
            tail_seconds: if hisses { TAIL_SECONDS } else { MOVEMENT_TAIL_SECONDS },
            rate,
            edit: EditShare::settled(rate),
        }
    }

    pub(crate) fn is_stereo(&self) -> bool {
        self.sides == TapeSides::Two
    }

    pub(crate) fn tail_samples(&self) -> usize {
        (self.tail_seconds * self.rate) as usize
    }

    /// Each track's noises are its own; the tape's wow and flutter are the one tape's, which both tracks share.
    pub(crate) fn seed(&mut self, number: u64) {
        self.left.seed(number);
        self.right.seed(number);
        self.transports.seed(number, Sway::Alike);
    }

    /// Play one side of a stereo sound, as a tape whose Stereo is off does after a stereo effect: its one track's
    /// parts and noises are that side's.
    pub(crate) fn place_on(&mut self, side: Side) {
        if self.sides == TapeSides::One {
            self.left.place_on(side);
        }
    }

    /// Go on from the Tape an edit replaces: each side's states, its drive, bump and wear gliding from where the
    /// other's stood, and its transport, gliding from where the other's delay stood.
    pub(crate) fn carry(&mut self, from: &mut Tape) {
        let left = from.edit.left();
        self.left.carry(&from.left, left);
        self.right.carry(&from.right, left);
        self.transports.carry(&mut from.transports);
        self.edit.start();
    }

    /// Copy what another Tape's transport holds.
    pub(crate) fn copy_lines(&mut self, from: &Tape) {
        self.transports.copy_lines(&from.transports);
    }

    pub(crate) fn reset(&mut self) {
        self.left.reset();
        self.right.reset();
        self.transports.reset();
    }

    /// How much of an edit's move is left at this sample.
    #[inline]
    fn edit_left(&mut self) -> f64 {
        if self.edit.is_moving() {
            self.edit.next_left()
        } else {
            SETTLED
        }
    }

    /// One side, as a mono sound plays.
    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> TapeSample {
        let edit_left = self.edit_left();
        let mut sample = self.left.process(input, edit_left);
        sample.wet = self.transports.process(sample.wet);
        sample
    }

    #[inline]
    pub(crate) fn process_sides(&mut self, input: StereoPair) -> TapeStereo {
        let edit_left = self.edit_left();
        let left = self.left.process(input.left, edit_left);
        let right = self.right.process(input.right, edit_left);
        let wet = StereoPair { left: left.wet, right: right.wet };
        let wet = self.transports.process_sides(wet);
        let dry = StereoPair { left: left.dry, right: right.dry };
        TapeStereo { wet, dry }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject;

    use super::super::bump::Bump;
    use super::super::constants;
    use super::super::side::{FAST, MIDDLE, SLOW};
    use super::*;
    use crate::dsp::spectrum::harmonic_decibels;
    use crate::dsp::testing::{decibels, rms, sine, RATE, SECOND, TENTH_SECOND};
    use crate::effects::settings_given_else_zero;

    const SPEEDS: [&str; 3] = [constants::IPS_7, constants::IPS_15, constants::IPS_30];
    const LEVELS: [f64; 3] = [0.05, 0.3, 0.8];
    const HEARD_SECONDS: usize = 5;

    /// Every amount a tape has, each none unless a test sets it.
    const AMOUNTS: [&str; 8] = [
        constants::DRIVE,
        constants::BUMP,
        constants::WOW,
        constants::FLUTTER,
        constants::ASPERITY,
        constants::HISS,
        constants::WEAR,
        constants::DROPOUTS,
    ];

    /// A tape as a set holds it: every amount none but those given, in percent.
    fn tape_of(pairs: &[(&str, Data)]) -> Tape {
        Tape::compiled(&TapeEffect::from_data(&settings_given_else_zero(&AMOUNTS, pairs)), RATE)
    }

    fn tape(drive: i64, bump: i64, speed: &str) -> Tape {
        tape_of(&[
            (constants::DRIVE, Data::whole(drive)),
            (constants::BUMP, Data::whole(bump)),
            (constants::SPEED, Data::text(speed)),
        ])
    }

    /// A noisy tape, its Asperity and Hiss full, on one track or two.
    fn noisy_tape(sides: TapeSides) -> Tape {
        let full_percent = 100;
        let full = Data::whole(full_percent);
        tape_of(&[
            (constants::ASPERITY, full.clone()),
            (constants::HISS, full),
            (constants::STEREO, Data::Bool(sides == TapeSides::Two)),
        ])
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
        let (hertz, near) = (700.0, 1.2);
        let (none, half, full) = (0, 50, 100);
        for drive in [none, half, full] {
            for level in LEVELS {
                let moved = change(&mut tape(drive, none, constants::IPS_15), hertz, level);
                assert!(moved.abs() < near, "{drive} at {level}: {moved:.2} dB");
            }
        }
    }

    #[test]
    fn the_start_is_rich_and_the_least_drive_is_clean() {
        let (hertz, level) = (110.0, 0.3);
        let (none, half) = (0, 50);
        let third = 3;
        let heard = |drive: i64| {
            let out = played(&mut tape(drive, none, constants::IPS_15), hertz, level);
            harmonic_decibels(&out, SECOND, hertz as usize, third)
        };
        let (clean, least, most) = (-34.0, -28.0, -14.0);
        assert!(heard(none) < clean, "{}", heard(none));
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
                    .map(|place| bump.process(sine(hertz, quiet, place), SETTLED) as f32)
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
    fn each_side_has_noise_of_its_own_and_silence_has_none() {
        let mut tape = noisy_tape(TapeSides::Two);
        tape.seed(0);
        assert!(tape.is_stereo());
        let (mut apart, hertz, half): (f64, f64, f64) = (0.0, 300.0, 0.5);
        for place in 0..SECOND {
            let sample = sine(hertz, half, place);
            let out = tape.process_sides(StereoPair { left: sample, right: sample });
            apart = apart.max((out.wet.left - out.wet.right).abs());
        }
        let least = 0.001;
        assert!(apart > least, "{apart}");
        let silent = 1e-6;
        let mut quiet = noisy_tape(TapeSides::Two);
        quiet.seed(0);
        let silence: Vec<f32> = (0..SECOND).map(|_| quiet.process(0.0).wet as f32).collect();
        assert!(rms(&silence) < silent);
    }

    /// Its Stereo switch alone makes a tape stereo: hiss and asperity on a mono tape sit in the middle.
    #[test]
    fn a_tape_is_stereo_only_with_its_stereo_switch() {
        assert!(!noisy_tape(TapeSides::One).is_stereo());
        assert!(noisy_tape(TapeSides::Two).is_stereo());
    }

    #[test]
    fn a_slower_tape_is_darker() {
        let (hertz, twelfth, quiet) = (1_000.0, 12, 0.01);
        let top_of = |speed: &str| {
            let mut tape = tape(0, 0, speed);
            let out: Vec<f32> = (0..HEARD_SECONDS * SECOND)
                .map(|place| {
                    let low = sine(hertz, quiet, place);
                    let high = sine(hertz * f64::from(twelfth), quiet, place);
                    tape.process(low + high).wet as f32
                })
                .collect();
            harmonic_decibels(&out, SECOND, hertz as usize, twelfth as usize)
        };
        let levels = SPEEDS.map(top_of);
        assert!(levels.is_sorted(), "{levels:?}");
    }

    #[test]
    fn silence_stays_silent_and_a_loud_sound_stays_bounded() {
        let full = 100;
        let mut quiet = tape(full, full, constants::IPS_7);
        let silent = 1e-6;
        let silence: Vec<f32> = (0..SECOND).map(|_| quiet.process(0.0).wet as f32).collect();
        assert!(rms(&silence[TENTH_SECOND..]) < silent);
        let (hertz, most) = (60.0, 4.0);
        let loud = played(&mut tape(full, full, constants::IPS_15), hertz, 1.0);
        assert!(loud.iter().all(|sample| sample.abs() < most));
    }
}
