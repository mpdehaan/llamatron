// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a trait that is no player's rhythm is found in a made song: the plan of the tune's lines, the notes the tune
//! stands on, and the chords. A trait that nothing here finds is not played.

use llamatron_music_theory::numeral::{KeyScale, Numeral, I, III, IV, V, VI, VII};
use llamatron_song_writing::chart::{Chart, Section};
use llamatron_song_writing::chorus_methods::phrase_structures::PhraseStructure;
use llamatron_song_writing::testing::MadeFrom;
use llamatron_song_writing::traits::{chords, scale, tune, Trait};

/// A trait, and whether a song has it.
type Reader = (&'static Trait, fn(&Chart) -> bool);

const READERS: [Reader; 6] = [
    (&tune::HOOK_ON_EVERY_LINE, |chart| has_line_plan(chart, PhraseStructure::Aaaa)),
    (&tune::STATEMENT_AGAIN_DEPARTURE_TITLE, |chart| has_line_plan(chart, PhraseStructure::Aaba)),
    (&scale::MAJOR_FIVE_NOTE_SCALE, is_on_the_major_five_notes),
    (&chords::THREE_PLAIN_CHORDS, plays_only_the_plain_chords),
    (&chords::FLAT_SIDE_CHORDS, plays_a_flat_side_chord),
    (&chords::FOUR_CHORD_LOOP, plays_the_four_chord_loop),
];

/// The degrees of the major key's five-note scale.
const MAJOR_FIVE_NOTES: [i64; 5] = [1, 2, 3, 5, 6];
const PLAIN_CHORDS: [Numeral; 3] = [I, IV, V];
/// The degrees whose chords stand on the lowered notes: the third, the sixth and the seventh.
const FLAT_SIDE: [i64; 3] = [3, 6, 7];
/// The four chords of the loop, in a major key and in its relative minor.
const MAJOR_LOOP: [Numeral; 4] = [I, V, VI, IV];
const MINOR_LOOP: [Numeral; 4] = [I, III, VI, VII];

/// Whether a made song has a trait that is no player's rhythm.
pub(super) fn is_heard(marked: &Trait, made: &MadeFrom<'_>) -> bool {
    let reader = READERS.iter().find(|(read, _)| *read == marked);
    reader.is_some_and(|(_, has)| has(made.chart))
}

fn has_line_plan(chart: &Chart, plan: PhraseStructure) -> bool {
    chart.main_tune().is_some_and(|tune| tune.plan.structure == plan)
}

fn is_on_the_major_five_notes(chart: &Chart) -> bool {
    let is_major = chart.frame.scale == KeyScale::Major;
    let has_five = |notes: &[_]| -> bool { are_on(notes, &MAJOR_FIVE_NOTES) };
    is_major && chart.main_tune().is_some_and(|tune| has_five(&tune.notes))
}

fn are_on(notes: &[llamatron_music_theory::tune::TuneNote], degrees: &[i64]) -> bool {
    notes.iter().all(|note| degrees.contains(&note.degree()))
}

/// Whether the song is made of the first, fourth and fifth chords, all three of them.
fn plays_only_the_plain_chords(chart: &Chart) -> bool {
    let played: Vec<Numeral> = chart.sections.iter().flat_map(|each| each.chords.clone()).collect();
    played.iter().all(|chord| PLAIN_CHORDS.contains(chord))
        && PLAIN_CHORDS.iter().all(|chord| played.contains(chord))
}

fn plays_a_flat_side_chord(chart: &Chart) -> bool {
    let is_minor = chart.frame.scale == KeyScale::Minor;
    let is_flat = |chord: &Numeral| {
        FLAT_SIDE.contains(&chord.degree()) && (is_minor || chord.chord_scale().is_some())
    };
    chart.sections.iter().flat_map(|section| &section.chords).any(is_flat)
}

fn plays_the_four_chord_loop(chart: &Chart) -> bool {
    let four = match chart.frame.scale {
        KeyScale::Major => MAJOR_LOOP,
        KeyScale::Minor => MINOR_LOOP,
    };
    let loops = |section: &Section| {
        let mut bars = section.chords.windows(four.len());
        bars.any(|bars| four.iter().all(|chord| bars.contains(chord)))
    };
    chart.sections.iter().any(loops)
}
