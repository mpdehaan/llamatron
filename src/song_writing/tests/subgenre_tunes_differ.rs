// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tunes of every subgenre differ where their types of song and their weights say they should (WIZ-59.57): over a
//! run of songs, each subgenre's tunes are measured (the types of song drawn, the main tune's structures and bars, the
//! chorus's notes a bar and span, and how far the verse sits under the chorus), and any two subgenres whose settings
//! for the tune differ measure differently.

use std::collections::BTreeSet;

use llamatron_music_theory::tune::TuneNote;
use llamatron_song_writing::chart::Chart;
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::chorus_methods::phrase_structures::PhraseStructure;
use llamatron_song_writing::chorus_methods::twelve_bar::TwelveBarForm;
use llamatron_song_writing::chorus_methods::MelodyMethod;
use llamatron_song_writing::contrast::ContrastStrengths;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::shares::WeightedChoices;
use llamatron_song_writing::song_type::SongType;
use llamatron_song_writing::subgenre::Subgenre;

const SEEDS: std::ops::Range<i64> = 1..17;
/// The measures are rounded to tenths, so that two runs of different tunes are told apart and noise is not.
const TENTHS: f64 = 10.0;

/// What a subgenre's run of songs measures.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct SubgenreMetrics {
    song_types: BTreeSet<SongType>,
    structures: BTreeSet<PhraseStructure>,
    bars: BTreeSet<usize>,
    notes_a_bar: i64,
    span: i64,
    verse_under: i64,
}

fn span_of(notes: &[TuneNote]) -> i64 {
    let highest = notes.iter().map(|note| note.step).max().unwrap_or(0);
    let lowest = notes.iter().map(|note| note.step).min().unwrap_or(0);
    highest - lowest
}

/// A mean of some values, in tenths.
fn mean_in_tenths(values: &[f64]) -> i64 {
    let mean = values.iter().sum::<f64>() / values.len().max(1) as f64;
    (mean * TENTHS).round() as i64
}

/// How far a song's verse peaks under its chorus, where it has both.
fn verse_under(chart: &Chart) -> Option<f64> {
    let (verse, chorus) = (chart.verse.as_ref()?, chart.chorus.as_ref()?);
    let peak = |notes: &[TuneNote]| notes.iter().map(|note| note.step).max().unwrap_or(0);
    Some((peak(&chorus.notes) - peak(&verse.notes)) as f64)
}

fn measures_of(subgenre: &'static Subgenre) -> SubgenreMetrics {
    let charts: Vec<Chart> =
        SEEDS.map(|seed| Chart::write(&WizardChoices::new(subgenre, seed))).collect();
    let tunes: Vec<_> = charts.iter().filter_map(|chart| chart.chorus.as_ref()).collect();
    let notes_a_bar: Vec<f64> =
        tunes.iter().map(|tune| tune.notes.len() as f64 / tune.plan.bars.max(1) as f64).collect();
    let spans: Vec<f64> = tunes.iter().map(|tune| span_of(&tune.notes) as f64).collect();
    let unders: Vec<f64> = charts.iter().filter_map(verse_under).collect();
    SubgenreMetrics {
        song_types: charts.iter().map(|chart| chart.song_type).collect(),
        structures: tunes.iter().map(|tune| tune.plan.structure).collect(),
        bars: tunes.iter().map(|tune| tune.plan.bars).collect(),
        notes_a_bar: mean_in_tenths(&notes_a_bar),
        span: mean_in_tenths(&spans),
        verse_under: mean_in_tenths(&unders),
    }
}

/// What a subgenre sets that shapes its tunes: its types of song, its melody method, its phrase structures, its
/// twelve-bar forms and its contrast.
#[derive(PartialEq)]
struct TuneSettings {
    song_types: Vec<SongType>,
    writer: MelodyMethod,
    structures: Vec<PhraseStructure>,
    forms: Vec<TwelveBarForm>,
    contrast: ContrastStrengths,
}

/// The values of a list, where a subgenre states it.
fn values_of<T: Copy>(list: Option<&WeightedChoices<T>>) -> Vec<T> {
    let entries = list.map_or(&[][..], WeightedChoices::entries);
    entries.iter().map(|share| share.value).collect()
}

fn tune_settings(subgenre: &Subgenre) -> TuneSettings {
    let presets = &subgenre.by_type;
    TuneSettings {
        song_types: subgenre.song_types.entries().iter().map(|share| share.value).collect(),
        writer: subgenre.melody_method,
        structures: values_of(presets.chorus.as_ref().map(|chorus| &chorus.structures)),
        forms: values_of(presets.twelve_bar_forms.as_ref()),
        contrast: subgenre.contrast,
    }
}

/// A subgenre measured.
type Measured = (&'static Subgenre, SubgenreMetrics);

/// Every two subgenres whose settings for the tune differ, each with its measures.
fn pairs_that_differ(measured: &[Measured]) -> Vec<(&Measured, &Measured)> {
    let mut pairs = Vec::new();
    for (place, first) in measured.iter().enumerate() {
        pairs.extend(
            measured[place + 1..]
                .iter()
                .filter(|second| tune_settings(first.0) != tune_settings(second.0))
                .map(|second| (first, second)),
        );
    }
    pairs
}

#[test]
fn subgenres_whose_tune_settings_differ_write_tunes_that_measure_differently() {
    let measured: Vec<Measured> =
        SUBGENRES.iter().map(|subgenre| (*subgenre, measures_of(subgenre))).collect();
    for ((first, first_measures), (second, second_measures)) in pairs_that_differ(&measured) {
        assert_ne!(
            first_measures, second_measures,
            "{} and {} measure alike",
            first.name, second.name
        );
    }
}
