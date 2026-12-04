// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The knobs of an effect block's effect that the Mod Matrix moves, and the destinations that name them by block.

use llamatron_names::spec;

/// A knob of an effect block's effect that the Mod Matrix moves: Rotary's Speed, and the Program EQ's Boosts, Attens
/// and Bandwidth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knob {
    Speed,
    LowBoost,
    LowAtten,
    HighBoost,
    Bandwidth,
    HighAtten,
}

/// How many knobs a block's effect may offer the Mod Matrix, and how many effect blocks have knobs to move.
pub const KNOB_COUNT: usize = 6;
pub const BLOCK_COUNT: usize = 4;

/// What every block's knobs are moved by, by block and knob, each a share of the knob's whole range.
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
    ],
    [
        spec::FX2_SPEED,
        spec::FX2_LOW_BOOST,
        spec::FX2_LOW_ATTEN,
        spec::FX2_HIGH_BOOST,
        spec::FX2_BANDWIDTH,
        spec::FX2_HIGH_ATTEN,
    ],
    [
        spec::FX3_SPEED,
        spec::FX3_LOW_BOOST,
        spec::FX3_LOW_ATTEN,
        spec::FX3_HIGH_BOOST,
        spec::FX3_BANDWIDTH,
        spec::FX3_HIGH_ATTEN,
    ],
    [
        spec::FX4_SPEED,
        spec::FX4_LOW_BOOST,
        spec::FX4_LOW_ATTEN,
        spec::FX4_HIGH_BOOST,
        spec::FX4_BANDWIDTH,
        spec::FX4_HIGH_ATTEN,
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
