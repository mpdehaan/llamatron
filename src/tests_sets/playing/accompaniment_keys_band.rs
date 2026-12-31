// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Style in keys/band mode turns a clip's chords into a figure under the tune: a bar of C and a bar of F become a
//! walking line, or block chords on the beats, and every figure plays over each chord.

use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_music_theory::constants::units::{
    HALF_STEPS_PER_OCTAVE, MAJOR_SIXTH, MAJOR_THIRD, PERFECT_FIFTH,
};
use llamatron_tests_sets::accompaniments::{
    c_then_f_through_the_clips_style, c_then_f_through_the_tracks_style, keys_band,
};
use llamatron_tests_sets::scenarios::{first_clip, heard_chords};
use llamatron_tests_sets::test_names;

/// The octave a bass part is written in, and the octave a keyboard's chords are written in.
const BASS_OCTAVE: i64 = 3;
const MIDDLE_OCTAVE: i64 = 4;
/// The beats of a bar of four.
const QUARTERS_IN_A_BAR: i128 = 4;
/// The pitch classes of the roots of the two bars' chords.
const C_CLASS: i64 = 0;
const F_CLASS: i64 = 5;

/// What the lead sounds: each note or chord's start, and its MIDI numbers, lowest first.
fn heard(style: AccompanimentStyle, octave: i64) -> Vec<(Rational, Vec<i64>)> {
    let set = c_then_f_through_the_clips_style(keys_band(style.word()), octave);
    heard_chords(&first_clip(&set, test_names::LEAD))
}

/// The pitch class of the lowest of the first notes that start in a bar, counted from 0.
fn first_class_in(heard: &[(Rational, Vec<i64>)], bar: i128) -> Option<i64> {
    let (_, pitches) = heard.iter().find(|(start, _)| start.floor() == bar)?;
    pitches.first().map(|lowest| lowest.rem_euclid(HALF_STEPS_PER_OCTAVE))
}

fn quarter(beats: i128) -> Rational {
    Rational::new(beats, QUARTERS_IN_A_BAR)
}

#[test]
fn walking_bass_walks_through_each_chord_and_into_the_next() {
    let line: Vec<i64> = heard(AccompanimentStyle::WalkingBass, BASS_OCTAVE)
        .into_iter()
        .map(|(_, pitches)| pitches[0])
        .collect();
    let c = BASS_OCTAVE * HALF_STEPS_PER_OCTAVE;
    let f = c + F_CLASS;
    let half_step = 1;
    let expected = vec![
        c,
        c + MAJOR_THIRD,
        c + PERFECT_FIFTH,
        f + half_step,
        f,
        f + MAJOR_THIRD,
        f + PERFECT_FIFTH,
        c + half_step,
    ];
    assert_eq!(line, expected);
}

#[test]
fn short_beat_chords_strike_the_clips_own_chords_on_every_beat() {
    let played = heard(AccompanimentStyle::ShortBeatChords, MIDDLE_OCTAVE);
    let c = MIDDLE_OCTAVE * HALF_STEPS_PER_OCTAVE;
    let f = c + F_CLASS;
    let triad_and_octave = |root: i64| {
        vec![root, root + MAJOR_THIRD, root + PERFECT_FIFTH, root + HALF_STEPS_PER_OCTAVE]
    };
    let mut expected = Vec::new();
    for (bar, root) in [c, f].into_iter().enumerate() {
        for beat in 0..QUARTERS_IN_A_BAR {
            let start = quarter(bar as i128 * QUARTERS_IN_A_BAR + beat);
            expected.push((start, triad_and_octave(root)));
        }
    }
    assert_eq!(played, expected);
}

#[test]
fn a_style_built_into_the_track_plays_as_the_clips_own() {
    let style = AccompanimentStyle::WalkingBass;
    let set = c_then_f_through_the_tracks_style(keys_band(style.word()), BASS_OCTAVE);
    let of_track = heard_chords(&first_clip(&set, test_names::LEAD));
    assert_eq!(of_track, heard(style, BASS_OCTAVE));
}

/// Some styles start after the beat, and some lines start on another note than the root.
#[test]
fn every_style_plays_over_each_chord_and_starts_on_one_of_its_notes_or_its_sixth() {
    for &style in AccompanimentStyle::ALL {
        for octave in [BASS_OCTAVE, MIDDLE_OCTAVE] {
            let played = heard(style, octave);
            for (bar, root) in [(0, C_CLASS), (1, F_CLASS)] {
                let first = first_class_in(&played, bar)
                    .map(|class| (class - root).rem_euclid(HALF_STEPS_PER_OCTAVE));
                let starts = [0, MAJOR_THIRD, PERFECT_FIFTH, MAJOR_SIXTH];
                assert!(
                    first.is_some_and(|above| starts.contains(&above)),
                    "{style:?} in octave {octave} bar {bar}: {played:?}"
                );
            }
        }
    }
}
