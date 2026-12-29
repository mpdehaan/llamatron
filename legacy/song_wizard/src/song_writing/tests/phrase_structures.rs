// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chorus, or a verse carrying a refrain, written to each phrase structure, by each writer: every line ends as its
//! structure sets (unresolved, partly resolved, or resolved on the last line only), and a line the structure makes from
//! the hook unchanged keeps the hook's rhythm, so that the hook is heard where the structure puts it.

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_music_theory::numeral::{KeyScale, Numeral, I, IV, V, VI};
use llamatron_music_theory::tune::TuneNote;
use llamatron_song_writing::chorus_methods::lines::{LINES, LINE_TICKS};
use llamatron_song_writing::chorus_methods::note_by_note::NoteByNoteWriter;
use llamatron_song_writing::chorus_methods::operations::LineOperation;
use llamatron_song_writing::chorus_methods::phrase_based::PhraseBasedWriter;
use llamatron_song_writing::chorus_methods::phrase_structures::{
    written_chorus, ChorusInputs, LineRole, PhraseStructure, CHORUS_STRUCTURES, REFRAIN_STRUCTURES,
};
use llamatron_song_writing::chorus_methods::writer::Writer;

const SEEDS: [i128; 3] = [1, 17, 40];
/// A chorus's chords, a bar each: two loops of I, V, vi and IV.
const CHORDS: [Numeral; 8] = [I, V, VI, IV, I, V, VI, IV];

/// The notes of one line of a chorus, each placed from the line's start.
fn line_of(notes: &[TuneNote], line: usize) -> Vec<TuneNote> {
    notes
        .iter()
        .filter(|note| note.start / LINE_TICKS == line)
        .map(|note| TuneNote { start: note.start % LINE_TICKS, ..*note })
        .collect()
}

fn rhythm_of(notes: &[TuneNote]) -> Vec<(usize, usize)> {
    notes.iter().map(|note| (note.start, note.length)).collect()
}

/// A chorus by a writer to a structure, from a seed.
fn chorus_by(writer: &dyn Writer, structure: PhraseStructure, seed: i128) -> Vec<TuneNote> {
    let request = ChorusInputs::new(&CHORDS, writer, structure);
    written_chorus(&request, &mut MersenneTwister::new(Seed::Whole(seed)))
}

/// Each writer for a seed: the phrase-based one, and the note-by-note one drawn from the seed.
fn writers(seed: i128) -> Vec<Box<dyn Writer>> {
    let scale = KeyScale::Major;
    let drawn = NoteByNoteWriter::drawn(scale, &mut MersenneTwister::new(Seed::Whole(seed)));
    vec![Box::new(PhraseBasedWriter::on(scale)), Box::new(drawn)]
}

/// A chorus to every structure by every writer on every seed, each with its structure.
fn every_chorus() -> Vec<(PhraseStructure, Vec<TuneNote>)> {
    let structures: Vec<PhraseStructure> =
        CHORUS_STRUCTURES.iter().chain(&REFRAIN_STRUCTURES).copied().collect();
    let mut choruses = Vec::new();
    for seed in SEEDS {
        for writer in writers(seed) {
            choruses.extend(
                structures
                    .iter()
                    .map(|structure| (*structure, chorus_by(writer.as_ref(), *structure, seed))),
            );
        }
    }
    choruses
}

#[test]
fn every_line_ends_at_the_strength_its_plan_sets() {
    for (structure, notes) in every_chorus() {
        assert_endings(&notes, structure);
    }
}

fn assert_endings(notes: &[TuneNote], structure: PhraseStructure) {
    for (place, asked) in structure.lines().iter().enumerate().take(LINES) {
        let line = line_of(notes, place);
        let last = line.last().map(|note| note.degree());
        let ends_well = last.is_some_and(|degree| asked.ending.degrees().contains(&degree));
        assert!(ends_well, "{structure:?}, line {place}: {last:?}");
    }
}

#[test]
fn a_line_made_from_the_hook_unchanged_keeps_the_hooks_rhythm() {
    for (structure, notes) in every_chorus() {
        assert_hook_returns(&notes, structure);
    }
}

fn assert_hook_returns(notes: &[TuneNote], structure: PhraseStructure) {
    let lines = structure.lines();
    let Some(hook_place) = lines.iter().position(|asked| asked.role == LineRole::Hook) else {
        return;
    };
    let hook = rhythm_of(&line_of(notes, hook_place));
    for (place, asked) in lines.iter().enumerate() {
        if asked.role == LineRole::BasedOnHook(&[LineOperation::Repeated]) {
            assert_eq!(rhythm_of(&line_of(notes, place)), hook, "{structure:?}, line {place}");
        }
    }
}
