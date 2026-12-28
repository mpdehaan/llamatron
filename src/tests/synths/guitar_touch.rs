// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the Guitar answers the picking hand, heard in the WAV export: a note picked harder is louder and brighter, and a
//! soft pick is darker than a hard one.

use std::ops::Range;

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::track_type::TrackType;
use llamatron_synthesis::constants::spec::{OSCILLATORS, TYPE};
use llamatron_synthesis::dsp::testing::loudness::WeightedSound;
use llamatron_synthesis::synth::oscillators::guitar::constants::{HARDNESS, NAME};
use llamatron_tests::exported_sound::exported_set;
use llamatron_tests::scenarios::{pattern_of, song_of_pattern};
use llamatron_tests::sounds::{built_in, settings};

use crate::synths::guitar_lines::decibels;

/// When a note's level and its start are read after it starts, in seconds.
const LEVEL: Range<f64> = 0.02..0.22;
const START: Range<f64> = 0.0..0.1;
/// Everything a person hears, the band that makes a string sound bright, and the band a soft pick darkens, in hertz.
const HEARD: Range<f64> = 20.0..20_000.0;
const BRIGHT: Range<f64> = 3_200.0..6_400.0;
const DARKENED: Range<f64> = 1_000.0..2_500.0;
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
/// How much more of a note picked harder is bright at the least, in decibels: a soft and a hard touch, 0.3 and 0.9 of
/// the most, and two nearer ones.
const BRIGHTER: [(i64, i64, f64); 2] = [(38, 114, 3.0), (80, 100, 0.5)];
/// The softest and the hardest pick, in percent, the velocity both play at, and how much darker the soft one is, in
/// decibels.
const SOFTEST_PICK: i64 = 0;
const HARDEST_PICK: i64 = 100;
const PLAYED_AT: i64 = 100;
const DARKER_DECIBELS: f64 = 6.0;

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

/// One note of a song, exported.
struct ExportedNote {
    rate: f64,
    samples: Vec<f64>,
}

impl ExportedNote {
    /// A Guitar with some of its own settings playing a note once at a velocity, on a string at rest.
    fn new(own: &[(&str, Data)], note: DegreeNote, velocity: i64) -> ExportedNote {
        let mut pairs = vec![(TYPE, Data::text(NAME))];
        pairs.extend(own.iter().cloned());
        let guitar = built_in(settings(&[(OSCILLATORS, settings(&pairs))]));
        let mut pattern = pattern_of(&[Some(note.degree)], &[]);
        for (row, value) in
            [(PatternRowWords::OCTAVE, note.octave), (PatternRowWords::VELOCITY, velocity)]
        {
            pattern.set_value(row, 0, Some(Data::whole(value))).expect("the step's value");
        }
        let (rate, samples) = exported_set(&song_of_pattern(pattern, TrackType::Normal, guitar));
        ExportedNote { rate: f64::from(rate), samples }
    }

    /// Its power in a band over some seconds.
    fn power(&self, seconds: &Range<f64>, band: Range<f64>) -> f64 {
        WeightedSound::from_flat_band(&self.samples, self.rate, band).power(seconds)
    }

    /// The share of its start's power that is bright.
    fn bright_share(&self) -> f64 {
        self.power(&START, BRIGHT) / self.power(&START, HEARD)
    }
}

#[test]
fn a_note_picked_harder_is_louder() {
    for apart in LOUDER {
        let level =
            |velocity: i64| ExportedNote::new(&[], apart.note, velocity).power(&LEVEL, HEARD);
        let louder = decibels(level(apart.harder), level(apart.softer));
        assert!((apart.least..=apart.most).contains(&louder), "{apart:?}: {louder} dB");
    }
}

#[test]
fn a_note_picked_harder_is_brighter() {
    let share = |velocity: i64| ExportedNote::new(&[], FRETTED_A, velocity).bright_share();
    for (softer, harder, least) in BRIGHTER {
        let brighter = decibels(share(harder), share(softer));
        assert!(brighter >= least, "{harder} over {softer}: {brighter} dB brighter");
    }
}

#[test]
fn a_soft_pick_is_darker_than_a_hard_one() {
    let middle = |hardness: i64| {
        let own = [(HARDNESS, Data::whole(hardness))];
        ExportedNote::new(&own, FRETTED_A, PLAYED_AT).power(&START, DARKENED)
    };
    let darker = decibels(middle(HARDEST_PICK), middle(SOFTEST_PICK));
    assert!(darker >= DARKER_DECIBELS, "the soft pick is {darker} dB darker");
}
