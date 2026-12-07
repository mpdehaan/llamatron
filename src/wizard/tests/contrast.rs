// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each subgenre's contrast between verse and chorus, as its four strengths set it: the verse stays as far under the
//! chorus as the height says, its last note aside, which may rise to hand off; a style whose pre-chorus is never has none, and one whose pre-chorus comes often has one
//! in many songs; and a style whose chorus is mostly long notes writes hooks of longer notes than one whose chorus has
//! none.

use llamatron_music_theory::tune::{eighths, TuneNote};
use llamatron_names::genre_names::{ARENA_ROCK, BUBBLEGUM, POP, PUNK, ROCK};
use llamatron_wizard::chart::{Chart, Choices, Part};
use llamatron_wizard::contrast::PreChorusShare;
use llamatron_wizard::genres::{presets_of, SUBGENRES};
use llamatron_wizard::subgenre::Subgenre;

const SEEDS: std::ops::Range<i64> = 1..21;
/// A beat, the shortest long note.
const EIGHTHS_IN_A_BEAT: usize = 2;
/// The least share of punk's songs with a chorus that have a pre-chorus: its chance is 60%.
const LEAST_PUNK_SHARE: f64 = 0.35;

fn charts_of(subgenre: &'static Subgenre) -> Vec<Chart> {
    SEEDS
        .map(|seed| Chart::write(&Choices::new(subgenre, seed)))
        .collect()
}

fn peak_of(notes: &[TuneNote]) -> i64 {
    notes.iter().map(|note| note.step).max().unwrap_or(0)
}

fn has_a_pre_chorus(chart: &Chart) -> bool {
    chart
        .sections
        .iter()
        .any(|section| section.part == Part::PreChorus)
}

/// The highest step of a song's verse before its hand-off, and the verse's ceiling under its chorus by the subgenre's
/// height, where the song has a verse written against its chorus.
fn verse_height(subgenre: &Subgenre, chart: &Chart) -> Option<(i64, i64)> {
    let (verse, chorus) = (chart.verse.as_ref()?, chart.chorus.as_ref()?);
    let ceiling = peak_of(&chorus.notes).min(peak_of(&chorus.hook))
        - subgenre.contrast.verse_under_the_chorus();
    let before_the_hand_off = &verse.notes[..verse.notes.len().saturating_sub(1)];
    Some((peak_of(before_the_hand_off), ceiling))
}

/// Every song's verse heights in a subgenre, as `verse_height` gives them.
fn verse_heights(subgenre: &'static Subgenre) -> Vec<(i64, i64)> {
    charts_of(subgenre)
        .iter()
        .filter_map(|chart| verse_height(subgenre, chart))
        .collect()
}

#[test]
fn a_verse_stays_as_far_under_its_chorus_as_the_height_says() {
    for subgenre in SUBGENRES {
        for (highest, ceiling) in verse_heights(subgenre) {
            assert!(
                highest <= ceiling,
                "{}: {highest} over {ceiling}",
                subgenre.name
            );
        }
    }
}

/// Whether any of a subgenre's forms has a pre-chorus of its own.
fn forms_have_a_pre_chorus(subgenre: &Subgenre) -> bool {
    subgenre
        .forms
        .entries()
        .iter()
        .any(|form| form.value.iter().any(|each| each.part == Part::PreChorus))
}

#[test]
fn a_style_whose_pre_chorus_is_never_has_none() {
    let never: Vec<&'static Subgenre> = SUBGENRES
        .iter()
        .copied()
        .filter(|subgenre| subgenre.pre_chorus_share == PreChorusShare::Never)
        .filter(|subgenre| !forms_have_a_pre_chorus(subgenre))
        .collect();
    for subgenre in never {
        let with_one = charts_of(subgenre).iter().any(has_a_pre_chorus);
        assert!(!with_one, "{}", subgenre.name);
    }
}

#[test]
fn a_style_whose_pre_chorus_comes_often_has_one_in_many_songs() {
    let punk = presets_of(ROCK, PUNK).expect("the wizard writes punk");
    let with_a_chorus: Vec<Chart> = charts_of(punk)
        .into_iter()
        .filter(|chart| chart.kind.has_chorus())
        .collect();
    let with_one = with_a_chorus
        .iter()
        .filter(|chart| has_a_pre_chorus(chart))
        .count();
    let share = with_one as f64 / with_a_chorus.len().max(1) as f64;
    assert!(
        share >= LEAST_PUNK_SHARE,
        "{with_one} of {}",
        with_a_chorus.len()
    );
}

/// The share of a subgenre's hooks' notes, over every seed, that are a beat or longer.
fn long_note_share(subgenre: &'static Subgenre) -> f64 {
    let hooks: Vec<TuneNote> = charts_of(subgenre)
        .into_iter()
        .filter_map(|chart| chart.chorus.map(|tune| tune.hook))
        .flatten()
        .collect();
    let long = hooks
        .iter()
        .filter(|note| note.length >= eighths(EIGHTHS_IN_A_BEAT))
        .count();
    long as f64 / hooks.len().max(1) as f64
}

#[test]
fn a_chorus_of_mostly_long_notes_has_longer_hooks_than_one_of_none() {
    let mostly_long = presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock");
    let none = presets_of(POP, BUBBLEGUM).expect("the wizard writes bubblegum");
    assert!(long_note_share(mostly_long) > long_note_share(none));
}
