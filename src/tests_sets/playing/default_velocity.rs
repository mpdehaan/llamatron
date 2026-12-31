// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A step with no velocity of its own as a person hears it in the export: never silent, and the same whatever its song's
//! Default velocity; and a velocity of 0 plays at the softest, never taken as a step with none.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_exporters::midi::SongFileKind;
use llamatron_importers::reading::read_midi;
use llamatron_midi::MIN_VELOCITY;
use llamatron_model::objects::pattern::rows::DEFAULT_STEP_VELOCITY;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::DEFAULT_VELOCITY;
use llamatron_playback::constants::spec;
use llamatron_tests_sets::{read_set, set_text, with_replaced};

use super::midi_file;

const DEFAULT_VELOCITY_SET: &str = "playing/default_velocity.yml";
/// The second step's own velocity, as the set writes it.
const TYPED_VELOCITY: i64 = 110;
/// The first step's velocity left blank, and the same step written at 0.
const BLANK_VELOCITY: &str = "velocity: [~, 110]";
const ZERO_VELOCITY: &str = "velocity: [0, 110]";

/// The velocities of each track's notes in the set's MIDI export, a list a track, in the tracks' order.
fn exported_velocities(setlist: &Setlist) -> Vec<Vec<i64>> {
    let contents =
        read_midi(&midi_file(setlist, SongFileKind::Plain)).expect("the file reads back");
    contents
        .parts
        .iter()
        .map(|part| part.notes.iter().map(|note| note.velocity).collect())
        .collect()
}

#[test]
fn a_step_with_no_velocity_plays_the_same_whatever_its_songs_default_velocity() {
    let quieter = 48;
    let mut setlist = read_set(DEFAULT_VELOCITY_SET);
    let song = setlist.song_mut(spec::SONG).expect("the song");
    song.set(&DEFAULT_VELOCITY, Some(quieter)).expect("a velocity MIDI allows");
    assert_eq!(exported_velocities(&setlist), [[DEFAULT_STEP_VELOCITY, TYPED_VELOCITY]]);
}

#[test]
fn a_step_at_velocity_zero_plays_at_the_softest_never_at_the_default() {
    let written = set_text(DEFAULT_VELOCITY_SET);
    let text = with_replaced(written, &[(BLANK_VELOCITY, ZERO_VELOCITY)]);
    let zero = Setlist::read_text(&text).expect("it reads");
    assert_eq!(exported_velocities(&zero), [[MIN_VELOCITY, TYPED_VELOCITY]]);
}
