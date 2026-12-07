// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An Accompaniment in strum mode strums a clip's chords after everything else in the chain has played them, even
//! when it stands first in the chain, and of several that strum, the last one in the chain strums the clip.

use llamatron_engine::realizer::SongRealizer;
use llamatron_engine::timing::{timed_events, NoteEvent};
use llamatron_math::Rational;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::spec;
use llamatron_tests::accompaniments::{
    accompanied_c_then_f, keys_band, strum, AccompanimentStep, Written, PLAYER_TRACK,
};

const SEED: i64 = 7;
const MIDDLE_OCTAVE: i64 = 4;
const QUARTERS_IN_A_WHOLE_NOTE: i128 = 4;
/// The names the set holds the Accompaniments by: a block-chords figure, and two that strum.
const FIGURE: &str = "short beat chords";
const FIRST_STRUM: &str = "first strum";
const LAST_STRUM: &str = "last strum";
/// How long each strum takes from its first string to its last, in milliseconds.
const NARROW_SPREAD: i64 = 20;
const WIDE_SPREAD: i64 = 60;

/// The notes the player's clip sends, each with its start, end, MIDI number and velocity.
fn sent(set: &Setlist) -> Vec<NoteEvent> {
    let song = set.song(spec::SONG).expect("the scenario's song");
    let grid = SongRealizer::new(set, song, Some(SEED))
        .render()
        .expect("the scenario renders");
    let clip = grid.rows[0]
        .clip_of(PLAYER_TRACK)
        .expect("the player's clip");
    let (notes, _) = timed_events(clip, clip.scale.as_ref()).expect("the clip's notes");
    notes
}

fn short_beat_chords() -> AccompanimentStep {
    AccompanimentStep {
        name: FIGURE,
        settings: keys_band(AccompanimentStyle::ShortBeatChords.word()),
    }
}

/// The starts of the notes that sound before the next beat after the clip's first note.
fn first_chords_starts(notes: &[NoteEvent]) -> Vec<Rational> {
    let beat = Rational::new(1, QUARTERS_IN_A_WHOLE_NOTE);
    let first = notes.first().map_or(Rational::ZERO, |note| note.start);
    let mut starts: Vec<Rational> = notes
        .iter()
        .filter(|note| note.start < first + beat)
        .map(|note| note.start)
        .collect();
    starts.sort();
    starts
}

#[test]
fn a_strum_first_in_the_chain_strums_the_figure_a_later_accompaniment_plays() {
    let figure_alone =
        accompanied_c_then_f(vec![short_beat_chords()], Written::OwnChords, MIDDLE_OCTAVE);
    let together = first_chords_starts(&sent(&figure_alone));
    assert!(together.len() > 1, "the short beat chord has several notes");
    assert!(
        together.iter().all(|start| *start == together[0]),
        "unstrummed, the short beat chord's notes start together: {together:?}"
    );
    let strummed_steps = vec![
        AccompanimentStep {
            name: FIRST_STRUM,
            settings: strum(WIDE_SPREAD),
        },
        short_beat_chords(),
    ];
    let strummed = accompanied_c_then_f(strummed_steps, Written::OwnChords, MIDDLE_OCTAVE);
    let spread = first_chords_starts(&sent(&strummed));
    assert_eq!(
        spread.len(),
        together.len(),
        "the strum keeps every note of the chord"
    );
    let mut distinct = spread.clone();
    distinct.dedup();
    assert_eq!(
        distinct, spread,
        "strummed, each note of the chord starts after the one before: {spread:?}"
    );
}

#[test]
fn of_two_strums_in_a_chain_the_last_strums_the_clip() {
    let step = |name: &'static str, spread: i64| AccompanimentStep {
        name,
        settings: strum(spread),
    };
    let both = vec![
        step(FIRST_STRUM, NARROW_SPREAD),
        step(LAST_STRUM, WIDE_SPREAD),
    ];
    let last_alone = vec![step(LAST_STRUM, WIDE_SPREAD)];
    let first_alone = vec![step(FIRST_STRUM, NARROW_SPREAD)];
    let heard = |steps| {
        sent(&accompanied_c_then_f(
            steps,
            Written::OwnChords,
            MIDDLE_OCTAVE,
        ))
    };
    let from_both = heard(both);
    assert_eq!(from_both, heard(last_alone), "the last strum is heard");
    assert_ne!(from_both, heard(first_alone), "the first strum is not");
}
