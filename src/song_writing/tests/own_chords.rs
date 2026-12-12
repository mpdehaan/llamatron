// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A person's own chords (232 A, WIZ-59.63): a chord chosen for a bar of a kind of section plays at that bar in every
//! section of the kind, the last bar into a chorus included, while the other bars and the other kinds keep the style's;
//! and a bar given back plays the style's chord again.

use llamatron_model::schema::tables::constants::genres::{ARENA_ROCK, ROCK};
use llamatron_music_theory::numeral::{Numeral, FLAT_VII, VI};
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::genres::presets_of;
use llamatron_song_writing::own_chords::BarChord;

const SEEDS: std::ops::Range<i64> = 1..5;
/// The bar a test chooses a chord for.
const SECOND_BAR: usize = 1;

/// The choices of an arena rock song left to the style, under a seed.
fn arena_rock(seed: i64) -> Option<WizardChoices> {
    Some(WizardChoices::new(presets_of(ROCK, ARENA_ROCK)?, seed))
}

const WRITES_ARENA_ROCK: &str = "the wizard writes arena rock";
const TAKES_THE_CHORD: &str = "a bar takes any chord the wizard offers";

/// Each section of a part's chords, in order.
fn chords_of(chart: &Chart, part: SectionKind) -> Vec<Vec<Numeral>> {
    chart
        .sections
        .iter()
        .filter(|section| section.part == part)
        .map(|section| section.chords.clone())
        .collect()
}

#[test]
fn a_chosen_chord_plays_in_every_section_of_its_kind_and_nowhere_else() {
    for seed in SEEDS {
        let drawn = Chart::write(&arena_rock(seed).expect(WRITES_ARENA_ROCK));
        let mut chosen = arena_rock(seed).expect(WRITES_ARENA_ROCK);
        chosen
            .set_chord(SectionKind::Verse, SECOND_BAR, BarChord::of(FLAT_VII))
            .expect(TAKES_THE_CHORD);
        let changed = Chart::write(&chosen);
        let verses = chords_of(&changed, SectionKind::Verse);
        assert!(!verses.is_empty(), "seed {seed}");
        for (verse, before) in verses.iter().zip(chords_of(&drawn, SectionKind::Verse)) {
            assert_eq!(verse[SECOND_BAR], FLAT_VII, "seed {seed}");
            let others_kept = (0..verse.len())
                .filter(|bar| *bar != SECOND_BAR)
                .all(|bar| verse[bar] == before[bar]);
            assert!(others_kept, "seed {seed}: {verse:?} against {before:?}");
        }
        assert_eq!(
            chords_of(&changed, SectionKind::Bridge),
            chords_of(&drawn, SectionKind::Bridge),
            "seed {seed}"
        );
    }
}

#[test]
fn a_chosen_last_bar_into_a_chorus_takes_the_place_of_the_approach_chord() {
    let seed = SEEDS.start;
    let drawn = Chart::write(&arena_rock(seed).expect(WRITES_ARENA_ROCK));
    let verse_bars = chords_of(&drawn, SectionKind::Verse)[0].len();
    let mut chosen = arena_rock(seed).expect(WRITES_ARENA_ROCK);
    chosen.set_chord(SectionKind::Verse, verse_bars - 1, BarChord::of(VI)).expect(TAKES_THE_CHORD);
    let changed = Chart::write(&chosen);
    for verse in chords_of(&changed, SectionKind::Verse) {
        if verse.len() == verse_bars {
            assert_eq!(verse.last(), Some(&VI));
        }
    }
}

#[test]
fn a_bar_given_back_plays_the_styles_chord_again() {
    let seed = SEEDS.start;
    let drawn = Chart::write(&arena_rock(seed).expect(WRITES_ARENA_ROCK));
    let mut chosen = arena_rock(seed).expect(WRITES_ARENA_ROCK);
    chosen
        .set_chord(SectionKind::Chorus, SECOND_BAR, BarChord::of(FLAT_VII))
        .expect(TAKES_THE_CHORD);
    chosen.set_chord(SectionKind::Chorus, SECOND_BAR, None).expect(TAKES_THE_CHORD);
    assert_eq!(
        chords_of(&Chart::write(&chosen), SectionKind::Chorus),
        chords_of(&drawn, SectionKind::Chorus)
    );
}
