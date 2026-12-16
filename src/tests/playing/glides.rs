// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A glided step runs on into the next note only where the track's instrument has Glide on; with Glide off, the
//! render plays the step at its own length.

use llamatron_engine::realizer::{SongRealizer, TEST_SEED};
use llamatron_engine::timing::{timed_events, NoteEvent};
use llamatron_playback::constants::spec;
use llamatron_tests::{read_set, test_names, track_id};

/// The scenario: one pattern whose first step glides into a fifth above, on a MIDI track with Glide on, the lead, and
/// on one with Glide off, the bass.
const SCENARIO: &str = "playing/glides_on_and_off.yml";
const GLIDE_ON: &str = test_names::LEAD;
const GLIDE_OFF: &str = test_names::BASS;

fn notes_of(track: &str) -> Vec<NoteEvent> {
    let setlist = read_set(SCENARIO);
    let song = setlist.song(spec::SONG).expect("the scenario's song");
    let grid =
        SongRealizer::new(&setlist, song, Some(TEST_SEED)).render().expect("the scenario renders");
    let clip = grid.rows[0].clip_of(track_id(song, track)).expect("the track's clip");
    let (notes, _) = timed_events(clip, clip.scale.as_ref()).expect("the clip's notes");
    notes
}

#[test]
fn a_glided_step_runs_on_into_the_next_note_only_where_the_instrument_has_glide_on() {
    let gliding = notes_of(GLIDE_ON);
    assert!(gliding[0].end > gliding[1].start, "Glide on: the first note runs on into the second");
    let plain = notes_of(GLIDE_OFF);
    assert!(
        plain[0].end <= plain[1].start,
        "Glide off: the first note ends where the second starts"
    );
}
