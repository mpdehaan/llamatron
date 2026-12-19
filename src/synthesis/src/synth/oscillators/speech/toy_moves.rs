// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Toy's gauges as the Mod Matrix moves them while a note sounds: each move smoothed, then turned into the lattice's
//! clock, how fast the line's frames are read, how a noisy consonant's speed and loudness change, and Buzz's and
//! Breath's levels (`.claude/notes/synthesis/SPEECH.md` 7.7).

use super::lengths::SpeechTiming;
use super::toy_frames::TOY_FRAMES_A_SECOND;
use crate::dsp::smoother::{Smoother, GLIDE_SECONDS};
use crate::dsp::{decibel_gain, OCTAVE, SEMITONES_AN_OCTAVE};
use crate::synth::oscillators::{type_move, SampledNote};

/// One of Toy's gauges as its sound was built, and its limits, which a move shifts it within by a share of the whole
/// range either way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ToyGauge {
    value: f64,
    lowest: f64,
    highest: f64,
}

impl ToyGauge {
    pub(crate) fn new(value: f64, (lowest, highest): (f64, f64)) -> ToyGauge {
        ToyGauge { value, lowest, highest }
    }

    pub(crate) fn value(self) -> f64 {
        self.value
    }

    /// The gauge moved by a share of its whole range, held within its limits.
    fn moved(self, share: f64) -> f64 {
        (self.value + share * (self.highest - self.lowest)).clamp(self.lowest, self.highest)
    }
}

/// Toy's gauges as built: Size in half steps, Pace, Consonants, Buzz and Breath as shares, and Clock in hertz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ToyGauges {
    pub(crate) size: ToyGauge,
    pub(crate) pace: ToyGauge,
    pub(crate) consonants: ToyGauge,
    pub(crate) buzz: ToyGauge,
    pub(crate) breath: ToyGauge,
    pub(crate) clock: ToyGauge,
}

/// A voice's moves of each gauge, smoothed, from sample to sample.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ToyMoves {
    size: Smoother,
    pace: Smoother,
    consonants: Smoother,
    buzz: Smoother,
    breath: Smoother,
    clock: Smoother,
}

impl ToyMoves {
    /// Moves standing at none, each gliding to where the Mod Matrix sets it at a rate.
    pub(crate) fn at_rest(rate: f64) -> ToyMoves {
        let still = Smoother::at(0.0, GLIDE_SECONDS, rate);
        ToyMoves {
            size: still,
            pace: still,
            consonants: still,
            buzz: still,
            breath: still,
            clock: still,
        }
    }
}

/// Toy's sound for one host sample, as its gauges stand moved, and the note's pitch with the Mod Matrix's bend.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ToyLive {
    pub(crate) pitch: f64,
    /// The lattice's clock in hertz: Clock moved, run faster or slower by Size's move, which moves the formants.
    pub(crate) lattice_clock: f64,
    /// The line's frames one lattice sample reads, before a noisy consonant's own speed.
    pub(crate) frames_a_sample: f64,
    /// How much faster a noisy consonant is read than when built, and its loudness, by Consonants' move.
    pub(crate) consonant_speed: f64,
    pub(crate) consonant_gain: f64,
    pub(crate) buzz: f64,
    pub(crate) breath: f64,
}

/// A smoothed move: its smoother glided one sample toward the Mod Matrix's share.
fn glided(smoother: &mut Smoother, share: f64) -> f64 {
    smoother.set_target(share);
    smoother.advance();
    smoother.value()
}

impl ToyGauges {
    /// The gauges as a voice's moves stand this sample of a note, each move glided one sample toward the Mod Matrix's.
    #[inline]
    pub(crate) fn live(&self, moves: &mut ToyMoves, note: &SampledNote) -> ToyLive {
        let of_type = &note.moves.of_type;
        let clock = self.clock.moved(glided(&mut moves.clock, of_type[type_move::CLOCK]));
        let size = self.size.moved(glided(&mut moves.size, of_type[type_move::SIZE]));
        let lattice_clock = clock * OCTAVE.powf((size - self.size.value) / SEMITONES_AN_OCTAVE);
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
        let frames_a_second =
            TOY_FRAMES_A_SECOND * clock / self.clock.value * pace / self.pace.value;
        ToyLive {
            pitch: note.pitch + note.moves.pitch,
            lattice_clock,
            frames_a_sample: frames_a_second / lattice_clock,
            consonant_speed: f64::from(built.consonant_stretch() / moved.consonant_stretch()),
            consonant_gain,
            buzz: self.buzz.moved(glided(&mut moves.buzz, of_type[type_move::BUZZ])),
            breath: self.breath.moved(glided(&mut moves.breath, of_type[type_move::BREATH])),
        }
    }
}
