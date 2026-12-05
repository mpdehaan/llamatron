// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The knobs of an effect block's effect that the Mod Matrix moves, the destinations that name them by block, and the
//! knobs an effect turns, each gliding to where it is set and moved.

use llamatron_names::spec;

use crate::dsp::smoother::{Smoother, GLIDE_SECONDS};

/// A knob of an effect block's effect that the Mod Matrix moves: Rotary's Speed, the Program EQ's Boosts, Attens,
/// Bandwidth and frequencies, the Shelf EQ's Gains and frequencies, the Tilt EQ's Tilt and Pivot, and the Pitch
/// Shifter's Vowel. The Program EQ and the Shelf EQ share Low Freq and High Freq.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knob {
    Speed,
    LowBoost,
    LowAtten,
    HighBoost,
    Bandwidth,
    HighAtten,
    LowFreq,
    HighFreq,
    Shelf,
    LowGain,
    HighGain,
    Tilt,
    Pivot,
    Vowel,
}

/// How many knobs a block's effect may offer the Mod Matrix, and how many effect blocks have knobs to move.
pub const KNOB_COUNT: usize = 14;
pub const BLOCK_COUNT: usize = 4;

/// What every block's knobs are moved by, by block and knob, each a share of the knob's whole turn.
pub type KnobMoves = [[f64; KNOB_COUNT]; BLOCK_COUNT];

/// No knob moved.
pub const UNMOVED: KnobMoves = [[0.0; KNOB_COUNT]; BLOCK_COUNT];

impl Knob {
    /// Every knob, in the order of each block's destinations.
    pub const ALL: [Knob; KNOB_COUNT] = [
        Knob::Speed,
        Knob::LowBoost,
        Knob::LowAtten,
        Knob::HighBoost,
        Knob::Bandwidth,
        Knob::HighAtten,
        Knob::LowFreq,
        Knob::HighFreq,
        Knob::Shelf,
        Knob::LowGain,
        Knob::HighGain,
        Knob::Tilt,
        Knob::Pivot,
        Knob::Vowel,
    ];

    /// The knob's place among a block's knobs.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// The destinations that move each block's knobs, by block, each in the order of `Knob::ALL`.
pub const KNOB_DESTINATIONS: [[&str; KNOB_COUNT]; BLOCK_COUNT] = [
    [
        spec::FX1_SPEED,
        spec::FX1_LOW_BOOST,
        spec::FX1_LOW_ATTEN,
        spec::FX1_HIGH_BOOST,
        spec::FX1_BANDWIDTH,
        spec::FX1_HIGH_ATTEN,
        spec::FX1_LOW_FREQ,
        spec::FX1_HIGH_FREQ,
        spec::FX1_SHELF,
        spec::FX1_LOW_GAIN,
        spec::FX1_HIGH_GAIN,
        spec::FX1_TILT,
        spec::FX1_PIVOT,
        spec::FX1_VOWEL,
    ],
    [
        spec::FX2_SPEED,
        spec::FX2_LOW_BOOST,
        spec::FX2_LOW_ATTEN,
        spec::FX2_HIGH_BOOST,
        spec::FX2_BANDWIDTH,
        spec::FX2_HIGH_ATTEN,
        spec::FX2_LOW_FREQ,
        spec::FX2_HIGH_FREQ,
        spec::FX2_SHELF,
        spec::FX2_LOW_GAIN,
        spec::FX2_HIGH_GAIN,
        spec::FX2_TILT,
        spec::FX2_PIVOT,
        spec::FX2_VOWEL,
    ],
    [
        spec::FX3_SPEED,
        spec::FX3_LOW_BOOST,
        spec::FX3_LOW_ATTEN,
        spec::FX3_HIGH_BOOST,
        spec::FX3_BANDWIDTH,
        spec::FX3_HIGH_ATTEN,
        spec::FX3_LOW_FREQ,
        spec::FX3_HIGH_FREQ,
        spec::FX3_SHELF,
        spec::FX3_LOW_GAIN,
        spec::FX3_HIGH_GAIN,
        spec::FX3_TILT,
        spec::FX3_PIVOT,
        spec::FX3_VOWEL,
    ],
    [
        spec::FX4_SPEED,
        spec::FX4_LOW_BOOST,
        spec::FX4_LOW_ATTEN,
        spec::FX4_HIGH_BOOST,
        spec::FX4_BANDWIDTH,
        spec::FX4_HIGH_ATTEN,
        spec::FX4_LOW_FREQ,
        spec::FX4_HIGH_FREQ,
        spec::FX4_SHELF,
        spec::FX4_LOW_GAIN,
        spec::FX4_HIGH_GAIN,
        spec::FX4_TILT,
        spec::FX4_PIVOT,
        spec::FX4_VOWEL,
    ],
];

/// The block's place and the knob that a Mod Matrix destination moves, where it names an effect block's knob.
pub fn knob_destination(destination: &str) -> Option<(usize, Knob)> {
    for (block, names) in KNOB_DESTINATIONS.iter().enumerate() {
        if let Some(index) = names.iter().position(|name| *name == destination) {
            return Some((block, Knob::ALL[index]));
        }
    }
    None
}

/// The knobs an effect turns, each a place from 0 to 1 across its whole turn, gliding to where it is set moved by
/// what the Mod Matrix moves it by.
#[derive(Clone, Copy, Debug)]
pub struct GlidingKnobs {
    /// Each knob's place as set, by its place among the Mod Matrix's knobs.
    set: [f64; KNOB_COUNT],
    knobs: [Smoother; KNOB_COUNT],
    /// The knobs the effect turns, which alone the Mod Matrix moves.
    turned: &'static [Knob],
}

impl GlidingKnobs {
    /// The knobs an effect turns, standing where they are set, at a sample rate.
    pub fn standing(set: [f64; KNOB_COUNT], turned: &'static [Knob], rate: f64) -> GlidingKnobs {
        GlidingKnobs {
            set,
            knobs: set.map(|place| Smoother::at(place, GLIDE_SECONDS, rate)),
            turned,
        }
    }

    /// Where a knob now stands.
    #[inline]
    pub fn place(&self, knob: Knob) -> f64 {
        self.knobs[knob.index()].value()
    }

    /// Move each knob the effect turns by what the Mod Matrix moves it by, a share of its whole turn, from where it is
    /// set.
    pub fn move_by(&mut self, moved: &[f64; KNOB_COUNT]) {
        for knob in self.turned {
            let index = knob.index();
            let target = (self.set[index] + moved[index]).clamp(0.0, 1.0);
            self.knobs[index].set_target(target);
        }
    }

    /// Stand where another effect's knobs stand, each gliding on from there to where these are set.
    pub fn carry(&mut self, from: &GlidingKnobs) {
        for (knob, old) in self.knobs.iter_mut().zip(&from.knobs) {
            knob.carry(old);
        }
    }

    /// Whether any knob is still on its way.
    #[inline]
    pub fn is_gliding(&self) -> bool {
        self.knobs.iter().any(Smoother::is_moving)
    }

    /// One sample's glide of every knob.
    #[inline]
    pub fn glide(&mut self) {
        for knob in &mut self.knobs {
            knob.advance();
        }
    }
}
