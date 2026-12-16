// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A step with no velocity of its own as a person hears it in the export: at its track's Default velocity, else the
//! song's, never silent; the song's Default velocity changed is heard; and a velocity of 0 plays at the softest, as
//! before, never taken as a step with none.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::realizer::{SongRealizer, TEST_SEED};
use llamatron_exporters::midi::{song_file, SongFileKind};
use llamatron_importers::reading::read_midi;
use llamatron_midi::MIN_VELOCITY;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::{DEFAULT_SONG_VELOCITY, DEFAULT_VELOCITY};
use llamatron_playback::constants::spec;
use llamatron_tests::{read_set, set_text};

const DEFAULT_VELOCITY_SET: &str = "playing/default_velocity.yml";
/// The second step's own velocity, and the Default velocity of the second track, as the set writes them.
const TYPED_VELOCITY: i64 = 110;
const SOFT_TRACK_VELOCITY: i64 = 70;
/// The first step's velocity left blank, and the same step written at 0.
const BLANK_VELOCITY: &str = "velocity: [~, 110]";
const ZERO_VELOCITY: &str = "velocity: [0, 110]";

/// The velocities of each track's notes in the set's MIDI export, a list a track, in the tracks' order.
fn exported_velocities(setlist: &Setlist) -> Vec<Vec<i64>> {
    let song = setlist.song(spec::SONG).expect("the song");
    let grid =
        SongRealizer::new(setlist, song, Some(TEST_SEED)).render().expect("the song renders");
    let (_, bytes) = song_file(&grid, spec::SONG, SongFileKind::Plain).expect("the file writes");
    let contents = read_midi(&bytes).expect("the file reads back");
    contents
        .parts
        .iter()
        .map(|part| part.notes.iter().map(|note| note.velocity).collect())
        .collect()
}

#[test]
fn a_step_with_no_velocity_plays_at_its_tracks_default_velocity_else_the_songs() {
    assert_eq!(
        exported_velocities(&read_set(DEFAULT_VELOCITY_SET)),
        [vec![DEFAULT_SONG_VELOCITY, TYPED_VELOCITY], vec![SOFT_TRACK_VELOCITY, TYPED_VELOCITY],]
    );
}

#[test]
fn the_songs_default_velocity_changed_is_heard_in_the_export() {
    let quieter = 48;
    let mut setlist = read_set(DEFAULT_VELOCITY_SET);
    let song = setlist.song_mut(spec::SONG).expect("the song");
    song.set(&DEFAULT_VELOCITY, Some(quieter)).expect("a velocity MIDI allows");
    assert_eq!(
        exported_velocities(&setlist),
        [vec![quieter, TYPED_VELOCITY], vec![SOFT_TRACK_VELOCITY, TYPED_VELOCITY]]
    );
}

#[test]
fn a_step_at_velocity_zero_plays_at_the_softest_never_at_the_default() {
    let text = set_text(DEFAULT_VELOCITY_SET);
    assert!(text.contains(BLANK_VELOCITY), "the set writes its blank step");
    let zero = Setlist::read_text(&text.replace(BLANK_VELOCITY, ZERO_VELOCITY)).expect("it reads");
    assert_eq!(
        exported_velocities(&zero),
        [vec![MIN_VELOCITY, TYPED_VELOCITY], vec![MIN_VELOCITY, TYPED_VELOCITY]]
    );
}
