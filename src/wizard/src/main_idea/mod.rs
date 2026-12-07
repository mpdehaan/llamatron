// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's main idea: a sung hook two bars long, over the chorus's first two chords, chosen from many candidates
//! when the song is made (WIZ-28.23 to WIZ-28.27). Every rhythm row is tried in every shape, twice; each candidate is
//! scored on the measures of a good hook, weighted; and one is drawn from the top band by the song's seed, never simply
//! the single highest, so that two songs do not share the safest hook.

pub mod build;
pub mod rhythm;
pub mod shape;

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::hook_measures::{
    compact_range, long_note_on_chord, longest_note, plain_contour, recovered_leap,
    short_into_long, single_peak_on_stress, stresses_agree,
};
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::TuneNote;

use crate::draws::{Draws, Source};
use crate::main_idea::rhythm::{Row, RHYTHM_FAMILIES};
use crate::main_idea::shape::{pitches, SHAPE_FAMILIES};
use crate::subgenre::EIGHTHS_IN_A_BAR;

/// How many times each rhythm row is tried in each shape, each with its own drawn start and surprise.
const TRIES_A_SHAPE: usize = 2;
/// The top band: every candidate within a tenth of the best score, or the best eight, whichever is more.
const TOP_BAND_SHARE: f64 = 0.9;
const TOP_BAND_LEAST: usize = 8;

/// A measure of a hook that reads the notes alone, and its weight in the score.
struct Measure {
    measure: fn(&[TuneNote]) -> f64,
    weight: f64,
}

/// The measures that read the notes alone, weighted as WIZ-28.25 weighs them; the long note's place on its chord is
/// weighed apart, since it reads the chords too.
const MEASURES: [Measure; 6] = [
    Measure {
        measure: short_into_long,
        weight: 8.0,
    },
    Measure {
        measure: recovered_leap,
        weight: 7.0,
    },
    Measure {
        measure: single_peak_on_stress,
        weight: 6.0,
    },
    Measure {
        measure: plain_contour,
        weight: 7.0,
    },
    Measure {
        measure: compact_range,
        weight: 4.0,
    },
    Measure {
        measure: stresses_agree,
        weight: 5.0,
    },
];
const LONG_NOTE_ON_CHORD_WEIGHT: f64 = 7.0;

/// The main idea: its notes over two bars.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MainIdea {
    pub notes: Vec<TuneNote>,
}

/// A candidate main idea and its score.
struct Candidate {
    notes: Vec<TuneNote>,
    score: f64,
}

/// The main idea over the chorus's first two chords, chosen from the candidates' top band by the song's seed.
pub fn choose_main_idea(chords: &[Numeral], draws: &Draws) -> MainIdea {
    let mut band = top_band(candidates(chords, draws));
    let place = draws.from(Source::HookPick).choice_place(band.len().max(1));
    let notes = if place < band.len() {
        band.swap_remove(place).notes
    } else {
        Vec::new()
    };
    MainIdea { notes }
}

/// Every candidate: each rhythm row of each family, in each shape, tried twice, scored.
fn candidates(chords: &[Numeral], draws: &Draws) -> Vec<Candidate> {
    let mut rhythms = draws.from(Source::HookRhythm);
    let mut pitch_draws = draws.from(Source::HookPitches);
    let rows: Vec<_> = RHYTHM_FAMILIES
        .iter()
        .flat_map(|family| family.rows(&mut rhythms))
        .collect();
    let mut candidates = Vec::new();
    for row in &rows {
        candidates.extend(candidates_of_row(row, chords, &mut pitch_draws));
    }
    candidates
}

/// One rhythm row's candidates: the row in each shape, tried twice, scored.
fn candidates_of_row(
    row: &Row,
    chords: &[Numeral],
    pitch_draws: &mut MersenneTwister,
) -> Vec<Candidate> {
    let mut candidates = Vec::new();
    for shape in SHAPE_FAMILIES
        .iter()
        .flat_map(|shape| [*shape; TRIES_A_SHAPE])
    {
        let notes = pitches(shape, row, chords, pitch_draws);
        let score = score_of(&notes, chords);
        candidates.push(Candidate { notes, score });
    }
    candidates
}

/// A candidate's score: its measures, weighted, as a share of the most it could score.
fn score_of(notes: &[TuneNote], chords: &[Numeral]) -> f64 {
    let alone: f64 = MEASURES
        .iter()
        .map(|each| (each.measure)(notes) * each.weight)
        .sum();
    let tones = longest_note(notes)
        .and_then(|longest| chords.get(longest.start / EIGHTHS_IN_A_BAR))
        .map(|chord| chord.tones_in_key())
        .unwrap_or_default();
    let on_chord = long_note_on_chord(notes, &tones) * LONG_NOTE_ON_CHORD_WEIGHT;
    let most: f64 =
        MEASURES.iter().map(|each| each.weight).sum::<f64>() + LONG_NOTE_ON_CHORD_WEIGHT;
    (alone + on_chord) / most
}

/// The candidates within a tenth of the best, or the best eight where that is more, best first, each figure once.
fn top_band(mut candidates: Vec<Candidate>) -> Vec<Candidate> {
    candidates.sort_by(|one, other| other.score.total_cmp(&one.score));
    candidates.dedup_by(|one, other| one.notes == other.notes);
    let best = candidates.first().map_or(0.0, |candidate| candidate.score);
    let within = candidates
        .iter()
        .filter(|candidate| candidate.score >= best * TOP_BAND_SHARE)
        .count();
    candidates.truncate(within.max(TOP_BAND_LEAST));
    candidates
}
