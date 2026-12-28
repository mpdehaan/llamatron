// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An Accompaniment in keys/band mode turns chords into a figure under the tune: one chord held under another track's
//! bar of C and bar of F becomes a walking line through both, a clip that writes its own chords plays them as block
//! chords on the beats, and every style starts each chord on the chord's root, whichever way the chords are heard.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::generators::CHORDS_FROM;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_tests::accompaniments::{
    built_into_the_track_over_c_then_f, chords_track, keys_band, keys_band_over_c_then_f,
    ClipContent, PLAYER_TRACK,
};
use llamatron_tests::scenarios::{first_clip, heard_chords};
/// The octave a bass part is written in, and the octave a keyboard's chords are written in.
const BASS_OCTAVE: i64 = 3;
const MIDDLE_OCTAVE: i64 = 4;
/// The beats of a bar of four.
const QUARTERS_IN_A_BAR: i128 = 4;
/// The pitch classes of C and F, the roots of the two bars' chords, and the half steps of a major third and a perfect
/// fifth above a root.
const C_CLASS: i64 = 0;
const F_CLASS: i64 = 5;
const MAJOR_THIRD: i64 = 4;
const PERFECT_FIFTH: i64 = 7;

/// What the player's track sounds: each note or chord's start, and its MIDI numbers, lowest first.
fn heard(
    style: AccompanimentStyle,
    written: ClipContent,
    octave: i64,
) -> Vec<(Rational, Vec<i64>)> {
    let set = keys_band_over_c_then_f(style.word(), written, octave);
    heard_chords(&first_clip(&set, PLAYER_TRACK))
}

/// The lowest pitch class struck at a time, where a note starts then.
fn class_at(heard: &[(Rational, Vec<i64>)], time: Rational) -> Option<i64> {
    let (_, pitches) = heard.iter().find(|(start, _)| *start == time)?;
    pitches.first().map(|lowest| lowest.rem_euclid(HALF_STEPS_PER_OCTAVE))
}

fn quarter(beats: i128) -> Rational {
    Rational::new(beats, QUARTERS_IN_A_BAR)
}

#[test]
fn walking_bass_walks_one_held_chord_through_each_chord_the_chords_track_plays() {
    let line: Vec<i64> =
        heard(AccompanimentStyle::WalkingBass, ClipContent::HeldChordUnderChordsTrack, BASS_OCTAVE)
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
    let played = heard(AccompanimentStyle::ShortBeatChords, ClipContent::OwnChords, MIDDLE_OCTAVE);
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

/// An Accompaniment built into the player's track, as the track's Accompaniment tab sets one, walks the held chord
/// through the chords track's chords as one listed on the clip does (3543 A).
#[test]
fn walking_bass_built_into_the_track_walks_through_the_chords_tracks_chords() {
    let style = AccompanimentStyle::WalkingBass;
    let mut accompaniment = keys_band(style.word());
    accompaniment.set(&CHORDS_FROM, Some(chords_track())).expect("the chords track");
    let written = ClipContent::HeldChordUnderChordsTrack;
    let set = built_into_the_track_over_c_then_f(accompaniment, written, BASS_OCTAVE);
    let built_in = heard_chords(&first_clip(&set, PLAYER_TRACK));
    assert_eq!(built_in, heard(style, written, BASS_OCTAVE), "as one listed on the clip plays");
}

/// A clip with no notes of its own whose Accompaniment follows the chords track plays each style over that track's
/// chords for the clip's whole length, starting each chord on its root (3545 A).
#[test]
fn every_style_fills_an_empty_clip_over_the_chords_tracks_chords() {
    let bar = Rational::whole(1);
    for &style in AccompanimentStyle::ALL {
        let played = heard(style, ClipContent::NothingUnderChordsTrack, MIDDLE_OCTAVE);
        let named = format!("{style:?}");
        assert_eq!(class_at(&played, Rational::ZERO), Some(C_CLASS), "{named}: {played:?}");
        assert_eq!(class_at(&played, bar), Some(F_CLASS), "{named}: {played:?}");
    }
}

#[test]
fn every_style_starts_each_chord_on_its_root_from_a_chords_track_and_from_the_clips_own_chords() {
    let bar = Rational::whole(1);
    let ways = [
        (ClipContent::HeldChordUnderChordsTrack, BASS_OCTAVE),
        (ClipContent::OwnChords, MIDDLE_OCTAVE),
    ];
    for &style in AccompanimentStyle::ALL {
        for (written, octave) in ways {
            let played = heard(style, written, octave);
            let named = format!("{style:?} {written:?}");
            assert_eq!(class_at(&played, Rational::ZERO), Some(C_CLASS), "{named}");
            assert_eq!(class_at(&played, bar), Some(F_CLASS), "{named}");
        }
    }
}
