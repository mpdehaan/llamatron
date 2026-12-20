// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The knobs of an effect block's effect that the Mod Matrix moves, each with its word and name as an effect offers
//! it, and the knobs an effect turns, each gliding to where it is set and moved.

use super::{program_eq, text, texture_space, tilt_eq};
use crate::constants::spec;
use crate::dsp::smoother::{Smoother, GLIDE_SECONDS};
use crate::synth::matrix::offered::DestinationOffer;
use crate::synth::matrix::Destination;

/// A knob of an effect block's effect that the Mod Matrix moves: Rotary's Speed, the Program EQ's Boosts, Attens,
/// Bandwidth and frequencies, the Shelf EQ's Gains and frequencies, the Tilt EQ's Tilt and Pivot, and Texture Space's
/// Hold and Kill, each a toggle on past half its turn. The Program EQ and the Shelf EQ share Low Freq and High Freq.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knob {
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
    Speed,
    Hold,
    Kill,
}

/// How many knobs a block's effect may offer the Mod Matrix, and how many effect blocks have knobs to move.
pub(crate) const KNOB_COUNT: usize = 15;
pub(crate) const BLOCK_COUNT: usize = 4;

/// What every block's knobs are moved by, by block and knob, each a share of the knob's whole turn.
pub type KnobModulation = [[f64; KNOB_COUNT]; BLOCK_COUNT];

/// No knob moved.
pub const UNMOVED: KnobModulation = [[0.0; KNOB_COUNT]; BLOCK_COUNT];

impl Knob {
    /// The knob's place among a block's knobs.
    pub fn index(self) -> usize {
        self as usize
    }

    /// The knob as an effect offers it to the Mod Matrix: its word after its block's, such as `_speed` in `fx1_speed`,
    /// and its name after its block's, such as Speed in FX 1 / Speed.
    pub(crate) const fn offer(self) -> DestinationOffer {
        let (word, name) = match self {
            Knob::LowBoost => (spec::BLOCK_LOW_BOOST, text::MSG_LOW_BOOST_KNOB),
            Knob::LowAtten => (spec::BLOCK_LOW_ATTEN, text::MSG_LOW_ATTEN_KNOB),
            Knob::HighBoost => (spec::BLOCK_HIGH_BOOST, text::MSG_HIGH_BOOST_KNOB),
            Knob::Bandwidth => (spec::BLOCK_BANDWIDTH, program_eq::text::MSG_BANDWIDTH_SHOWN),
            Knob::HighAtten => (spec::BLOCK_HIGH_ATTEN, text::MSG_HIGH_ATTEN_KNOB),
            Knob::LowFreq => (spec::BLOCK_LOW_FREQ, text::MSG_LOW_FREQ_KNOB),
            Knob::HighFreq => (spec::BLOCK_HIGH_FREQ, text::MSG_HIGH_FREQ_KNOB),
            Knob::Shelf => (spec::BLOCK_SHELF, program_eq::text::MSG_SHELF_SHOWN),
            Knob::LowGain => (spec::BLOCK_LOW_GAIN, text::MSG_LOW_GAIN_KNOB),
            Knob::HighGain => (spec::BLOCK_HIGH_GAIN, text::MSG_HIGH_GAIN_KNOB),
            Knob::Tilt => (spec::BLOCK_TILT, tilt_eq::text::MSG_TILT_SHOWN),
            Knob::Pivot => (spec::BLOCK_PIVOT, tilt_eq::text::MSG_PIVOT_SHOWN),
            Knob::Speed => (spec::BLOCK_SPEED, text::MSG_SPEED_SHOWN),
            Knob::Hold => (spec::BLOCK_HOLD, texture_space::text::MSG_HOLD_SHOWN),
            Knob::Kill => (spec::BLOCK_KILL, texture_space::text::MSG_KILL_SHOWN),
        };
        DestinationOffer::new(word, name, Destination::Knob(0, self))
    }
}

/// The knobs an effect turns, each a place from 0 to 1 across its whole turn, gliding to where it is set moved by
/// what the Mod Matrix moves it by.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GlidingKnobs {
    /// Each knob's place as set, by its place among the Mod Matrix's knobs.
    set: [f64; KNOB_COUNT],
    knobs: [Smoother; KNOB_COUNT],
    /// The knobs the effect turns, which alone the Mod Matrix moves.
    turned: &'static [Knob],
}

impl GlidingKnobs {
    /// The knobs an effect turns, standing where they are set, at a sample rate.
    pub(crate) fn standing(
        set: [f64; KNOB_COUNT],
        turned: &'static [Knob],
        rate: f64,
    ) -> GlidingKnobs {
        GlidingKnobs {
            set,
            knobs: set.map(|place| Smoother::at(place, GLIDE_SECONDS, rate)),
            turned,
        }
    }

    /// Where a knob now stands.
    #[inline]
    pub(crate) fn place(&self, knob: Knob) -> f64 {
        self.knobs[knob.index()].value()
    }

    /// Move each knob the effect turns by what the Mod Matrix moves it by, a share of its whole turn, from where it is
    /// set.
    pub(crate) fn move_by(&mut self, moved: &[f64; KNOB_COUNT]) {
        for knob in self.turned {
            let index = knob.index();
            let target = (self.set[index] + moved[index]).clamp(0.0, 1.0);
            self.knobs[index].set_target(target);
        }
    }

    /// Stand where another effect's knobs stand, each gliding on from there to where these are set.
    pub(crate) fn carry(&mut self, from: &GlidingKnobs) {
        for (knob, old) in self.knobs.iter_mut().zip(&from.knobs) {
            knob.carry(old);
        }
    }

    /// Whether any knob is still on its way.
    #[inline]
    pub(crate) fn is_gliding(&self) -> bool {
        self.knobs.iter().any(Smoother::is_moving)
    }

    /// One sample's glide of every knob.
    #[inline]
    pub(crate) fn glide(&mut self) {
        for knob in &mut self.knobs {
            knob.advance();
        }
    }
}
