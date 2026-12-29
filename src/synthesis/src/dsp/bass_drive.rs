// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Bass drive's way around a stage that bends: of the sound before the stage a share of the lows is taken, the more the
//! lower a tone is, so that a deep note drives the tubes less, and what was taken goes past the stage and is added to
//! what comes out of it. The two ways of a soft sound add up to the very same wave: one whose phase is turned would be
//! bent otherwise by the stage after it.
//!
//! What goes past has the gain that the stage would give a tone as loud as the whole sound is: the stage's own gain
//! while the sound is soft, and less of it the further the sound is over the stage's limit. So the lows stay about as
//! loud as they were through the stage, but they are not bent. How loud the sound is follows its peaks, up fast and
//! down slowly, within one note of the bass.

use std::f64::consts::TAU;

use super::passive_network::flushed_finite;

/// Under what frequency the lows are taken, in hertz.
const LOWS_HERTZ: f64 = 140.0;
/// How many low-passes take them before the stage, and how many after it: each turns the phase of what is over it, and
/// so moves the treble.
const SECTIONS_BEFORE: usize = 2;
const SECTIONS_AFTER: usize = 1;
/// How much what the sound is over the stage's limit counts against Bass drive.
const OVER_LIMIT_SHARE: f64 = 1.0;
/// How many samples pass between two looks at the sound's power, at a rate of eight times the sound's.
const SAMPLES_A_LOOK: usize = 8;
/// How long the sound's power takes to rise to a peak and to fall from it, in seconds.
const RISE_SECONDS: f64 = 0.003;
const FALL_SECONDS: f64 = 0.06;

/// A stage as a tone finds it: its gain while the tone is soft, and the tone's peak in volts at which it is limited.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LimitedGain {
    pub(crate) gain: f64,
    pub(crate) limited_at: f64,
}

/// Which lows are taken: how far each low-pass moves in a sample, and what share of what it gives is taken.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct LowsSlope {
    step: f64,
    taken: f64,
}

/// The low-passes of one pole that take the lows from a sound, each from what the one before it left, by where each of
/// them is.
#[derive(Clone, Copy, Debug)]
struct LowsTaker<const SECTIONS: usize>([f64; SECTIONS]);

impl<const SECTIONS: usize> Default for LowsTaker<SECTIONS> {
    fn default() -> LowsTaker<SECTIONS> {
        LowsTaker([0.0; SECTIONS])
    }
}

impl<const SECTIONS: usize> LowsTaker<SECTIONS> {
    /// A sample without its lows.
    #[inline]
    fn process(&mut self, sample: f64, slope: &LowsSlope) -> f64 {
        self.0.iter_mut().fold(sample, |sound, low| {
            *low += slope.step * (sound - *low);
            sound - slope.taken * *low
        })
    }

    fn flush(&mut self) {
        self.0 = self.0.map(flushed_finite);
    }
}

/// The two ways of a sample: what goes through the stage, and what is added after it; and the slope that the lows are
/// taken by.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct LowsSplit {
    pub(crate) through: f64,
    pub(crate) around: f64,
    slope: LowsSlope,
}

/// Where the two ways meet after a stage: the lows are taken once more from what came through it, since tones that beat
/// against each other in the stage make new ones far under them, and then what went around is added.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LowsReturn(LowsTaker<SECTIONS_AFTER>);

impl LowsReturn {
    /// A sample out of the stage, with what went around.
    #[inline]
    pub(crate) fn process(&mut self, driven: f64, split: &LowsSplit) -> f64 {
        self.0.process(driven, &split.slope) + split.around
    }

    /// Flushes states too small to hear, and clears each that is not a number.
    pub(crate) fn flush(&mut self) {
        self.0.flush();
    }

    /// Goes on from the states that an edit replaces.
    pub(crate) fn carry(&mut self, from: &LowsReturn) {
        self.0 = from.0;
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        self.0 = LowsTaker::default();
    }
}

/// How far a filter of one pole moves toward its input in a sample.
fn step_of(seconds: f64, rate: f64) -> f64 {
    1.0 - (-1.0 / (seconds * rate)).exp()
}

/// The way around one stage as it plays.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LowsAround {
    /// Bass drive's place from 0 to 1, and the slope that it takes the lows by as the sound's power has it now.
    drive: f64,
    slope: LowsSlope,
    /// What takes the lows before the stage, and what takes them again as they are taken after it, so that the two ways
    /// together are the whole sound.
    before: LowsTaker<SECTIONS_BEFORE>,
    after: LowsTaker<SECTIONS_AFTER>,
    /// The power of the sound at its peaks, and how far it moves in a sample either way.
    power: f64,
    rise: f64,
    fall: f64,
    gain: f64,
    /// One over the power at which the stage is limited.
    limited_at: f64,
    /// The gain as the sound's power has it now, and the samples to the next look at it.
    gain_now: f64,
    samples_to_look: usize,
}

impl LowsAround {
    /// The way around a stage at a rate, with Bass drive at its most: nothing is taken.
    pub(crate) fn new(stage: &LimitedGain, rate: f64) -> LowsAround {
        LowsAround {
            drive: 1.0,
            slope: LowsSlope { step: step_of((TAU * LOWS_HERTZ).recip(), rate), taken: 0.0 },
            before: LowsTaker::default(),
            after: LowsTaker::default(),
            power: 0.0,
            rise: step_of(RISE_SECONDS, rate),
            fall: step_of(FALL_SECONDS, rate),
            gain: stage.gain,
            limited_at: (stage.limited_at * stage.limited_at).recip(),
            gain_now: stage.gain,
            samples_to_look: 0,
        }
    }

    /// Moves Bass drive to a place from 0 to 1.
    pub(crate) fn set_drive(&mut self, drive: f64) {
        self.drive = drive;
    }

    /// The two ways of a sample in volts.
    #[inline]
    pub(crate) fn process(&mut self, sample: f64) -> LowsSplit {
        let over = sample * sample - self.power;
        let moved = if over > 0.0 { self.rise } else { self.fall };
        self.power += over * moved;
        if self.samples_to_look == 0 {
            self.samples_to_look = SAMPLES_A_LOOK;
            self.follow_power();
        }
        self.samples_to_look -= 1;
        let through = self.before.process(sample, &self.slope);
        let left = self.after.process(through, &self.slope);
        LowsSplit { through, around: (sample - left) * self.gain_now, slope: self.slope }
    }

    /// Looks at the sound's power: the further the sound is over the stage's limit, the less gain its lows have, and the
    /// more of them Bass drive takes, so that they are about as far over the limit at every level.
    fn follow_power(&mut self) {
        self.power = flushed_finite(self.power);
        self.before.flush();
        self.after.flush();
        let limited = self.power * self.limited_at;
        self.gain_now = self.gain / (1.0 + limited * limited).sqrt().sqrt();
        let over = OVER_LIMIT_SHARE * (1.0 - self.drive);
        let whole = (self.drive * self.drive + over * over * limited).sqrt();
        self.slope.taken = 1.0 - self.drive / whole.max(f64::MIN_POSITIVE);
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        self.before = LowsTaker::default();
        self.after = LowsTaker::default();
        self.power = 0.0;
        self.samples_to_look = 0;
    }

    /// Goes on from the way that an edit replaces.
    pub(crate) fn carry(&mut self, from: &LowsAround) {
        self.before = from.before;
        self.after = from.after;
        self.power = from.power;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{sine, RATE, SECOND};

    const STAGE: LimitedGain = LimitedGain { gain: 1.0, limited_at: 1.0 };
    const QUIET: f64 = 0.01;

    fn around(drive: f64) -> LowsAround {
        let mut around = LowsAround::new(&STAGE, RATE);
        around.set_drive(drive);
        around
    }

    /// With Bass drive at 100 every sample goes through the stage as it is, and at 0 a soft sound's two ways are the
    /// whole of it where they meet.
    #[test]
    fn the_two_ways_are_the_whole_sound() {
        let (mut all, mut none) = (around(1.0), around(0.0));
        let (mut all_meet, mut none_meet) = (LowsReturn::default(), LowsReturn::default());
        let (low, high) = (55.0, 1_100.0);
        for place in 0..SECOND {
            let sample = sine(low, QUIET, place) + sine(high, QUIET, place);
            let split = all.process(sample);
            assert_eq!((split.through, split.around), (sample, 0.0));
            assert_eq!(all_meet.process(split.through, &split), sample);
            let split = none.process(sample);
            let whole = none_meet.process(split.through, &split);
            assert!((whole - sample).abs() < QUIET * QUIET);
        }
    }

    /// The lows that go around a loud stage come out as loud as the stage's limit lets them.
    #[test]
    fn loud_lows_are_limited() {
        let (low, loud, limit, near) = (40.0, 10.0, 1.0, 0.1);
        let mut stage = around(0.0);
        let peak = (0..SECOND).map(|place| stage.process(sine(low, loud, place)).around.abs());
        let peak = peak.skip(SECOND / 2).fold(0.0, f64::max);
        assert!((peak - limit).abs() < near, "{peak:.2}");
    }
}
