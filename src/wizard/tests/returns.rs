// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A returning verse changes (WIZ-59.49): in songs of every subgenre, the second verse is never the first again, in its
//! notes, its length or the lead's fills; a verse at half length has half the first verse's bars; and the lead's fills
//! sound only in the tune's breaths.

use llamatron_music_theory::tune::TuneNote;
use llamatron_wizard::chart::{Chart, Choices, Part, Section};
use llamatron_wizard::genres::SUBGENRES;

const SEEDS: std::ops::Range<i64> = 1..9;

/// A song's first and second verses, where it has two.
fn first_two_verses(chart: &Chart) -> Option<(&Section, &Section)> {
    let mut verses = chart
        .sections
        .iter()
        .filter(|section| section.part == Part::Verse);
    Some((verses.next()?, verses.next()?))
}

/// Every chart of every subgenre on the seeds.
fn every_chart() -> Vec<Chart> {
    SUBGENRES
        .iter()
        .flat_map(|subgenre| SEEDS.map(|seed| Chart::write(&Choices::new(subgenre, seed))))
        .collect()
}

/// Whether a verse's tune, its first statement's length of bars, is the other's.
fn same_tune(first: &Section, second: &Section) -> bool {
    let bars = first.bars().min(second.bars());
    let within = |notes: &[TuneNote]| -> Vec<TuneNote> {
        notes
            .iter()
            .filter(|note| note.start < bars * TICKS_IN_A_BAR)
            .copied()
            .collect()
    };
    within(&first.tune) == within(&second.tune)
}

const TICKS_IN_A_BAR: usize = llamatron_wizard::subgenre::TICKS_IN_A_BAR;

/// Whether a verse carries the song's main tune, which keeps its notes as the hook does.
fn carries_the_main_tune(chart: &Chart) -> bool {
    chart
        .chorus
        .as_ref()
        .is_some_and(|tune| tune.part == Part::Verse)
}

#[test]
fn a_second_verse_is_never_the_first_again() {
    for chart in every_chart() {
        let Some((first, second)) = first_two_verses(&chart) else {
            continue;
        };
        if carries_the_main_tune(&chart) {
            continue;
        }
        let changed = !same_tune(first, second)
            || second.bars() != first.bars()
            || second.solo.len() > first.solo.len();
        assert!(changed, "{}: verse 2 is verse 1", chart.subgenre.name);
    }
}

#[test]
fn a_verse_at_half_length_has_half_the_first_verses_bars() {
    let mut halved = 0;
    for chart in every_chart() {
        let Some((first, second)) = first_two_verses(&chart) else {
            continue;
        };
        if second.bars() < first.bars() {
            assert_eq!(second.bars() * 2, first.bars(), "{}", chart.subgenre.name);
            halved += 1;
        }
    }
    assert!(halved > 0, "some second verse returns at half length");
}

#[test]
fn the_leads_fills_sound_only_in_the_tunes_breaths() {
    for chart in every_chart() {
        let Some((first, second)) = first_two_verses(&chart) else {
            continue;
        };
        if second.solo.len() <= first.solo.len() {
            continue;
        }
        let overlaps = second.solo.iter().any(|fill| {
            second
                .tune
                .iter()
                .any(|note| note.start < fill.end() && fill.start < note.end())
        });
        assert!(!overlaps, "{}: {:?}", chart.subgenre.name, second.solo);
    }
}
