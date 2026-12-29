// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A verse written against its chorus, in songs of the styles whose songs have a chorus of their own: it has at least
//! 1.3 times the chorus's notes a bar, no line of it ends home, and where no pre-chorus comes between, its last note is
//! a step from the chorus's first strong note or degree 5 beneath it, handing off. In every style that note is a tone of
//! the verse's last chord.

use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::song::constants::genres::{ARENA_ROCK, PUNK, ROCK};
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::TuneNote;
use llamatron_song_writing::chart::{Chart, Section, SectionKind};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::chorus_methods::lines::{LINES, LINE_TICKS, STRONG_BEAT_TICKS};
use llamatron_song_writing::genres::{presets_of, SUBGENRES};
use llamatron_song_writing::subgenre::Subgenre;

const SEEDS: [i64; 6] = [1, 2, 3, 5, 8, 13];
const HOME_DEGREE: i64 = 1;
const HAND_OFF_DEGREE: i64 = 5;
const BUSIER_BY: f64 = 1.3;

fn charts() -> Vec<Chart> {
    let styles: Vec<&'static Subgenre> =
        [ARENA_ROCK, PUNK].iter().filter_map(|name| presets_of(ROCK, name)).collect();
    let mut charts = Vec::new();
    for subgenre in styles {
        charts.extend(SEEDS.map(|seed| Chart::write(&WizardChoices::new(subgenre, seed))));
    }
    charts
}

/// The tune of the first section of a part.
fn first_tune(chart: &Chart, part: SectionKind) -> Option<&Vec<TuneNote>> {
    chart.sections.iter().find(|section| section.part == part).map(|section| &section.tune)
}

fn notes_a_bar(tune: &[TuneNote], bars: usize) -> f64 {
    tune.len() as f64 / bars.max(1) as f64
}

#[test]
fn a_verse_is_busier_than_its_chorus() {
    for chart in charts() {
        let (Some(verse), Some(chorus)) = (chart.verse.as_ref(), chart.chorus.as_ref()) else {
            continue;
        };
        let bars = chorus.plan.bars;
        let busier =
            notes_a_bar(&verse.notes, bars) >= notes_a_bar(&chorus.notes, bars) * BUSIER_BY;
        assert!(
            busier,
            "{}: {} against {}",
            chart.subgenre.name,
            verse.notes.len(),
            chorus.notes.len()
        );
    }
}

#[test]
fn no_line_of_a_verse_ends_home() {
    for chart in charts() {
        let Some(verse) = chart.verse.as_ref() else {
            continue;
        };
        for line in 0..LINES {
            let last = verse.notes.iter().rfind(|note| note.start / LINE_TICKS == line);
            assert_ne!(
                last.map(|note| note.degree()),
                Some(HOME_DEGREE),
                "{}, line {line}",
                chart.subgenre.name
            );
        }
    }
}

#[test]
fn a_verse_hands_off_to_its_chorus() {
    for chart in charts() {
        let leads_into =
            chart.sections.iter().any(|section| section.part == SectionKind::PreChorus);
        let (Some(verse), Some(chorus)) =
            (first_tune(&chart, SectionKind::Verse), first_tune(&chart, SectionKind::Chorus))
        else {
            continue;
        };
        if leads_into || chart.verse.is_none() {
            continue;
        }
        let target = chorus.iter().find(|note| note.start.is_multiple_of(STRONG_BEAT_TICKS));
        let last = verse.last();
        assert!(hands_off(last, target), "{}: {last:?} into {target:?}", chart.subgenre.name);
    }
}

/// Whether a section and the next are a verse and a chorus.
fn leads_into_its_chorus(pair: &[Section]) -> bool {
    pair[0].part == SectionKind::Verse && pair[1].part == SectionKind::Chorus
}

fn is_on_a_tone_of(note: &TuneNote, chord: &Numeral) -> bool {
    chord.tones_in_key().contains(&note.degree())
}

#[test]
fn a_verse_that_leads_into_its_chorus_ends_on_a_tone_of_its_last_chord() {
    let choices = SUBGENRES.iter().flat_map(|style| SEEDS.map(|at| WizardChoices::new(style, at)));
    for chart in choices.map(|choices| Chart::write(&choices)).filter(|chart| chart.verse.is_some())
    {
        let leading = chart.sections.windows(PAIR).filter(|pair| leads_into_its_chorus(pair));
        for verse in leading.map(|pair| &pair[0]) {
            let (last, chord) = (verse.tune.last(), verse.chords.last());
            let is_on = |(note, chord): (&TuneNote, &Numeral)| is_on_a_tone_of(note, chord);
            let fits = last.zip(chord).is_some_and(is_on);
            assert!(fits, "{}: {last:?} over {chord:?}", chart.subgenre.name);
        }
    }
}

/// Whether a verse's last note hands off to the chorus's first strong note: a step from it, or degree 5.
fn hands_off(last: Option<&TuneNote>, target: Option<&TuneNote>) -> bool {
    let (Some(last), Some(target)) = (last, target) else {
        return false;
    };
    (last.step - target.step).abs() == 1 || last.degree() == HAND_OFF_DEGREE
}
