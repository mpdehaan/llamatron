// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which way the pick moves for each note that a clip or a style of the Accompaniment plays on a Guitar: a line is
//! picked down and up by its written rhythm, whatever groove or loose timing moves it, and a style's strokes are its
//! own.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::choices::guitar_stroke::GuitarStroke;
use llamatron_model::objects::generators::musician::LOOSENESS;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_synthesis::constants::spec::{OSCILLATORS, TYPE};
use llamatron_synthesis::synth::note_details::PickStroke;
use llamatron_synthesis::synth::oscillators::guitar::constants::NAME;
use llamatron_tests::scenarios::song_of_pattern;
use llamatron_tests::sounds::{built_in, settings};

use super::guitar_strums::{strummed_song, strumming, strums, style_of};
use super::musician::{heard, musician, played_by};
use super::repeated_notes::swung;

/// A bar of eighth notes, and how loose the Musician that plays it is.
const EIGHTHS: usize = 8;
const LOOSEST: i64 = 3;

/// A bar of eighth notes on one string of a Guitar.
fn bar_of_eighths() -> Setlist {
    let eighth = Rational::new(1, EIGHTHS as i128);
    let mut bar = Pattern::blank(EIGHTHS as i64, None, TrackType::Normal, eighth).expect("a bar");
    for step in 0..EIGHTHS {
        bar.set_value(PatternRowWords::DEGREE, step, Some(Data::whole(1))).expect("a note");
    }
    let guitar = built_in(settings(&[(OSCILLATORS, settings(&[(TYPE, Data::text(NAME))]))]));
    song_of_pattern(bar, TrackType::Normal, guitar)
}

/// When each note of the lead's clip starts, and its stroke.
fn starts_and_strokes(set: &Setlist) -> (Vec<Rational>, Vec<PickStroke>) {
    let stroke = |note: &llamatron_engine::timing::NoteEvent| note.details.marks.style.stroke;
    let notes = heard(set);
    (notes.iter().map(|note| note.start).collect(), notes.iter().map(stroke).collect())
}

#[test]
fn a_line_is_picked_down_and_up_by_its_written_rhythm_whatever_its_feel() {
    use PickStroke::{Down, Up};
    let mut loose = musician();
    loose.set(&LOOSENESS, Some(LOOSEST)).expect("as loose as it goes");
    let (written, straight) = starts_and_strokes(&bar_of_eighths());
    let (moved, felt) = starts_and_strokes(&played_by(swung(bar_of_eighths()), loose));
    assert_ne!(moved, written, "the groove and the Musician move the notes");
    let alternate = [Down, Up, Down, Up, Down, Up, Down, Up];
    assert_eq!(straight, alternate, "with no feel");
    assert_eq!(felt, alternate, "with a swing groove and a loose Musician");
}

/// Strokes of a style, and the way the pick moves for every string of each.
const STYLE_STROKES: [(GuitarStroke, PickStroke); 4] = [
    (GuitarStroke::Down, PickStroke::Down),
    (GuitarStroke::Up, PickStroke::Up),
    (GuitarStroke::Mute, PickStroke::Down),
    (GuitarStroke::Stab, PickStroke::Down),
];

#[test]
fn every_string_of_a_styles_stroke_is_played_the_way_the_stroke_goes() {
    for (stroke, pick) in STYLE_STROKES {
        for strum in strums(&strummed_song(&strumming(stroke), &[])) {
            let played: Vec<PickStroke> = strum.iter().map(|note| note.style.stroke).collect();
            assert!(played.iter().all(|played| *played == pick), "{stroke:?}: {played:?}");
        }
    }
}

/// A bar of strokes, each accented or not, and the velocity of each one's first note, the chord's being 100.
type BarVelocities<'a> = (&'a [(GuitarStroke, bool)], &'a [i64]);

#[test]
fn an_upstroke_of_a_style_is_nine_tenths_as_strong_as_the_same_stroke_down() {
    use GuitarStroke::{Down, Mute, Stab, String1, Up};
    let bars: &[BarVelocities<'_>] = &[
        (&[(Down, false), (Up, false)], &[100, 90]),
        (&[(Down, true), (Up, true), (Down, false), (Up, false)], &[100, 90, 80, 72]),
        (&[(Mute, false)], &[50]),
        (&[(Stab, false)], &[100]),
        (&[(String1, false)], &[100]),
    ];
    for (bar, velocities) in bars {
        let strums = strums(&strummed_song(&style_of(bar), &[]));
        let first: Vec<i64> = strums.iter().map(|strum| strum[0].velocity).collect();
        assert_eq!(first[..velocities.len()], **velocities, "{bar:?}");
    }
}

#[test]
fn one_string_that_a_style_plucks_in_eighth_notes_is_picked_down_and_up() {
    let plucked = strums(&strummed_song(&strumming(GuitarStroke::String1), &[]));
    let strokes: Vec<PickStroke> = plucked.iter().map(|strum| strum[0].style.stroke).collect();
    for pair in strokes.chunks(PAIR) {
        assert_eq!(pair, [PickStroke::Down, PickStroke::Up], "{strokes:?}");
    }
}
