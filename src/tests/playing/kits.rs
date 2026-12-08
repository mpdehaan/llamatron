// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit pattern as a person hears it: the hits of a step sound together, each with its own velocity, accent and chance,
//! and a saved set has every hit of the set it was saved from.

use llamatron_engine::realizer::SongRealizer;
use llamatron_engine::units::QUARTERS_A_WHOLE_NOTE;
use llamatron_exporters::midi::{song_file, SongFileKind};
use llamatron_importers::reading::read_midi;
use llamatron_math::rational::Rational;
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::file_format::GmDrum;
use llamatron_names::spec;
use llamatron_tests::read_set;

const A_KIT_PATTERN: &str = "playing/a_kit_pattern.yml";
const SEED: i64 = 7;
/// The step of the snare's hit, counted from 0, and the velocity its accent makes of it.
const SNARE_STEP: i128 = 2;
const KICK_VELOCITY: i64 = 100;
const HAT_VELOCITY: i64 = 60;
const ACCENTED_SNARE_VELOCITY: i64 = 90;

/// Every note a set's MIDI file holds, by its start, its pitch and its velocity, in that order.
fn exported_notes(setlist: &Setlist) -> Vec<(Rational, i64, i64)> {
    let song = setlist.song(spec::SONG).expect("the song");
    let grid = SongRealizer::new(setlist, song, Some(SEED))
        .render()
        .expect("the song renders");
    let (_, bytes) = song_file(&grid, spec::SONG, SongFileKind::Plain).expect("the file writes");
    let contents = read_midi(&bytes).expect("the file reads back");
    let mut notes = Vec::new();
    for note in contents.parts.iter().flat_map(|part| &part.notes) {
        notes.push((note.start, note.pitch, note.velocity));
    }
    notes.sort();
    notes
}

#[test]
fn the_hits_of_a_step_sound_together_and_a_hit_with_no_chance_never_does() {
    let start = Rational::ZERO;
    let snare_start = Rational::new(SNARE_STEP, QUARTERS_A_WHOLE_NOTE);
    assert_eq!(
        exported_notes(&read_set(A_KIT_PATTERN)),
        [
            (start, GmDrum::KICK, KICK_VELOCITY),
            (start, GmDrum::CLOSED_HAT, HAT_VELOCITY),
            (snare_start, GmDrum::SNARE, ACCENTED_SNARE_VELOCITY),
        ]
    );
}

#[test]
fn a_saved_set_has_every_hit() {
    let setlist = read_set(A_KIT_PATTERN);
    let written = dump_file_layout(&as_file_layout(&setlist.to_data()));
    let read = Setlist::read_text(&written).expect("a saved set reads");
    assert_eq!(read.to_data(), setlist.to_data());
}
