// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song written as notes to read says each note by its beat and its name, bar by bar.

use super::constants::STYLE;
use super::sketch::sketched_songs;
use crate::song_measures::song_notes::song_notes;

/// A section of three bars: a guitar strums a chord and then strikes one short loud note, a bass plays the same bar
/// twice, and a kick is struck once.
const SONG: &str =
    "verse 3 over I IV | guitar 0+12=60 1+12=64 24+2=60@130 | bass 0+12=36 48+12=36 | kick 48+3=36";
/// The guitar's mean velocity is 110 and its mean length (1 + 1 + 1/6) / 3 of a beat.
const NOTES: &str = "\
verse 1, 3 bars, Energy 5: I IV I
  guitar     110  0.72  1:C3+E3  3:C3'! | - | -
  bass       100  1.00  1:C1 | = | -
  kick       100  0.25  - | 1 | -";

#[test]
fn a_song_as_notes_says_every_note_by_its_beat_and_its_name() {
    let style = sketched_songs(SONG);
    let text = song_notes(STYLE, &style.songs[0]);
    assert!(text.ends_with(NOTES), "{text}");
}
