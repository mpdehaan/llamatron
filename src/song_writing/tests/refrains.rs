// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A verse with a refrain: its form keeps no chorus or pre-chorus, has at least three verses and a bridge before the
//! last; and in a song of a style whose songs are all verses with a refrain, every verse states the refrain, the
//! song's main idea, wherever its plan puts it, and ends home.

use llamatron_model::objects::song::constants::genres::{BAROQUE, POP};
use llamatron_music_theory::tune::TuneNote;
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::chorus_methods::lines::LINE_TICKS;
use llamatron_song_writing::chorus_methods::operations::LineOperation;
use llamatron_song_writing::chorus_methods::plans::{LinePlan, LineRole};
use llamatron_song_writing::form::{refrain_form, section, FormSection};
use llamatron_song_writing::genres::presets_of;

const SEEDS: [i64; 4] = [1, 2, 3, 5];
const HOME_DEGREE: i64 = 1;
const LEAST_VERSES: usize = 3;
const VERSE_BARS: usize = 8;
const CHORUS_BARS: usize = 8;
const INTRO_BARS: usize = 4;

/// A verse and chorus form: an intro, two verses and choruses, and an ending.
const VERSE_AND_CHORUS: [FormSection; 6] = [
    section(SectionKind::Intro, INTRO_BARS),
    section(SectionKind::Verse, VERSE_BARS),
    section(SectionKind::Chorus, CHORUS_BARS),
    section(SectionKind::Verse, VERSE_BARS),
    section(SectionKind::Chorus, CHORUS_BARS),
    section(SectionKind::Ending, INTRO_BARS),
];

#[test]
fn a_refrain_form_keeps_no_chorus_and_has_three_verses_and_a_bridge_before_the_last() {
    let form = refrain_form(&VERSE_AND_CHORUS);
    let parts: Vec<SectionKind> = form.iter().map(|each| each.part).collect();
    assert!(
        !parts.contains(&SectionKind::Chorus) && !parts.contains(&SectionKind::PreChorus),
        "{parts:?}"
    );
    let verses = parts.iter().filter(|part| **part == SectionKind::Verse).count();
    assert!(verses >= LEAST_VERSES, "{parts:?}");
    let last_verse = parts.iter().rposition(|part| *part == SectionKind::Verse);
    let bridge = parts.iter().position(|part| *part == SectionKind::Bridge);
    assert!(bridge.is_some() && bridge < last_verse, "{parts:?}");
}

fn baroque_chart(seed: i64) -> Option<Chart> {
    let subgenre = presets_of(POP, BAROQUE)?;
    Some(Chart::write(&WizardChoices::new(subgenre, seed)))
}

/// The lines a plan states the hook in unchanged, its ending aside.
fn refrain_lines(plan: LinePlan) -> Vec<usize> {
    let exact = LineRole::FromHook(&[LineOperation::Exact]);
    plan.lines()
        .iter()
        .enumerate()
        .filter(|(_, planned)| planned.role == LineRole::Hook || planned.role == exact)
        .map(|(place, _)| place)
        .collect()
}

/// The rhythm of a line of a tune, placed from the line's start.
fn rhythm_of_line(tune: &[TuneNote], line: usize) -> Vec<(usize, usize)> {
    tune.iter()
        .filter(|note| note.start / LINE_TICKS == line)
        .map(|note| (note.start - line * LINE_TICKS, note.length))
        .collect()
}

#[test]
fn every_verse_of_a_refrain_song_states_the_refrain_and_ends_home() {
    for seed in SEEDS {
        let chart = baroque_chart(seed).expect("the wizard writes baroque pop");
        let tune = chart.chorus.as_ref().expect("a refrain song has a main tune");
        assert_eq!(tune.part, SectionKind::Verse, "seed {seed}");
        assert!(chart.sections.iter().all(|each| each.part != SectionKind::Chorus), "seed {seed}");
        for verse in chart.sections.iter().filter(|each| each.part == SectionKind::Verse) {
            assert_refrain_stated(&verse.tune, &chart.main_idea.notes, tune.plan);
        }
    }
}

/// Holds that a verse states the refrain's rhythm in every line its plan puts the refrain, and ends home.
fn assert_refrain_stated(tune: &[TuneNote], refrain: &[TuneNote], plan: LinePlan) {
    let rhythm: Vec<(usize, usize)> =
        refrain.iter().map(|note| (note.start, note.length)).collect();
    for line in refrain_lines(plan) {
        assert_eq!(rhythm_of_line(tune, line), rhythm, "{plan:?}, line {line}");
    }
    assert_eq!(tune.last().map(|note| note.degree()), Some(HOME_DEGREE), "{plan:?}");
}
