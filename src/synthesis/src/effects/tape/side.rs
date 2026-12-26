// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One side of Tape's machine (../llamatron_designs/notes/synthesis/TAPE.md, 3.7 and 4): the equalization before the tape and its
//! inverse after, the tape's magnetism between them, then the play head's bump and losses, and what wears and hisses.

use std::f64::consts::TAU;

use llamatron_core::editing::described::HasSettings;
use llamatron_math::Rational;

use super::bump::Bump;
use super::magnetic::Magnetization;
use super::settings::TapeEffect;
use super::wear::Wear;
use super::{ASPERITY, BUMP, DRIVE, DROPOUTS, HISS, MIX, SPEED, SPEEDS, WEAR};
use crate::dsp::ear::LoudnessMatch;
use crate::dsp::first_order_shelf::{FirstOrderShelf, ShelfCorners};
use crate::dsp::hiss::Hiss;
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::oversample::Halfband;
use crate::dsp::response::{one_pole_low, Response};
use crate::dsp::smoother::{GlidingValue, SETTLED};
use crate::dsp::{flushed, signed_draw, Biquad, DECIBELS_A_DECADE, DECIBEL_BASE, PERCENT};
use crate::effects::sides::Side;

const LEAST_DRIVE_DECIBELS: f64 = -4.0;
const MOST_DRIVE_DECIBELS: f64 = 26.0;
const DC_HERTZ: f64 = 5.0;
/// What holds the rest of the sound below the bass before the tape, so that the bass thickens first.
const BASS: ShelfCorners = ShelfCorners { zero_hertz: 190.0, pole_hertz: 110.0 };
/// The most the loudness match may turn the tape up.
const MOST_MATCH: f64 = 8.0;
/// The noise that rides on the sound, and the band that it is in.
const ASPERITY_HERTZ: f64 = 1_800.0;
const ASPERITY_QUALITY: f64 = 0.5;
const ASPERITY_SEED: u64 = 7_919;
/// What a quarter of the setting is, as the machine's own noise.
const ASPERITY_REACH: f64 = 4.0;
const SEED_STEP: u64 = 1_009;
/// How far apart two tracks of a well-matched machine are: their saturation and top loss as shares, their
/// sensitivity in decibels, and the azimuth between their heads in seconds.
const SATURATION_SPREAD: f64 = 0.03;
const TOP_SPREAD: f64 = 0.03;
const SENSITIVITY_SPREAD_DECIBELS: f64 = 0.3;
const AZIMUTH_SECONDS: f64 = 3e-6;

/// What a tape's speed decides: the speed, in inches a second, and what it sets.
pub(super) struct TapeSpeedValues {
    speed: Rational,
    /// The treble's lift before the tape, undone after it.
    treble: ShelfCorners,
    /// Where the play head's losses have taken half the power.
    top_hertz: f64,
    pub(super) bump_hertz: f64,
    asperity: f64,
}

// The bump scales with the speed, as a wavelength at the head does. The equalization's corners are near the standards'
// time constants of 70, 35 and 17.5 microseconds.
pub(super) const SLOW: TapeSpeedValues = TapeSpeedValues {
    speed: SPEEDS[0],
    treble: ShelfCorners { zero_hertz: 2_300.0, pole_hertz: 11_000.0 },
    top_hertz: 13_000.0,
    bump_hertz: 34.0,
    asperity: 0.03,
};
pub(super) const MIDDLE: TapeSpeedValues = TapeSpeedValues {
    speed: SPEEDS[1],
    treble: ShelfCorners { zero_hertz: 3_600.0, pole_hertz: 13_000.0 },
    top_hertz: 24_000.0,
    bump_hertz: 56.0,
    asperity: 0.02,
};
pub(super) const FAST: TapeSpeedValues = TapeSpeedValues {
    speed: SPEEDS[2],
    treble: ShelfCorners { zero_hertz: 7_000.0, pole_hertz: 18_000.0 },
    top_hertz: 60_000.0,
    bump_hertz: 98.0,
    asperity: 0.013,
};

pub(super) struct TapeSide {
    /// How hard the tape is pushed, as a gain, gliding from where an edit found it.
    drive: GlidingValue,
    bass: FirstOrderShelf,
    bass_undone: FirstOrderShelf,
    treble: FirstOrderShelf,
    treble_undone: FirstOrderShelf,
    blocker: OnePoleHighpass,
    magnetic: Magnetization,
    outer: Halfband,
    earlier: Halfband,
    matched: LoudnessMatch,
    bump: Bump,
    top_share: f64,
    top: f64,
    asperity: Asperity,
    wear: Wear,
    hiss: Hiss,
    /// The plain sound that Mix needs, or none if only the tape is heard.
    plain: Option<DelayedDry>,
    /// The track's own parts: the drive and top the page sets, from which a side's are spread, its sensitivity as a
    /// gain, and its head's azimuth as a share of a sample by which it is late, with the sample before.
    set_drive: f64,
    top_hertz: f64,
    sensitivity: f64,
    azimuth: f64,
    before: f64,
    side: Side,
    rate: f64,
}

/// What came out, and what went in as late as it.
#[derive(Clone, Copy)]
pub(crate) struct TapeSample {
    pub(crate) wet: f64,
    pub(crate) dry: f64,
}

/// The sound with only the oversampling's delay.
#[derive(Clone, Copy, Default)]
struct DelayedDry {
    outer: Halfband,
    earlier: Halfband,
}

struct Asperity {
    amount: f64,
    band: Biquad,
    state: u64,
}

impl TapeSide {
    pub(super) fn compiled(effect: &TapeEffect, rate: f64) -> TapeSide {
        let speed = effect.get(&SPEED);
        let machine = [&SLOW, &MIDDLE, &FAST].into_iter().find(|machine| machine.speed == speed);
        let machine = machine.unwrap_or(&MIDDLE);
        let share = |percent: i64| percent as f64 / PERCENT;
        let drive = share(effect.get(&DRIVE)).clamp(0.0, 1.0);
        let bump = share(effect.get(&BUMP)).clamp(0.0, 1.0);
        let decibels = LEAST_DRIVE_DECIBELS + (MOST_DRIVE_DECIBELS - LEAST_DRIVE_DECIBELS) * drive;
        TapeSide {
            drive: GlidingValue::new(DECIBEL_BASE.powf(decibels / DECIBELS_A_DECADE)),
            bass: FirstOrderShelf::new(BASS, rate),
            bass_undone: FirstOrderShelf::new(BASS.turned_round(), rate),
            treble: FirstOrderShelf::new(machine.treble, rate),
            treble_undone: FirstOrderShelf::new(machine.treble.turned_round(), rate),
            blocker: OnePoleHighpass::new(DC_HERTZ, rate),
            magnetic: Magnetization::new(),
            outer: Halfband::default(),
            earlier: Halfband::default(),
            matched: LoudnessMatch::new(rate, 1.0, MOST_MATCH),
            bump: Bump::new(machine.bump_hertz, bump, rate),
            top_share: 1.0 - (-TAU * machine.top_hertz / rate).exp(),
            top: 0.0,
            asperity: Asperity {
                amount: machine.asperity * ASPERITY_REACH * share(effect.get(&ASPERITY)),
                band: Biquad::band_pass(ASPERITY_HERTZ, ASPERITY_QUALITY, rate),
                state: ASPERITY_SEED,
            },
            wear: Wear::new(
                share(effect.get(&WEAR)).clamp(0.0, 1.0),
                share(effect.get(&DROPOUTS)).clamp(0.0, 1.0),
                rate,
            ),
            hiss: Hiss::new(share(effect.get(&HISS)).clamp(0.0, 1.0), rate),
            plain: (share(effect.get(&MIX)) < 1.0).then(DelayedDry::default),
            set_drive: DECIBEL_BASE.powf(decibels / DECIBELS_A_DECADE),
            top_hertz: machine.top_hertz,
            sensitivity: 1.0,
            azimuth: 0.0,
            before: 0.0,
            side: Side::Middle,
            rate,
        }
    }

    /// Play one track of a stereo tape: its saturation, top loss and sensitivity spread from the page's as that
    /// track's parts are, and the left head's azimuth a few microseconds late.
    pub(super) fn place_on(&mut self, side: Side) {
        self.side = side;
        self.drive = GlidingValue::new(side.spread(self.set_drive, SATURATION_SPREAD));
        let top = side.spread(self.top_hertz, TOP_SPREAD);
        self.top_share = 1.0 - (-TAU * top / self.rate).exp();
        self.sensitivity = side.spread_level(SENSITIVITY_SPREAD_DECIBELS);
        self.azimuth = match side {
            Side::Left => AZIMUTH_SECONDS * self.rate,
            Side::Middle | Side::Right => 0.0,
        };
    }

    /// The noises and the wear's wavering are each track's own, by its side; the dropouts are the tape's.
    pub(super) fn seed(&mut self, number: u64) {
        let side = self.side.seed_offset();
        self.asperity.state = ASPERITY_SEED + number * SEED_STEP + side;
        self.hiss.seed(number * SEED_STEP + side);
        self.wear.seed(number, side);
    }

    /// Go on from the side an edit replaces: every state its reset clears, each part keeping its own settings, its
    /// drive, bump and wear gliding from where the other's stood with as much of an edit's move left as given, and the
    /// plain sound as late as the other's where the other had one, so that a Mix gliding from it never jumps. The
    /// noises go on from the other's draws where both play one side's.
    pub(super) fn carry(&mut self, from: &TapeSide, left: f64) {
        self.drive.glide_from(from.drive, left);
        self.bump.glide_from(&from.bump, left);
        self.wear.glide_from(&from.wear, left);
        if self.plain.is_none() {
            self.plain = from.plain;
        }
        let shelves =
            [&mut self.bass, &mut self.bass_undone, &mut self.treble, &mut self.treble_undone];
        let old_shelves = [&from.bass, &from.bass_undone, &from.treble, &from.treble_undone];
        for (shelf, old) in shelves.into_iter().zip(old_shelves) {
            shelf.carry(old);
        }
        self.blocker.carry(&from.blocker);
        self.magnetic.carry(&from.magnetic);
        self.outer = from.outer;
        self.earlier = from.earlier;
        if let (Some(plain), Some(old)) = (self.plain.as_mut(), from.plain.as_ref()) {
            *plain = *old;
        }
        self.bump.carry(&from.bump);
        self.matched.carry(&from.matched);
        self.asperity.band.carry(&from.asperity.band);
        self.top = from.top;
        self.wear.carry(&from.wear);
        if self.side.shares_noises(from.side) {
            self.asperity.state = from.asperity.state;
            self.wear.carry_waver_draws(&from.wear);
        }
        self.hiss.carry(&from.hiss);
        self.before = from.before;
    }

    pub(super) fn reset(&mut self) {
        for shelf in
            [&mut self.bass, &mut self.bass_undone, &mut self.treble, &mut self.treble_undone]
        {
            shelf.reset();
        }
        self.blocker.reset();
        self.matched.reset();
        self.asperity.band.reset();
        self.magnetic.reset();
        self.outer = Halfband::default();
        self.earlier = Halfband::default();
        if let Some(plain) = self.plain.as_mut() {
            *plain = DelayedDry::default();
        }
        self.bump.reset();
        self.top = 0.0;
        self.wear.reset();
        self.hiss.reset();
        self.before = 0.0;
    }

    /// One sample through the side, with an edit's move left as given.
    #[inline]
    pub(super) fn process(&mut self, input: f64, edit_left: f64) -> TapeSample {
        let recorded = self.recorded_at(input, edit_left);
        let level = self.matched.process(input, recorded);
        let rough = self.asperity.process(level);
        let worn = self.wear.process(rough, edit_left);
        let heard = (worn + self.hiss.process(input)) * self.sensitivity;
        let late = heard + (self.before - heard) * self.azimuth;
        self.before = heard;
        TapeSample {
            wet: late,
            dry: match self.plain.as_mut() {
                Some(plain) => plain.process(input),
                None => input,
            },
        }
    }

    /// One sample recorded and played back, before its loudness is matched and anything wears or hisses, with an edit's
    /// move left as given.
    #[inline]
    fn recorded_at(&mut self, input: f64, edit_left: f64) -> f64 {
        let drive = self.drive.value(edit_left);
        let lifted = self.treble.process(self.bass.process(input)) * drive;
        let taped = self.saturated(lifted);
        let restored = self.bass_undone.process(self.treble_undone.process(taped));
        let played = self.blocker.process(restored) / drive;
        let bumped = self.bump.process(played, edit_left);
        self.top = flushed(self.top + (bumped - self.top) * self.top_share);
        self.top
    }

    /// One sample recorded and played back, before its loudness is matched and anything wears or hisses.
    pub(super) fn recorded(&mut self, input: f64) -> f64 {
        self.recorded_at(input, SETTLED)
    }

    /// What the tape does to a steady sine of a frequency, so quiet that it does not saturate, its own loudness left
    /// out: the shelves before the tape are undone after it.
    pub(super) fn quiet_response(&self, hertz: f64) -> Response {
        self.blocker.response(hertz, self.rate)
            * self.bump.response(hertz, self.rate)
            * one_pole_low(self.top_share, hertz, self.rate)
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

impl DelayedDry {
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

impl Asperity {
    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        let noise = signed_draw(&mut self.state, ASPERITY_SEED);
        input * (1.0 + self.amount * self.band.process(noise))
    }
}
