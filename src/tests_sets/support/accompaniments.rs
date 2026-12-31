// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Songs whose clip of two chords plays through a Style, built through the model's own operations as the window's pages
//! build them.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::plain::PlainValue;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::generators::accompaniment::{AccompanimentMode, MODE, SPREAD, STYLE};
use llamatron_model::objects::generators::constants::generators::ACCOMPANIMENT;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec;

use crate::scenarios::{add_generator_to_clip, song_of_pattern, switched_on};
use crate::{test_names, track_id};

/// The degrees of the two bars' chords, I and IV, and the notes of each chord.
const CHORD_DEGREES: [i64; 2] = [1, 4];
const TRIAD_NOTES: i64 = 3;

/// A Style in keys/band mode with a figure.
pub fn keys_band(style: &str) -> GeneratorSettings {
    let mut accompaniment = GeneratorSettings::of_kind(ACCOMPANIMENT).expect("a Style");
    accompaniment.set(&MODE, Some(AccompanimentMode::KeysBand)).expect("keys/band mode");
    accompaniment.store(STYLE.id(), &PlainValue::Text(style.to_string())).expect("a style");
    accompaniment
}

/// A Style in strum mode whose strum takes a number of milliseconds from its first string to its last.
pub fn strum(spread: i64) -> GeneratorSettings {
    let mut accompaniment = GeneratorSettings::of_kind(ACCOMPANIMENT).expect("a Style");
    accompaniment.set(&MODE, Some(AccompanimentMode::Strum)).expect("strum mode");
    accompaniment.set(&SPREAD, Some(spread)).expect("a spread");
    accompaniment
}

/// A song in C major whose lead plays a bar of C and then a bar of F, written in an octave, through a Style built into
/// its clip.
pub fn c_then_f_through_the_clips_style(accompaniment: GeneratorSettings, octave: i64) -> Setlist {
    let mut set = c_then_f(octave);
    add_generator_to_clip(&mut set, test_names::LEAD, ACCOMPANIMENT, accompaniment);
    set
}

/// The same song with the Style built into the lead's track, as the track's page sets one.
pub fn c_then_f_through_the_tracks_style(accompaniment: GeneratorSettings, octave: i64) -> Setlist {
    let accompaniment = switched_on(accompaniment);
    let mut set = c_then_f(octave);
    let song = set.song_mut(spec::SONG).expect("the scenario's song");
    let lead = track_id(song, test_names::LEAD);
    let track = song.track_mut(lead).expect("the lead");
    track.set_built_in(ACCOMPANIMENT, Some(&accompaniment)).expect("the track's Style");
    set
}

fn c_then_f(octave: i64) -> Setlist {
    let drum_kit = Instrument::general_midi(None).expect("the drum kit");
    song_of_pattern(chords_pattern(octave), TrackType::Normal, drum_kit)
}

/// A triad on each of the chord degrees in an octave, a bar each.
fn chords_pattern(octave: i64) -> Pattern {
    let bar = Rational::whole(1);
    let steps = CHORD_DEGREES.len() as i64;
    let mut pattern = Pattern::blank(steps, None, TrackType::Normal, bar).expect("a pattern");
    for (step, degree) in CHORD_DEGREES.iter().enumerate() {
        let values = [
            (PatternRowWords::DEGREE, *degree),
            (PatternRowWords::OCTAVE, octave),
            (PatternRowWords::CHORD, TRIAD_NOTES),
        ];
        for (row, value) in values {
            pattern.set_value(row, step, Some(Data::whole(value))).expect("the step");
        }
    }
    pattern
}
