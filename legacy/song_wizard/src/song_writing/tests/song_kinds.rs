// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What each type of song is made of, in songs of every style: a song states its main tune and comes back to it at its
//! end, a song of one progression has its verse's chords under its chorus, and a verse's tune fits the chords and the
//! grid it is written on.

use llamatron_music_theory::tune::{TuneNote, TICKS_IN_AN_EIGHTH};
use llamatron_song_writing::chart::{Chart, Section, SectionKind};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::song_type::SongType;

const SEEDS: std::ops::Range<i64> = 1..61;
const TICKS_IN_A_SIXTEENTH: usize = TICKS_IN_AN_EIGHTH / 2;

/// Sixty songs of every style.
fn charts() -> impl Iterator<Item = (Chart, i64)> {
    SUBGENRES.iter().flat_map(|subgenre| {
        SEEDS.map(|seed| (Chart::write(&WizardChoices::new(subgenre, seed)), seed))
    })
}

/// The last section of a song before its ending.
fn last_before_the_ending(chart: &Chart) -> Option<&Section> {
    chart.sections.iter().rev().find(|section| section.part != SectionKind::Ending)
}

#[test]
fn every_song_states_its_main_tune_and_ends_on_it() {
    for (chart, seed) in charts() {
        let name = chart.subgenre.name;
        let main_tune = chart.chorus.as_ref().map(|tune| tune.plan.part);
        let main_tune = main_tune.unwrap_or(SectionKind::Chorus);
        let last = last_before_the_ending(&chart).expect("a song has sections");
        assert_eq!(last.part, main_tune, "{name}, seed {seed}");
        assert!(!last.tune.is_empty(), "{name}, seed {seed}: its last {main_tune:?} has no tune");
    }
}

#[test]
fn every_verse_and_chorus_of_every_song_has_a_tune() {
    for (chart, seed) in charts() {
        let sung = |each: &&Section| matches!(each.part, SectionKind::Verse | SectionKind::Chorus);
        let silent = chart.sections.iter().filter(sung).find(|section| section.tune.is_empty());
        let silent = silent.map(|section| (section.part, section.number, section.bars()));
        assert_eq!(silent, None, "{}, seed {seed}", chart.subgenre.name);
    }
}

#[test]
fn a_song_of_one_progression_has_its_verses_chords_under_its_chorus() {
    let is_one =
        |(chart, _): &(Chart, i64)| chart.song_type == SongType::VerseAndChorusOneProgression;
    let mut songs = 0;
    for (chart, seed) in charts().filter(is_one) {
        let chords_of = |part| {
            let of_part = chart.sections.iter().find(|section| section.part == part);
            &of_part.expect("a verse and a chorus").chords
        };
        let (verse, chorus) = (chords_of(SectionKind::Verse), chords_of(SectionKind::Chorus));
        // The verse's last chord leads into its chorus.
        let common = verse.len().min(chorus.len()) - 1;
        let name = chart.subgenre.name;
        assert_eq!(verse[..common], chorus[..common], "{name}, seed {seed}");
        songs += 1;
    }
    assert!(songs > 0, "some songs have one progression");
}

#[test]
fn no_note_of_a_tune_is_shorter_than_a_sixteenth() {
    for (chart, seed) in charts() {
        let is_shorter = |note: &&TuneNote| note.length < TICKS_IN_A_SIXTEENTH;
        for section in &chart.sections {
            let shorter = section.tune.iter().chain(&section.solo).find(is_shorter);
            let (name, part) = (chart.subgenre.name, section.part);
            assert_eq!(shorter, None, "{name}, seed {seed}, {part:?} {}", section.number);
        }
    }
}
