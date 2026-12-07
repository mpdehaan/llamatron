// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lead's solo (235 A), in songs of every subgenre that has one: it climbs, its highest note late and its second
//! half higher than its first quarter; it is busier than the hook it comes from in the bars it plays, a ballad's
//! aside; every note on a
//! bar's first beat is a tone of the chord there; and a rock solo in a major key walks the key's pentatonic notes
//! between its chord tones; and no solo rocks between two notes four times running, a see-saw heard as scale runs.

use llamatron_music_theory::numeral::KeyScale;
use llamatron_music_theory::tune::{degree_of, TuneNote};
use llamatron_wizard::chart::{Chart, Choices, Part, Section};
use llamatron_wizard::genres::SUBGENRES;
use llamatron_wizard::solo::SoloStyle;
use llamatron_wizard::subgenre::TICKS_IN_A_BAR;

const SEEDS: std::ops::Range<i64> = 1..9;
/// A solo's quarters: its first, against which its second half climbs.
const QUARTERS: usize = 4;
/// The degrees of the major key's pentatonic.
const MAJOR_PENTATONIC: [i64; 5] = [1, 2, 3, 5, 6];
/// The hook's notes that come back at a solo's end as the cue to the song.
const CUE_NOTES: usize = 3;
/// The notes that rocking between two notes takes to be heard as a see-saw: four.
const SEE_SAW_NOTES: usize = 4;
/// Two notes in a row.
const PAIR: usize = 2;
/// The quarters of a solo its development and its climb fill, where it is busier than the hook.
const DEVELOPMENT: usize = 1;
const CLIMB: usize = 2;

/// Every solo of every subgenre's songs, each with its song.
fn solos() -> Vec<(Chart, Section)> {
    let mut found = Vec::new();
    for subgenre in SUBGENRES {
        for seed in SEEDS {
            let chart = Chart::write(&Choices::new(subgenre, seed));
            let solos: Vec<Section> = chart
                .sections
                .iter()
                .filter(|section| section.part == Part::Solo)
                .cloned()
                .collect();
            found.extend(
                solos
                    .into_iter()
                    .map(|solo| (Chart::write(&Choices::new(subgenre, seed)), solo)),
            );
        }
    }
    assert!(!found.is_empty(), "some song has a solo");
    found
}

fn mean_step(notes: &[TuneNote]) -> f64 {
    notes.iter().map(|note| note.step as f64).sum::<f64>() / notes.len().max(1) as f64
}

/// A solo's notes that start in its quarters from one to another.
fn in_quarters(solo: &Section, first: usize, last: usize) -> Vec<TuneNote> {
    let quarter_ticks = (solo.bars() * TICKS_IN_A_BAR / QUARTERS).max(1);
    solo.solo
        .iter()
        .filter(|note| (first..=last).contains(&(note.start / quarter_ticks)))
        .copied()
        .collect()
}

/// A solo's notes before its cue back to the song.
fn before_the_cue(solo: &Section) -> &[TuneNote] {
    &solo.solo[..solo.solo.len().saturating_sub(CUE_NOTES)]
}

#[test]
fn a_solo_climbs_from_its_first_quarter_to_its_second_half() {
    for (chart, solo) in solos() {
        let name = chart.subgenre.name;
        let first = mean_step(&in_quarters(&solo, 0, 0));
        let second_half = in_quarters(&solo, QUARTERS / 2, QUARTERS);
        let highest = solo.solo.iter().map(|note| note.step).max().unwrap_or(0);
        assert!(
            second_half.iter().any(|note| note.step == highest),
            "{name}: the highest note comes late"
        );
        assert!(
            mean_step(&second_half) > first,
            "{name}: {} against {first}",
            mean_step(&second_half)
        );
    }
}

/// How many bars hold a note's start: a blues solo rests a phrase's length after each.
fn bars_played(notes: &[TuneNote]) -> usize {
    let mut bars: Vec<usize> = notes
        .iter()
        .map(|note| note.start / TICKS_IN_A_BAR)
        .collect();
    bars.dedup();
    bars.len()
}

#[test]
fn a_solo_is_busier_than_its_hook() {
    for (chart, solo) in solos() {
        if chart.subgenre.solo == SoloStyle::Ballad {
            continue;
        }
        let hook = &chart.main_idea.notes;
        let hook_bars = hook
            .last()
            .map_or(1, |note| note.end().div_ceil(TICKS_IN_A_BAR));
        let hook_rate = hook.len() as f64 / hook_bars.max(1) as f64;
        let middle = in_quarters(&solo, DEVELOPMENT, CLIMB);
        let solo_rate = middle.len() as f64 / bars_played(&middle).max(1) as f64;
        assert!(
            solo_rate > hook_rate,
            "{}: {solo_rate} against {hook_rate}",
            chart.subgenre.name
        );
    }
}

/// The notes of a solo on a bar's first beat that are not a tone of the chord there.
fn off_their_chords(solo: &Section) -> Vec<TuneNote> {
    before_the_cue(solo)
        .iter()
        .filter(|note| note.start.is_multiple_of(TICKS_IN_A_BAR))
        .filter(|note| {
            let chord = solo.chords[note.start / TICKS_IN_A_BAR];
            !chord.tones_in_key().contains(&degree_of(note.step))
        })
        .copied()
        .collect()
}

#[test]
fn every_note_on_a_bars_first_beat_is_a_tone_of_its_chord() {
    for (chart, solo) in solos() {
        assert_eq!(
            off_their_chords(&solo),
            Vec::new(),
            "{}",
            chart.subgenre.name
        );
    }
}

/// The notes of a solo between its chord tones that are not of the major key's pentatonic.
fn off_the_pentatonic(solo: &Section) -> Vec<TuneNote> {
    before_the_cue(solo)
        .iter()
        .filter(|note| !note.start.is_multiple_of(TICKS_IN_A_BAR))
        .filter(|note| !MAJOR_PENTATONIC.contains(&degree_of(note.step)))
        .copied()
        .collect()
}

#[test]
fn a_rock_solo_in_a_major_key_walks_the_pentatonic_between_its_chord_tones() {
    let rock: Vec<(Chart, Section)> = solos()
        .into_iter()
        .filter(|(chart, _)| {
            chart.subgenre.solo == SoloStyle::Rock && chart.frame.scale == KeyScale::Major
        })
        .collect();
    assert!(!rock.is_empty(), "some rock solo is in a major key");
    for (chart, solo) in rock {
        assert_eq!(
            off_the_pentatonic(&solo),
            Vec::new(),
            "{}",
            chart.subgenre.name
        );
    }
}

/// Whether a run of notes rocks between two notes, each following the one before without a rest.
fn rocks(run: &[TuneNote]) -> bool {
    let (first, second) = (run[0].step, run[1].step);
    let joined = run.windows(PAIR).all(|pair| pair[0].end() == pair[1].start);
    let between_two = run.iter().enumerate().all(|(place, note)| {
        let expected = if place.is_multiple_of(PAIR) {
            first
        } else {
            second
        };
        note.step == expected
    });
    first != second && joined && between_two
}

/// Where a solo rocks between two notes for a run of notes, the run's first place; None where it never does.
fn see_saw_in(notes: &[TuneNote]) -> Option<usize> {
    notes.windows(SEE_SAW_NOTES).position(rocks)
}

#[test]
fn a_solo_never_rocks_between_two_notes() {
    for (chart, solo) in solos() {
        assert_eq!(
            see_saw_in(&solo.solo),
            None,
            "{}: {:?}",
            chart.subgenre.name,
            solo.solo
        );
    }
}
