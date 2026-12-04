// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sound's power as the ear weighs it, the bass less and the treble more, for the parts that match their loudness.

use std::f64::consts::TAU;

use super::first_order_shelf::{FirstOrderShelf, ShelfCorners};
use super::flushed;
use super::one_pole::OnePoleHighpass;

const TREBLE: ShelfCorners = ShelfCorners {
    zero_hertz: 1_000.0,
    pole_hertz: 1_600.0,
};
const BASS_HERTZ: f64 = 90.0;

pub struct Ear {
    treble: FirstOrderShelf,
    bass: OnePoleHighpass,
    pub power: f64,
}

/// The sound a part's loudness is matched on: three tones at an ordinary level, once the part has settled.
const MATCHED_HERTZ: [f64; 3] = [110.0, 277.0, 659.0];
const MATCHED_LEVEL: f64 = 0.15;
const SETTLING_SECONDS: f64 = 0.1;
const MATCHED_SECONDS: f64 = 0.1;
const HEARD_SECONDS: f64 = 0.03;
const LEAST_POWER: f64 = 1e-12;

/// What a part's output is scaled by so that the matched sound comes out as loud as it goes in.
pub fn matching_level(rate: f64, part: &mut dyn FnMut(f64) -> f64) -> f64 {
    let share = 1.0 / (HEARD_SECONDS * rate);
    let (mut before, mut after) = (Ear::new(rate), Ear::new(rate));
    let (mut power_before, mut power_after) = (0.0, 0.0);
    let settled = (SETTLING_SECONDS * rate) as usize;
    for place in 0..settled + (MATCHED_SECONDS * rate) as usize {
        let time = place as f64 / rate;
        let tones = MATCHED_HERTZ.map(|hertz| (TAU * hertz * time).sin());
        let input = tones.iter().sum::<f64>() * MATCHED_LEVEL;
        before.hear(input, share);
        after.hear(part(input), share);
        if place >= settled {
            power_before += before.power;
            power_after += after.power;
        }
    }
    (power_before / power_after.max(LEAST_POWER)).sqrt()
}

/// The furthest a part's output goes for a low tone at full scale.
pub fn loudest(rate: f64, part: &mut dyn FnMut(f64) -> f64) -> f64 {
    let [hertz, ..] = MATCHED_HERTZ;
    let mut furthest: f64 = 0.0;
    for place in 0..(SETTLING_SECONDS * rate) as usize {
        let input = (TAU * hertz * place as f64 / rate).sin();
        furthest = furthest.max(part(input).abs());
    }
    furthest
}

/// How fast a loudness match follows the sound, and the power under which it waits.
const FOLLOWING_SECONDS: f64 = 0.8;
const LEAST_FOLLOWED_POWER: f64 = 1e-7;

/// What keeps a part's output as loud as its input, by the ear's weighting, following the sound slowly enough that the
/// part's own quick changes of level are still heard.
pub struct LoudnessMatch {
    share: f64,
    before: Ear,
    after: Ear,
    starting_gain: f64,
    most_gain: f64,
    gain: f64,
}

impl LoudnessMatch {
    /// A match that starts at a gain and never goes past another.
    pub fn new(rate: f64, starting_gain: f64, most_gain: f64) -> LoudnessMatch {
        LoudnessMatch {
            share: 1.0 - (-1.0 / (FOLLOWING_SECONDS * rate)).exp(),
            before: Ear::new(rate),
            after: Ear::new(rate),
            starting_gain,
            most_gain,
            gain: starting_gain,
        }
    }

    pub fn reset(&mut self) {
        self.before.power = 0.0;
        self.after.power = 0.0;
        self.gain = self.starting_gain;
    }

    /// The part's output scaled to the input's loudness.
    #[inline]
    pub fn process(&mut self, before: f64, after: f64) -> f64 {
        self.before.hear(before, self.share);
        self.after.hear(after, self.share);
        if self.before.power > LEAST_FOLLOWED_POWER && self.after.power > LEAST_FOLLOWED_POWER {
            let wanted = (self.before.power / self.after.power).sqrt();
            self.gain = wanted.min(self.most_gain);
        }
        after * self.gain
    }
}

impl Ear {
    pub fn new(rate: f64) -> Ear {
        Ear {
            treble: FirstOrderShelf::new(TREBLE, rate),
            bass: OnePoleHighpass::new(BASS_HERTZ, rate),
            power: 0.0,
        }
    }

    /// The power follows each sample's by a share of the way.
    #[inline]
    pub fn hear(&mut self, sample: f64, share: f64) {
        let weighted = self.bass.process(self.treble.process(sample));
        self.power = flushed(self.power + (weighted * weighted - self.power) * share);
    }
}
