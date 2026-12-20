// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's swarm: how many oscillators stand in the ring, where each sits in pitch and between the speakers, how loud
//! each is, and which it pulls (`.claude/notes/synthesis/DRONE.md`, section 9).
//!
//! The oscillators alternate Osc 1's and Osc 2's wave and pitch, two to a pair; the first pair is Drone's two
//! oscillators as they were before the swarm. The further pairs' detuning under Unison takes the first ring of Szabo's
//! measured offsets, and their places between the speakers are the Ultrasawrus's (`dsp/unison.rs`, after Surge XT,
//! GPL-3.0-or-later), panned so that left and right always sum to the same level in the middle.

use llamatron_math::constants::units::PAIR;

use super::settings::DroneTuning;
use crate::dsp::unison::{classic_cents, pan_place};
use crate::dsp::{CENTS_A_SEMITONE, SEMITONES_AN_OCTAVE};

/// The fewest and the most oscillators in the ring, and the most pairs of them.
pub(super) const FEWEST_VOICES: usize = 2;
pub(super) const MOST_VOICES: usize = 6;
pub(super) const MOST_PAIRS: usize = MOST_VOICES / PAIR;
/// Which of a pair's oscillators is Osc 2's.
pub(super) const OSC2_GROUP: usize = 1;
/// Where a part's draw stands that stood after the first pair's before the swarm: the howl's phase and the band's
/// drift. The further oscillators' draws follow it, so that two voices draw as they always did.
pub(super) const COMPANION_SLOT: usize = PAIR;
/// A fifth, in half steps.
const FIFTH: f64 = 7.0;
/// How far from the middle the outermost oscillators sit with every voice in the ring, a share of the way to one side.
const MOST_WIDTH: f64 = 0.75;
/// Where among the classic seven offsets the first ring stands, sharp and flat of the middle.
const CLASSIC_SHARP: usize = 4;
const CLASSIC_FLAT: usize = 2;

/// Each oscillator's level on the left and on the right.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct StereoLevels {
    pub(super) left: [f64; MOST_VOICES],
    pub(super) right: [f64; MOST_VOICES],
}

/// The ring as a patch compiles it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Swarm {
    voices: usize,
    /// Each pair's distance from the first, in half steps, and the share of Detune added to it.
    pair_semitones: [f64; MOST_PAIRS],
    detune_shares: [f64; MOST_PAIRS],
    /// Each oscillator's level on each side, before Balance.
    levels: StereoLevels,
}

/// Which of Osc 1's and Osc 2's wave and pitch an oscillator of the ring takes.
#[inline]
pub(super) fn group(oscillator: usize) -> usize {
    oscillator % PAIR
}

/// Which pair an oscillator of the ring stands in.
#[inline]
pub(super) fn pair(oscillator: usize) -> usize {
    oscillator / PAIR
}

/// Where an oscillator's draw stands among a part's draws: the first pair's first, then the companion's, then the
/// further oscillators'.
pub(super) fn slot(oscillator: usize) -> usize {
    if oscillator < COMPANION_SLOT {
        oscillator
    } else {
        oscillator + 1
    }
}

impl Swarm {
    pub(super) fn new(voices: usize, tuning: DroneTuning) -> Swarm {
        let classic = classic_cents();
        let pair_semitones: [f64; MOST_PAIRS] = std::array::from_fn(|pair| {
            let pair = pair as f64;
            match tuning {
                DroneTuning::Unison => 0.0,
                DroneTuning::Octaves => SEMITONES_AN_OCTAVE * pair,
                DroneTuning::Fifths => FIFTH * pair,
                // The first pair on the note, each further pair on the next odd harmonic: the third, then the fifth.
                DroneTuning::Just => SEMITONES_AN_OCTAVE * (PAIR as f64 * pair + 1.0).log2(),
            }
        });
        let detune_shares = match tuning {
            DroneTuning::Unison => [0.0, 1.0, classic[CLASSIC_FLAT] / classic[CLASSIC_SHARP]],
            _ => [0.0; MOST_PAIRS],
        };
        Swarm { voices, pair_semitones, detune_shares, levels: Swarm::stereo_levels(voices) }
    }

    /// Each oscillator's level on each side: each of Osc 1's and Osc 2's oscillators together as loud as one, and each
    /// pair placed as the Ultrasawrus places its saws, Osc 2's on the other side from Osc 1's, reaching wider as the
    /// ring grows, its left and right summing to its level.
    fn stereo_levels(voices: usize) -> StereoLevels {
        let pairs = voices.div_ceil(PAIR);
        let mut levels = StereoLevels::default();
        for oscillator in 0..voices {
            let members = (voices + PAIR - 1 - group(oscillator)) / PAIR;
            let level = 1.0 / (members as f64).sqrt();
            let place = Swarm::place(oscillator, pairs, voices);
            levels.left[oscillator] = level * (1.0 + place);
            levels.right[oscillator] = level * (1.0 - place);
        }
        levels
    }

    /// Where an oscillator sits from left (-1) to right (1): its pair's place among the pairs, Osc 2's mirrored, times
    /// how wide the ring reaches; one pair sits in the middle.
    fn place(oscillator: usize, pairs: usize, voices: usize) -> f64 {
        if pairs == 1 {
            return 0.0;
        }
        let width =
            MOST_WIDTH * (voices - FEWEST_VOICES) as f64 / (MOST_VOICES - FEWEST_VOICES) as f64;
        let side = if group(oscillator) == OSC2_GROUP { -1.0 } else { 1.0 };
        side * width * pan_place(pair(oscillator), pairs)
    }

    /// How many oscillators stand in the ring.
    pub(super) fn voices(&self) -> usize {
        self.voices
    }

    /// How many sides the oscillators make different: one while every oscillator sits in the middle, else two.
    pub(super) fn channels(&self) -> usize {
        if self.voices > FEWEST_VOICES {
            PAIR
        } else {
            1
        }
    }

    /// Each pair's distance from the first in half steps, at a Detune in cents.
    pub(super) fn pair_semitones(&self, detune_cents: f64) -> [f64; MOST_PAIRS] {
        std::array::from_fn(|pair| {
            self.pair_semitones[pair] + self.detune_shares[pair] * detune_cents / CENTS_A_SEMITONE
        })
    }

    /// Each oscillator's level on each side, Balance crossfading Osc 1's oscillators into Osc 2's.
    pub(super) fn levels(&self, balance: f64) -> StereoLevels {
        let mut levels = self.levels;
        for oscillator in 0..self.voices {
            let crossfade = if group(oscillator) == OSC2_GROUP { balance } else { 1.0 - balance };
            levels.left[oscillator] = crossfade * self.levels.left[oscillator];
            levels.right[oscillator] = crossfade * self.levels.right[oscillator];
        }
        levels
    }

    /// The oscillators an oscillator's wrap nudges: its neighbors either side in the ring, once each.
    pub(super) fn neighbors(&self, oscillator: usize) -> impl Iterator<Item = usize> {
        let next = (oscillator + 1) % self.voices;
        let before = (oscillator + self.voices - 1) % self.voices;
        let count = if next == before { 1 } else { PAIR };
        [next, before].into_iter().take(count)
    }

    /// The share of a wrap's nudge the howl takes, so that the whole ring pulls it as hard as two oscillators do.
    pub(super) fn howl_share(&self) -> f64 {
        FEWEST_VOICES as f64 / self.voices as f64
    }
}
