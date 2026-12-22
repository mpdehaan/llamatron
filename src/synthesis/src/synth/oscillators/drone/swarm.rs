// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's swarm: how many oscillators stand in the ring, where each sits in pitch and between the speakers, how loud
//! each is, and which it pulls (`../llamatron_designs/notes/synthesis/DRONE.md`, section 9).
//!
//! The oscillators alternate Osc 1's and Osc 2's wave and pitch, two to a pair; the first pair is Drone's two
//! oscillators as they were before the swarm. The further pairs' detuning under Unison takes the first ring of Szabo's
//! measured offsets (`dsp/unison.rs`), Spread sets every further oscillator about its pitch by the outer rings of the
//! same offsets, and the pairs step out evenly from the middle to the speakers, panned so that left and right always sum
//! to the same level in the middle.

use llamatron_math::constants::units::PAIR;

use super::settings::DroneTuning;
use crate::dsp::unison::classic_cents;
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
/// How far from the middle the outermost oscillators sit with every voice in the ring, a share of the way to one side,
/// and how much nearer the middle each voice fewer brings them: at the speakers with six, four fifths of the way with
/// four.
const MOST_WIDTH: f64 = 1.0;
const WIDTH_A_VOICE: f64 = 0.1;
/// Where among Szabo's seven offsets the first ring stands, sharp and flat of the middle.
const CLASSIC_SHARP: usize = 4;
const CLASSIC_FLAT: usize = 2;
/// Which of Szabo's seven offsets each further oscillator takes of Spread, the outermost (the flattest) taking all
/// of it: Osc 1's on either side of its pitch, Osc 2's likewise and mirrored, so that no two beat in step.
const CLASSIC_FLATTEST: usize = 0;
const CLASSIC_SECOND_FLAT: usize = 1;
const CLASSIC_SECOND_SHARP: usize = 5;
const CLASSIC_SHARPEST: usize = 6;
const SPREAD_OFFSETS: [usize; MOST_VOICES - FEWEST_VOICES] =
    [CLASSIC_SECOND_SHARP, CLASSIC_SECOND_FLAT, CLASSIC_FLATTEST, CLASSIC_SHARPEST];
/// How many times more each further oscillator's own weather moves it at a Spread, in cents: three times at the
/// starting 20 cents.
const SPREAD_CENTS_A_DRIFT: f64 = 10.0;

/// Each oscillator's level on the left and on the right.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct StereoLevels {
    pub(super) left: [f64; MOST_VOICES],
    pub(super) right: [f64; MOST_VOICES],
}

/// The ring as a patch compiles it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Swarm {
    voices: usize,
    /// Each pair's distance from the first, in half steps, and the share of Detune added to it.
    pair_semitones: [f64; MOST_PAIRS],
    detune_shares: [f64; MOST_PAIRS],
    /// Each oscillator's offset of Szabo's in cents that Spread scales, none for the first pair's, and the widest of them,
    /// which takes the whole Spread; and how many times its own weather moves each oscillator.
    spread_offsets: [f64; MOST_VOICES],
    widest: f64,
    drift_scales: [f64; MOST_VOICES],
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
    pub(super) fn new(voices: usize, tuning: DroneTuning, spread_cents: f64) -> Swarm {
        let classic = classic_cents();
        let widest = classic[CLASSIC_FLATTEST].abs();
        let further = |oscillator: usize| oscillator.checked_sub(FEWEST_VOICES);
        let spread_offsets = std::array::from_fn(|oscillator| match further(oscillator) {
            Some(place) => classic[SPREAD_OFFSETS[place]],
            None => 0.0,
        });
        let drift_scales = std::array::from_fn(|oscillator| match further(oscillator) {
            Some(_) => 1.0 + spread_cents / SPREAD_CENTS_A_DRIFT,
            None => 1.0,
        });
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
        Swarm {
            voices,
            pair_semitones,
            detune_shares,
            spread_offsets,
            widest,
            drift_scales,
            levels: Swarm::stereo_levels(voices),
        }
    }

    /// Each oscillator's level on each side: each of Osc 1's and Osc 2's oscillators together as loud as one, and each
    /// pair placed further out than the one before, Osc 2's on the other side from Osc 1's, reaching wider as the ring
    /// grows, its left and right summing to its level.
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

    /// Where an oscillator sits from left (-1) to right (1): the pairs stepping evenly out from the first, nearest the
    /// middle, to the last, at how wide the ring reaches, each pair's Osc 1 on the other side from the last pair's and
    /// its Osc 2 mirrored; one pair sits in the middle.
    fn place(oscillator: usize, pairs: usize, voices: usize) -> f64 {
        if pairs == 1 {
            return 0.0;
        }
        let width = MOST_WIDTH - WIDTH_A_VOICE * (MOST_VOICES - voices) as f64;
        let pair = pair(oscillator);
        let is_flipped = (group(oscillator) == OSC2_GROUP) != (pair % PAIR == 1);
        let side = if is_flipped { -1.0 } else { 1.0 };
        side * width * (pair + 1) as f64 / pairs as f64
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

    /// Each oscillator's distance from its place in the first pair in half steps, at a Detune and a Spread in cents: its
    /// pair's distance and its share of Spread, the widest offset taking all of it.
    pub(super) fn semitones(&self, detune_cents: f64, spread_cents: f64) -> [f64; MOST_VOICES] {
        std::array::from_fn(|oscillator| {
            let pair = pair(oscillator);
            let detuned = self.detune_shares[pair] * detune_cents / CENTS_A_SEMITONE;
            let spread =
                spread_cents * self.spread_offsets[oscillator] / self.widest / CENTS_A_SEMITONE;
            self.pair_semitones[pair] + detuned + spread
        })
    }

    /// How many times its own weather moves each oscillator: once for the first pair's.
    pub(super) fn drift_scales(&self) -> &[f64; MOST_VOICES] {
        &self.drift_scales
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
