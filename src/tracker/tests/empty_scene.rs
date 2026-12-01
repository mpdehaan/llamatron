// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene with no clips in the files a DAW opens: the MIDI file, the General MIDI file and each stem give it a bar,
//! so that the scene after it starts a bar after the scene before it ends, while a scene with clips lasts as long as
//! its longest clip.
#![expect(clippy::expect_used, reason = "a test's helpers fail as the test does")]

use llamatron_engine::realizer::grid::Grid;
use llamatron_engine::realizer::SongRealizer;
use llamatron_engine::units::QUARTERS_A_WHOLE_NOTE;
use llamatron_exporters::midi::{song_file, stems};
use llamatron_importers::reading::read_midi;
use llamatron_math::rational::Rational;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::{scenario, spec};

const SEED: i64 = 7;
/// The scenario's tune lasts two quarter notes, and a bar four.
const TUNE_QUARTERS: i128 = 2;
const BAR_QUARTERS: i128 = 4;

/// The scenario's song, rendered: a tune, a scene with no clips, and the tune again.
fn tune_around_an_empty_scene() -> Grid {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/empty_scene_between.yml");
    let text = std::fs::read_to_string(path).expect("the scenario's set is there");
    let setlist = Setlist::read_text(&text).expect("the scenario's set is valid");
    let song = setlist.get_song(spec::SONG).expect("the song");
    SongRealizer::new(&setlist, song, Some(SEED))
        .render()
        .expect("the song renders")
}

/// A count of quarter notes as a share of a whole note.
fn quarters(count: i128) -> Rational {
    Rational::new(count, QUARTERS_A_WHOLE_NOTE)
}

/// Where the lead's notes start in a MIDI file, in whole notes from the file's start.
fn lead_starts(bytes: &[u8]) -> Vec<Rational> {
    let contents = read_midi(bytes).expect("the file reads back");
    let lead = contents
        .parts
        .iter()
        .find(|part| part.name == scenario::LEAD)
        .expect("the lead's part");
    lead.notes.iter().map(|note| note.start).collect()
}

/// Where the tune's two notes start in each scene that plays it: the first scene from the file's start, and the
/// third after the first scene's own length and the empty scene's bar.
fn starts_a_bar_apart() -> Vec<Rational> {
    let after = quarters(TUNE_QUARTERS + BAR_QUARTERS);
    vec![Rational::ZERO, quarters(1), after, after + quarters(1)]
}

#[test]
fn the_midi_files_give_a_scene_with_no_clips_a_bar() {
    let grid = tune_around_an_empty_scene();
    for general_midi in [false, true] {
        let (name, bytes) = song_file(&grid, spec::SONG, general_midi).expect("the file writes");
        assert_eq!(lead_starts(&bytes), starts_a_bar_apart(), "{name}");
    }
}

#[test]
fn each_stem_gives_a_scene_with_no_clips_a_bar() {
    let grid = tune_around_an_empty_scene();
    let files = stems(&grid, spec::SONG).expect("the stems write");
    assert!(!files.is_empty());
    for (name, bytes) in files {
        assert_eq!(lead_starts(&bytes), starts_a_bar_apart(), "{name}");
    }
}
