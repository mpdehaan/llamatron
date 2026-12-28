// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An Accompaniment in guitar mode with Chords from set strums the chords of the track it names: one chord held under
//! another track's bar of C and bar of F is fretted and struck as C, then as F.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::generators::parts::parts_of;
use llamatron_math::Rational;
use llamatron_model::objects::generators::constants::generators::ACCOMPANIMENT;
use llamatron_model::objects::generators::{GeneratorSettings, CHORDS_FROM};
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_tests::accompaniments::{
    accompanied_c_then_f, chords_track, AccompanimentStep, ClipContent, PLAYER_TRACK,
};
use llamatron_tests::scenarios::first_clip;
/// The octave the held chord is written in.
const MIDDLE_OCTAVE: i64 = 4;
/// The pitch classes of the chords' roots and of the note F's chord has that C's has not, its third, A.
const F_CLASS: i64 = 5;
const A_CLASS: i64 = 9;

/// The pitch classes the player's track sounds in a bar, its clip written as given.
fn classes_in_bar(written: ClipContent, bar: i128) -> Vec<i64> {
    let mut guitar = GeneratorSettings::of_kind(ACCOMPANIMENT).expect("an Accompaniment");
    guitar.set(&CHORDS_FROM, Some(chords_track())).expect("the chords track");
    let step = AccompanimentStep { name: PLAYER_TRACK, settings: guitar };
    let set = accompanied_c_then_f(vec![step], written, MIDDLE_OCTAVE);
    let clip = first_clip(&set, PLAYER_TRACK);
    let sounds = clip.resolved_sounds().expect("the clip's sounds");
    let (start, end) = (Rational::whole(bar), Rational::whole(bar + 1));
    parts_of(&sounds)
        .iter()
        .filter(|part| part.is_note() && part.start >= start && part.start < end)
        .flat_map(|part| part.notes())
        .map(|note| note.midi.rem_euclid(HALF_STEPS_PER_OCTAVE))
        .collect()
}

#[test]
fn a_guitar_with_chords_from_strums_the_other_tracks_chords() {
    let second_bar = classes_in_bar(ClipContent::HeldChordUnderChordsTrack, 1);
    assert!(second_bar.contains(&F_CLASS), "{second_bar:?}");
    assert!(second_bar.contains(&A_CLASS), "{second_bar:?}");
}

/// A guitar whose clip writes no note of its own strums the other track's chords for the clip's whole length
/// (3545 A).
#[test]
fn a_guitar_with_chords_from_and_an_empty_clip_strums_the_other_tracks_chords() {
    let second_bar = classes_in_bar(ClipContent::NothingUnderChordsTrack, 1);
    assert!(second_bar.contains(&F_CLASS), "{second_bar:?}");
    assert!(second_bar.contains(&A_CLASS), "{second_bar:?}");
}
