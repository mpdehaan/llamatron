// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tunes of every subgenre differ where their kinds of song and their weights say they should (WIZ-59.57): over a
//! run of songs, each subgenre's tunes are measured (the kinds of song drawn, the main tune's plans and bars, the
//! chorus's notes a bar and span, and how far the verse sits under the chorus), and any two subgenres whose settings
//! for the tune differ measure differently.

use std::collections::BTreeSet;

use llamatron_music_theory::tune::TuneNote;
use llamatron_wizard::chart::{Chart, Choices};
use llamatron_wizard::chorus_methods::plans::LinePlan;
use llamatron_wizard::chorus_methods::twelve_bar::TwelveBarForm;
use llamatron_wizard::chorus_methods::ChorusWriter;
use llamatron_wizard::contrast::ContrastStrengths;
use llamatron_wizard::genres::SUBGENRES;
use llamatron_wizard::song_kind::SongKind;
use llamatron_wizard::subgenre::Subgenre;

const SEEDS: std::ops::Range<i64> = 1..17;
/// The measures are rounded to tenths, so that two runs of different tunes are told apart and noise is not.
const TENTHS: f64 = 10.0;

/// What a subgenre's run of songs measures.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Measures {
    kinds: BTreeSet<SongKind>,
    plans: BTreeSet<LinePlan>,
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

fn measures_of(subgenre: &'static Subgenre) -> Measures {
    let charts: Vec<Chart> = SEEDS
        .map(|seed| Chart::write(&Choices::new(subgenre, seed)))
        .collect();
    let tunes: Vec<_> = charts
        .iter()
        .filter_map(|chart| chart.chorus.as_ref())
        .collect();
    let notes_a_bar: Vec<f64> = tunes
        .iter()
        .map(|tune| tune.notes.len() as f64 / tune.bars.max(1) as f64)
        .collect();
    let spans: Vec<f64> = tunes
        .iter()
        .map(|tune| span_of(&tune.notes) as f64)
        .collect();
    let unders: Vec<f64> = charts.iter().filter_map(verse_under).collect();
    Measures {
        kinds: charts.iter().map(|chart| chart.kind).collect(),
        plans: tunes.iter().map(|tune| tune.plan).collect(),
        bars: tunes.iter().map(|tune| tune.bars).collect(),
        notes_a_bar: mean_in_tenths(&notes_a_bar),
        span: mean_in_tenths(&spans),
        verse_under: mean_in_tenths(&unders),
    }
}

/// What a subgenre sets that shapes its tunes: its kinds of song, its writer, its plans, its twelve-bar forms and its
/// contrast.
#[derive(PartialEq)]
struct TuneSettings {
    kinds: Vec<SongKind>,
    writer: ChorusWriter,
    plans: Vec<LinePlan>,
    forms: Vec<TwelveBarForm>,
    contrast: ContrastStrengths,
}

fn tune_settings(subgenre: &Subgenre) -> TuneSettings {
    TuneSettings {
        kinds: subgenre
            .kinds
            .entries()
            .iter()
            .map(|share| share.value)
            .collect(),
        writer: subgenre.chorus_writer,
        plans: subgenre
            .chorus_plans
            .entries()
            .iter()
            .map(|share| share.value)
            .collect(),
        forms: subgenre
            .twelve_bar_forms
            .entries()
            .iter()
            .map(|share| share.value)
            .collect(),
        contrast: subgenre.contrast,
    }
}

/// A subgenre measured.
type Measured = (&'static Subgenre, Measures);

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
    let measured: Vec<Measured> = SUBGENRES
        .iter()
        .map(|subgenre| (*subgenre, measures_of(subgenre)))
        .collect();
    for ((first, first_measures), (second, second_measures)) in pairs_that_differ(&measured) {
        assert_ne!(
            first_measures, second_measures,
            "{} and {} measure alike",
            first.name, second.name
        );
    }
}
