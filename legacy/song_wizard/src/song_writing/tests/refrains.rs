// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A verse with a refrain: its form keeps no chorus or pre-chorus, has at least three verses and a bridge before the
//! last; and in a song that is a verse with a refrain, as most of the British Invasion's are, every verse states the
//! refrain, which is the song's hook, wherever its structure puts it, and ends home.

use llamatron_model::objects::song::constants::genres::{BRITISH_INVASION, ROCK};
use llamatron_music_theory::tune::TuneNote;
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::chorus_methods::lines::LINE_TICKS;
use llamatron_song_writing::chorus_methods::phrase_structures::PhraseStructure;
use llamatron_song_writing::form::{refrain_form, section, FormSection};
use llamatron_song_writing::genres::presets_of;
use llamatron_song_writing::song_type::SongType;

use crate::lines::hook_lines;

const SEEDS: std::ops::Range<i64> = 1..13;
/// The fewest of the seeds' songs that are a verse with a refrain.
const LEAST_REFRAIN_SONGS: usize = 4;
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

/// The seeds' songs that are a verse with a refrain, each with its seed.
fn refrain_charts() -> Vec<(i64, Chart)> {
    let Some(british_invasion) = presets_of(ROCK, BRITISH_INVASION) else {
        return Vec::new();
    };
    SEEDS
        .map(|seed| (seed, Chart::write(&WizardChoices::new(british_invasion, seed))))
        .filter(|(_, chart)| chart.song_type == SongType::VerseAndRefrain)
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
    let charts = refrain_charts();
    assert!(charts.len() >= LEAST_REFRAIN_SONGS, "{} songs", charts.len());
    for (seed, chart) in charts {
        let tune = chart.chorus.as_ref().expect("a refrain song has a main tune");
        assert_eq!(tune.plan.part, SectionKind::Verse, "seed {seed}");
        assert!(chart.sections.iter().all(|each| each.part != SectionKind::Chorus), "seed {seed}");
        for verse in chart.sections.iter().filter(|each| each.part == SectionKind::Verse) {
            assert_refrain_stated(&verse.tune, &chart.hook.notes, tune.plan.structure);
        }
    }
}

/// Holds that a verse states the refrain's rhythm in every line its structure puts the refrain, and ends home.
fn assert_refrain_stated(tune: &[TuneNote], refrain: &[TuneNote], structure: PhraseStructure) {
    let rhythm: Vec<(usize, usize)> =
        refrain.iter().map(|note| (note.start, note.length)).collect();
    for line in hook_lines(structure) {
        assert_eq!(rhythm_of_line(tune, line), rhythm, "{structure:?}, line {line}");
    }
    assert_eq!(tune.last().map(|note| note.degree()), Some(HOME_DEGREE), "{structure:?}");
}
