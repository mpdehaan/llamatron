// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The strokes of an Accompaniment's Guitar style as a Guitar plays them in the WAV export: how much louder an accented
//! stroke is than an unaccented one, on silent strings and in a bar that is playing, and that the Guitar's own Strum
//! chords leaves the style's strokes as they are.

use std::ops::RangeInclusive;

use llamatron_core::data::Data;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::{ChordSymbol, PatternRowWords, StrokeWords};
use llamatron_model::objects::choices::guitar_stroke::GuitarStroke;
use llamatron_model::objects::generators::ready_bars::DEFAULT_READY_BAR;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_type::TrackType;
use llamatron_synthesis::dsp::testing::loudness::WeightedSound;
use llamatron_synthesis::synth::oscillators::guitar::constants::STRUM_CHORDS;
use llamatron_tests_sets::exported_sound::exported_set;

use crate::playing::guitar_strums::{strummed_song_of, strums, style_of};
use crate::synths::guitar_lines::decibels;

/// The strokes of the style's bar that the tests read, by their place in it: its first, accented, on the first beat, and
/// its second, a Down stroke with no accent, on the second.
const SECOND_STROKE: usize = 2;
/// When a stroke's level is read, in seconds after it starts, and the band it is read in, in hertz.
const LEVEL: (f64, f64) = (0.020, 0.220);
const HEARD: (f64, f64) = (20.0, 20_000.0);
/// When the level of a stroke's start is read, in seconds after it starts, long enough for a pick to have crossed all six
/// strings either way, and the band of it, in hertz.
const START: (f64, f64) = (0.0, 0.060);
const PICK: (f64, f64) = (2_000.0, 5_000.0);

/// The first Guitar style, a new Accompaniment's, with its first strokes left out up to a place of its bar.
fn style_from(first: usize) -> GeneratorSettings {
    let stroke = |word: &&str| GuitarStroke::from_word(word).expect("a stroke");
    let strokes = DEFAULT_READY_BAR.strokes.iter().map(stroke);
    let mut bar: Vec<(GuitarStroke, bool)> =
        strokes.zip(DEFAULT_READY_BAR.accents.iter().copied()).collect();
    bar.iter_mut().take(first).for_each(|(stroke, _)| *stroke = GuitarStroke::Nothing);
    style_of(&bar)
}

/// Bars of an E minor chord, a chord a bar, after one bar of rest.
fn bars_after_a_rest(bars: usize) -> Pattern {
    let steps = 1 + bars as i64;
    let mut pattern =
        Pattern::blank(steps, None, TrackType::Normal, Rational::whole(1)).expect("a pattern");
    let third_degree = 3;
    for bar in 1..=bars {
        for (row, value) in [
            (PatternRowWords::DEGREE, Data::whole(third_degree)),
            (PatternRowWords::CHORD, Data::text(ChordSymbol::SCALE_TRIAD)),
        ] {
            pattern.set_value(row, bar, Some(value)).expect("a chord");
        }
    }
    pattern
}

/// The strokes of some bars in the order they start: each one's level, and the level of its start, where the pick is
/// heard, as powers.
struct StrokeLevels {
    levels: Vec<f64>,
    starts: Vec<f64>,
}

/// The levels of the strokes that a style plays of some bars after a bar of rest.
fn stroke_levels(style: &GeneratorSettings, bars: usize) -> StrokeLevels {
    let set = strummed_song_of(bars_after_a_rest(bars), style, &[]);
    let (rate, samples) = exported_set(&set);
    let strums = strums(&set);
    let read = |band: (f64, f64), (from, to): (f64, f64)| {
        let sound = WeightedSound::from_flat_band(&samples, f64::from(rate), band.0..band.1);
        let powers = strums.iter().map(|strum| strum[0].seconds);
        powers.map(|start| sound.power(&(start + from..start + to))).collect()
    };
    StrokeLevels { levels: read(HEARD, LEVEL), starts: read(PICK, START) }
}

/// How much louder an accented stroke on silent strings is than an unaccented one, in decibels.
const ACCENT_LOUDER: RangeInclusive<f64> = 2.5..=3.5;

#[test]
fn an_accented_stroke_on_silent_strings_is_three_decibels_louder_than_an_unaccented_one() {
    let first = |from: usize| stroke_levels(&style_from(from), 1).levels[0];
    let louder = decibels(first(0), first(SECOND_STROKE));
    assert!(ACCENT_LOUDER.contains(&louder), "{louder} dB louder");
}

#[test]
fn an_accented_stroke_of_a_playing_bar_stands_out_from_the_one_before_it() {
    let (bars, least) = (2, 1.5);
    let StrokeLevels { levels, starts } = stroke_levels(&style_from(0), bars);
    let is_struck = |(stroke, _): &(&&str, &bool)| **stroke != StrokeWords::NOTHING;
    let bar = DEFAULT_READY_BAR.strokes.iter().zip(DEFAULT_READY_BAR.accents);
    let accents: Vec<bool> = bar.filter(is_struck).map(|(_, accent)| *accent).collect();
    let strokes = accents.len();
    assert_eq!(levels.len(), bars * strokes, "every stroke sounds");
    let on_beat_four = accents.iter().rposition(|accent| *accent).expect("an accent");
    let over_last = |read: &[f64], place: usize| decibels(read[place], read[place - 1]);
    for bar in 0..bars {
        let louder = over_last(&levels, bar * strokes + on_beat_four);
        assert!(louder >= least, "beat 4 of bar {bar} is {louder} dB louder than the last stroke");
    }
    // The strings of the last accent still ring under the stroke before a bar's first beat, so its start is read.
    let louder = over_last(&starts, strokes);
    assert!(louder >= least, "a bar's first beat starts {louder} dB louder than the last stroke");
}

#[test]
fn a_styles_strokes_sound_the_same_with_the_guitars_strum_chords_on_and_off() {
    let [on, off] = [true, false].map(|strums| {
        let own = [(STRUM_CHORDS, Data::Bool(strums))];
        exported_set(&strummed_song_of(bars_after_a_rest(1), &style_from(0), &own)).1
    });
    assert!(on.iter().any(|sample| *sample != 0.0), "it is heard");
    assert!(on == off, "the same samples");
}
