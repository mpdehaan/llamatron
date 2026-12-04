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
