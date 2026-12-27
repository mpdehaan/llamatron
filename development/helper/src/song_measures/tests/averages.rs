// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The averages of a style's songs count its forms and say how often and how each player plays.

use super::sketch::sketched_songs;
use crate::song_measures::averages::style_averages;

/// Two songs: in the first the bass plays two notes over two bars of its first verse alone; in the second one note, an
/// octave over the lowest of the first song's and softer, over four bars.
const SONGS: &str =
    "verse 2 | bass 0+12=36 24+12=40 // verse 2 | kick 0+2=36 ;; verse 4 | bass 0+12=48@80";
/// The bass plays in two of the three verses: a note a bar in one and a quarter of one in the other, at 100 and at 80,
/// a mean pitch of 38 and one of 48.
const BASS: &str = "  bass        67%   0.6 a bar  velocity  90  G1   (C1 to C2), 1.00 beats";
const FORMS: [&str; 2] = [
    "   1  verse and refrain: verse",
    "   1  verse and refrain: verse, verse",
];

#[test]
fn the_averages_count_the_forms_and_say_how_each_player_plays() {
    let text = style_averages(&sketched_songs(SONGS));
    let lines: Vec<&str> = text.lines().collect();
    for expected in FORMS.iter().chain([&BASS]) {
        assert!(lines.contains(expected), "{expected} in\n{text}");
    }
}
