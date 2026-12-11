// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The track's own behavior beyond one setting: its two octaves never cross, and a drum track's notes never move.

use super::*;
use crate::objects::setlist::Setlist;

/// The octaves the made-up track reaches, and a transposition.
const LOW: i64 = 3;
const HIGH: i64 = 5;
const UP_A_THIRD: i64 = 2;

fn track(kind: TrackKind) -> Track {
    Track::new(kind, Instrument::off())
}

#[test]
fn a_lowest_octave_above_the_highest_is_refused_and_the_track_unchanged() {
    let mut track = track(TrackKind::Normal);
    assert!(track.set_octave(&HIGHEST_OCTAVE, Some(HIGH)).is_ok());
    assert!(track.set_octave(&LOWEST_OCTAVE, Some(LOW)).is_ok());
    let before = track.clone();
    assert!(track.set_octave(&LOWEST_OCTAVE, Some(HIGH + 1)).is_err());
    assert!(track.set_octave(&HIGHEST_OCTAVE, Some(LOW - 1)).is_err());
    assert_eq!(track, before);
    let set = Setlist::empty().expect("an empty set");
    let read = Track::from_data(&track.to_data(), &set).expect("a track it wrote reads");
    assert_eq!((read.own(&LOWEST_OCTAVE), read.own(&HIGHEST_OCTAVE)), (Some(LOW), Some(HIGH)));
}

#[test]
fn a_drum_track_plays_no_transposition_whatever_it_holds() {
    for (kind, played) in [(TrackKind::Normal, UP_A_THIRD), (TrackKind::Drum, 0)] {
        let mut track = track(kind);
        assert!(track.set(&TRANSPOSE, Some(UP_A_THIRD)).is_ok());
        assert_eq!(track.transpose(), played);
    }
}
