// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Speech's gauges as the Mod Matrix moves them while a note sounds, for every renderer: each move smoothed, then
//! turned into the voice's Size, how much faster or slower the line's frames are read, how a noisy consonant's speed
//! and loudness change, and the levels and shapes the renderers read (`../llamatron_designs/notes/synthesis/SPEECH.md` 7.7).

use super::lengths::SpeechTiming;
use crate::dsp::decibel_gain;
use crate::dsp::smoother::{Smoother, GLIDE_SECONDS};
use crate::synth::oscillators::{type_move, SampledNote};

/// One of Speech's gauges as its sound was built, and its limits, which a move shifts it within by a share of the
/// whole range either way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SpeechGauge {
    value: f64,
    lowest: f64,
    highest: f64,
}

impl SpeechGauge {
    pub(crate) fn new(value: f64, (lowest, highest): (f64, f64)) -> SpeechGauge {
        SpeechGauge { value, lowest, highest }
    }

    pub(crate) fn value(self) -> f64 {
        self.value
    }

    /// The gauge moved by a share of its whole range, held within its limits.
    fn moved(self, share: f64) -> f64 {
        (self.value + share * (self.highest - self.lowest)).clamp(self.lowest, self.highest)
    }
}

/// Speech's gauges as built: Size in half steps, Pace, Consonants, Buzz, Breath and Width as shares, and Clock in
/// hertz. Each renderer reads those its Mode uses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SpeechGauges {
    pub(crate) size: SpeechGauge,
    pub(crate) pace: SpeechGauge,
    pub(crate) consonants: SpeechGauge,
    pub(crate) buzz: SpeechGauge,
    pub(crate) breath: SpeechGauge,
    pub(crate) clock: SpeechGauge,
    pub(crate) width: SpeechGauge,
}

/// A voice's moves of each gauge, smoothed, from sample to sample.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SpeechMoves {
    size: Smoother,
    pace: Smoother,
    consonants: Smoother,
    buzz: Smoother,
    breath: Smoother,
    clock: Smoother,
    width: Smoother,
}

impl SpeechMoves {
    /// Moves standing at none, each gliding to where the Mod Matrix sets it at a rate.
    pub(crate) fn at_rest(rate: f64) -> SpeechMoves {
        let still = Smoother::at(0.0, GLIDE_SECONDS, rate);
        SpeechMoves {
            size: still,
            pace: still,
            consonants: still,
            buzz: still,
            breath: still,
            clock: still,
            width: still,
        }
    }
}

/// Speech's gauges for one host sample, as the voice's moves stand, and the note's pitch with the Mod Matrix's bend.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MovedGauges {
    pub(crate) pitch: f64,
    /// Size moved, and how far it was moved from its built value, in half steps.
    pub(crate) size: f64,
    pub(crate) size_move: f64,
    /// How much faster than built the line's frames are read, by Pace's move.
    pub(crate) pace_ratio: f64,
    /// How much faster a noisy consonant is read than when built, and its loudness, by Consonants' move.
    pub(crate) consonant_speed: f64,
    pub(crate) consonant_gain: f64,
    pub(crate) buzz: f64,
    pub(crate) breath: f64,
    /// Clock moved, in hertz, and its ratio to its built value.
    pub(crate) clock: f64,
    pub(crate) clock_ratio: f64,
    pub(crate) width: f64,
}

/// A smoothed move: its smoother glided one sample toward the Mod Matrix's share.
fn glided(smoother: &mut Smoother, share: f64) -> f64 {
    smoother.set_target(share);
    smoother.advance();
    smoother.value()
}

impl SpeechGauges {
    /// The gauges as a voice's moves stand this sample of a note, each move glided one sample toward the Mod Matrix's.
    #[inline]
    pub(crate) fn moved(&self, moves: &mut SpeechMoves, note: &SampledNote) -> MovedGauges {
        let of_type = &note.moves.of_type;
        let clock = self.clock.moved(glided(&mut moves.clock, of_type[type_move::CLOCK]));
        let size = self.size.moved(glided(&mut moves.size, of_type[type_move::SIZE]));
        let pace = self.pace.moved(glided(&mut moves.pace, of_type[type_move::PACE]));
        let consonants =
            self.consonants.moved(glided(&mut moves.consonants, of_type[type_move::CONSONANTS]));
        let built =
            SpeechTiming { pace: self.pace.value as f32, consonants: self.consonants.value as f32 };
        let moved = SpeechTiming { consonants: consonants as f32, ..built };
        // A consonant built silent has no noise to make louder.
        let consonant_gain = match (built.noise_gain(), moved.noise_gain()) {
            (Some(built), Some(moved)) => decibel_gain(f64::from(moved - built)),
            (_, None) => 0.0,
            (None, Some(_)) => 1.0,
        };
        MovedGauges {
            pitch: note.pitch + note.moves.pitch,
            size,
            size_move: size - self.size.value,
            pace_ratio: pace / self.pace.value,
            consonant_speed: f64::from(built.consonant_stretch() / moved.consonant_stretch()),
            consonant_gain,
            buzz: self.buzz.moved(glided(&mut moves.buzz, of_type[type_move::BUZZ])),
            breath: self.breath.moved(glided(&mut moves.breath, of_type[type_move::BREATH])),
            clock,
            clock_ratio: clock / self.clock.value,
            width: self.width.moved(glided(&mut moves.width, of_type[type_move::WIDTH])),
        }
    }
}
