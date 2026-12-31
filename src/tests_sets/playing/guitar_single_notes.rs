// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Single notes between the chords of a clip that an Accompaniment's Guitar style plays: each is heard at its own time
//! in the WAV export while the chord rings, on a Guitar and on a synth with no strings.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::choices::guitar_stroke::GuitarStroke;
use llamatron_model::objects::generators::accompaniment::LET_RING;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::pattern::Pattern;
use llamatron_synthesis::constants::spec::{BASIC, OSCILLATORS, TYPE};
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::NAME;
use llamatron_tests_sets::exported_sound::exported_set;
use llamatron_tests_sets::instruments::built_in;
use llamatron_tests_sets::scenarios::pattern_of;
use llamatron_tests_sound::sounds::settings;
use llamatron_tests_sound::synth_playing::{power_at, RATE};

use super::guitar_strums::{accompanied_song_of, strums, style_of};
use crate::synths::guitar_lines::decibels;

/// The clip's quarter notes, as degrees of C major and octaves: a C major triad that sounds for the whole bar, and a D,
/// an F and an A over it, none of them a note of the chord or an octave of one.
const DEGREES: [Option<i64>; 4] = [Some(1), Some(2), Some(4), Some(6)];
const OCTAVES: [i64; 4] = [4, 5, 5, 5];
const TRIAD: i64 = 3;
/// The eighth notes of a bar.
const EIGHTHS: usize = 8;
/// When the level at a note's pitch is read, in seconds from the note's start: while the last note sounds, and while it
/// does; and the least rise of the level there, in decibels.
const BEFORE: (f64, f64) = (-0.320, -0.020);
const AFTER: (f64, f64) = (0.020, 0.320);
const LEAST_RISE: f64 = 10.0;

/// A chord that sounds for a bar, and a single note on each beat after it.
fn chord_under_single_notes() -> Pattern {
    let mut bar = pattern_of(&DEGREES, &[]);
    for (step, octave) in OCTAVES.iter().enumerate() {
        bar.set_value(PatternRowWords::OCTAVE, step, Some(Data::whole(*octave)))
            .expect("an octave");
    }
    let whole_bar = Data::fraction(Rational::whole(1));
    for (row, value) in
        [(PatternRowWords::CHORD, Data::whole(TRIAD)), (PatternRowWords::GATE, whole_bar)]
    {
        bar.set_value(row, 0, Some(value)).expect("a chord that sounds for the bar");
    }
    bar
}

/// A style whose strings ring and whose bar has one stroke, on its first beat.
fn one_stroke_a_bar() -> GeneratorSettings {
    let mut bar = [(GuitarStroke::Nothing, false); EIGHTHS];
    bar[0] = (GuitarStroke::Down, false);
    let mut style = style_of(&bar);
    style.set(&LET_RING, Some(true)).expect("the strings ring");
    style
}

#[test]
fn each_single_note_between_a_styles_chords_is_heard_at_its_time_on_a_guitar_and_on_a_basic() {
    for oscillators in [NAME, BASIC] {
        let sound = settings(&[(OSCILLATORS, settings(&[(TYPE, Data::text(oscillators))]))]);
        let set =
            accompanied_song_of(chord_under_single_notes(), &one_stroke_a_bar(), built_in(sound));
        let (rate, samples) = exported_set(&set);
        let rate = f64::from(rate);
        let left: Vec<f32> = samples.iter().step_by(PAIR).map(|sample| *sample as f32).collect();
        let played = strums(&set);
        assert_eq!(played.len(), DEGREES.len(), "{oscillators}: the chord and each note");
        for note in played.iter().skip(1).map(|strum| &strum[0]) {
            let place = |seconds: f64| ((note.seconds + seconds) * rate) as usize;
            // The reading is of samples at RATE, at which the export's sound is as much higher as RATE is over its own.
            let hertz = frequency_of(note.pitch as f64) * RATE / rate;
            let level = |(from, to)| power_at(&left[place(from)..place(to)], hertz);
            let rise = decibels(level(AFTER), level(BEFORE));
            assert!(rise >= LEAST_RISE, "{oscillators}, note {}: {rise} dB louder", note.pitch);
        }
    }
}
