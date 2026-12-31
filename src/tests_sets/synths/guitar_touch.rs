// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the Guitar answers the picking hand, heard in the WAV export: a note picked harder is louder.

use std::ops::Range;

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::track_type::TrackType;
use llamatron_synthesis::constants::spec::{OSCILLATORS, TYPE};
use llamatron_synthesis::dsp::testing::loudness::WeightedSound;
use llamatron_synthesis::synth::oscillators::guitar::constants::NAME;
use llamatron_tests_sets::exported_sound::exported_set;
use llamatron_tests_sets::instruments::built_in;
use llamatron_tests_sets::scenarios::{pattern_of, song_of_pattern};
use llamatron_tests_sound::sounds::settings;

use crate::synths::guitar_lines::decibels;

/// When a note's level is read after it starts, in seconds, and everything a person hears, in hertz.
const LEVEL: Range<f64> = 0.02..0.22;
const HEARD: Range<f64> = 20.0..20_000.0;
/// A2 on the G string's second fret, and the open low E string's E1, each as its degree and octave in C major.
const FRETTED_A: DegreeNote = DegreeNote { degree: 6, octave: 4 };
const LOW_E: DegreeNote = DegreeNote { degree: 3, octave: 3 };
/// How much louder a note picked harder is, in decibels.
const LOUDER: [TouchesApart; 4] = [
    TouchesApart { note: FRETTED_A, softer: 80, harder: 100, least: 2.5, most: 3.5 },
    TouchesApart { note: FRETTED_A, softer: 40, harder: 127, least: 13.0, most: 17.0 },
    TouchesApart { note: LOW_E, softer: 80, harder: 100, least: 2.5, most: 3.5 },
    TouchesApart { note: LOW_E, softer: 40, harder: 127, least: 13.0, most: 17.0 },
];

/// A note of C major.
#[derive(Clone, Copy, Debug)]
struct DegreeNote {
    degree: i64,
    octave: i64,
}

/// A note picked softer and harder, and how much louder the harder one is at the least and at the most, in decibels.
#[derive(Clone, Copy, Debug)]
struct TouchesApart {
    note: DegreeNote,
    softer: i64,
    harder: i64,
    least: f64,
    most: f64,
}

/// The power of a note that a Guitar plays once at a velocity, on a string at rest, in the export of its song.
fn exported_power(note: DegreeNote, velocity: i64) -> f64 {
    let guitar = built_in(settings(&[(OSCILLATORS, settings(&[(TYPE, Data::text(NAME))]))]));
    let mut pattern = pattern_of(&[Some(note.degree)], &[]);
    for (row, value) in
        [(PatternRowWords::OCTAVE, note.octave), (PatternRowWords::VELOCITY, velocity)]
    {
        pattern.set_value(row, 0, Some(Data::whole(value))).expect("the step's value");
    }
    let (rate, samples) = exported_set(&song_of_pattern(pattern, TrackType::Normal, guitar));
    WeightedSound::from_flat_band(&samples, f64::from(rate), HEARD).power(&LEVEL)
}

#[test]
fn a_note_picked_harder_is_louder() {
    for apart in LOUDER {
        let power = |velocity: i64| exported_power(apart.note, velocity);
        let louder = decibels(power(apart.harder), power(apart.softer));
        assert!((apart.least..=apart.most).contains(&louder), "{apart:?}: {louder} dB");
    }
}
