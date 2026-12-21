// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The steady noise of a tape or of a bucket-brigade line, heard only while the sound is.

use crate::dsp::Random;

const LOUDEST: f64 = 0.02;
/// How loud the sound has to be for the whole hiss, and how fast the hiss follows it.
const FULL_FROM: f64 = 0.02;
const ATTACK_SECONDS: f64 = 0.01;
const RELEASE_SECONDS: f64 = 0.7;
/// How long the hiss is heard after the sound.
pub(crate) const TAIL_SECONDS: f64 = 4.0;
/// How much of the last noise is taken away, which leaves more of the top.
const BRIGHTNESS: f64 = 0.4;
const SEED: u64 = 4_159;

/// How much of a device's hiss is heard for the sound passing through it: all of it from a level of 0.02 up, less
/// below, following the sound within 10 ms and falling away over 0.7 s once it stops.
#[derive(Clone, Copy)]
pub(crate) struct HissShare {
    followed: f64,
    attack_share: f64,
    release_share: f64,
}

impl HissShare {
    pub(crate) fn new(rate: f64) -> HissShare {
        let share = |seconds: f64| 1.0 - (-1.0 / (seconds * rate)).exp();
        HissShare {
            followed: 0.0,
            attack_share: share(ATTACK_SECONDS),
            release_share: share(RELEASE_SECONDS),
        }
    }

    pub(crate) fn reset(&mut self) {
        self.followed = 0.0;
    }

    /// Go on from the share the hiss an edit replaces followed.
    pub(crate) fn carry(&mut self, from: &HissShare) {
        self.followed = from.followed;
    }

    /// The share of the hiss heard with one more sample of the sound passing through, from 0 to 1.
    #[inline]
    pub(crate) fn follow(&mut self, input: f64) -> f64 {
        let heard = (input.abs() / FULL_FROM).min(1.0);
        let share = if heard > self.followed { self.attack_share } else { self.release_share };
        self.followed += (heard - self.followed) * share;
        self.followed
    }
}

pub(crate) struct Hiss {
    level: f64,
    share: HissShare,
    last: f64,
    random: Random,
}

impl Hiss {
    pub(crate) fn new(amount: f64, rate: f64) -> Hiss {
        Hiss {
            level: LOUDEST * amount * amount,
            share: HissShare::new(rate),
            last: 0.0,
            random: Random::new(SEED),
        }
    }

    pub(crate) fn seed(&mut self, number: u64) {
        self.random = Random::new(SEED + number);
    }

    pub(crate) fn reset(&mut self) {
        self.share.reset();
        self.last = 0.0;
    }

    /// Go on from the level the hiss an edit replaces followed, and its last sample.
    pub(crate) fn carry(&mut self, from: &Hiss) {
        self.share.carry(&from.share);
        self.last = from.last;
    }

    /// The hiss under a sound.
    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        if self.level == 0.0 {
            return 0.0;
        }
        let heard = self.share.follow(input);
        let noise = self.random.between(-1.0, 1.0);
        let bright = noise - self.last * BRIGHTNESS;
        self.last = noise;
        bright * self.level * heard
    }
}
