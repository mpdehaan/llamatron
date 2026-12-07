// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tune a chart holds: every chorus states the main idea wherever its line plan puts the hook unchanged, its last
//! note lands on the home degree, the verse stays a third or more under the main idea's peak, the main idea's long note stands on a tone
//! of the chord under it, and different seeds give different main ideas.

use llamatron_model::values::tables::note::{NoteName, SEMITONES_ABOVE_C};
use llamatron_music_theory::hook_measures::longest_note;
use llamatron_music_theory::tune::{midi_of, TuneNote};
use llamatron_names::genre_names::{ARENA_ROCK, ROCK};
use llamatron_names::pairs::lookup;
use llamatron_wizard::chart::{Chart, Choices, Part, Section};
use llamatron_wizard::chorus_methods::lines::LINE_TICKS;
use llamatron_wizard::chorus_methods::operations::Operation;
use llamatron_wizard::chorus_methods::plans::{LinePlan, Role};
use llamatron_wizard::genres::presets_of;
use llamatron_wizard::subgenre::TICKS_IN_A_BAR;

const SEEDS: [i64; 8] = [1, 2, 3, 5, 8, 13, 21, 34];
/// The scale steps under the main idea's peak that the verse stays at least: a third.
const VERSE_UNDER_PEAK: i64 = 2;
const HOME_DEGREE: i64 = 1;
/// The singer's high window for the main idea's peak, as MIDI note numbers: C5 to E5 in standard pitch names.
const PEAK_LOWEST: i64 = 72;
const PEAK_HIGHEST: i64 = 76;
/// A key a person might choose, which none of the subgenre's keys is.
const CHOSEN_KEY: &str = NoteName::F;

#[cfg(test)]
fn chart_of(seed: i64) -> Chart {
    let subgenre = presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock");
    Chart::write(&Choices::new(subgenre, seed))
}

#[cfg(test)]
fn sections_of(chart: &Chart, part: Part) -> Vec<&Section> {
    chart
        .sections
        .iter()
        .filter(|section| section.part == part)
        .collect()
}

/// The notes of a tune from a tick on, as many as the main idea has, placed from that tick.
#[cfg(test)]
fn statement_at(tune: &[TuneNote], from: usize, count: usize) -> Vec<TuneNote> {
    tune.iter()
        .filter(|note| note.start >= from)
        .take(count)
        .map(|note| TuneNote {
            start: note.start - from,
            ..*note
        })
        .collect()
}

/// The places of the lines a plan states the hook unchanged in, its ending aside.
#[cfg(test)]
fn hook_lines(plan: LinePlan) -> Vec<usize> {
    let exact = Role::FromHook(&[Operation::Exact]);
    plan.lines()
        .iter()
        .enumerate()
        .filter(|(_, planned)| planned.role == Role::Hook || planned.role == exact)
        .map(|(place, _)| place)
        .collect()
}

/// Notes with their last note's pitch left out, since a line's ending may move it.
#[cfg(test)]
fn all_but_the_ending(notes: &[TuneNote]) -> Vec<TuneNote> {
    let mut kept = notes.to_vec();
    if let Some(last) = kept.last_mut() {
        last.step = 0;
    }
    kept
}

#[test]
fn every_chorus_states_the_main_idea_wherever_its_plan_puts_the_hook() {
    for seed in SEEDS {
        let chart = chart_of(seed);
        let idea = &chart.main_idea.notes;
        let plan = chart
            .chorus
            .as_ref()
            .map(|tune| tune.plan)
            .expect("arena rock has a chorus");
        assert!(!idea.is_empty(), "seed {seed}: a main idea");
        for chorus in sections_of(&chart, Part::Chorus) {
            assert_hook_stated(&chorus.tune, idea, plan);
        }
    }
}

/// Holds that a chorus's tune states the main idea at each line its plan states the hook unchanged.
#[cfg(test)]
fn assert_hook_stated(tune: &[TuneNote], idea: &[TuneNote], plan: LinePlan) {
    for line in hook_lines(plan) {
        let stated = statement_at(tune, line * LINE_TICKS, idea.len());
        assert_eq!(
            all_but_the_ending(&stated),
            all_but_the_ending(idea),
            "{plan:?}, line {line}"
        );
    }
}

#[test]
fn every_chorus_lands_on_the_home_degree() {
    for seed in SEEDS {
        let chart = chart_of(seed);
        for chorus in sections_of(&chart, Part::Chorus) {
            let last = chorus.tune.last().expect("the chorus has a tune");
            assert_eq!(last.degree(), HOME_DEGREE, "seed {seed}");
        }
    }
}

#[test]
fn every_verse_stays_a_third_under_the_main_ideas_peak() {
    for seed in SEEDS {
        let chart = chart_of(seed);
        let peak = chart
            .main_idea
            .notes
            .iter()
            .map(|note| note.step)
            .max()
            .expect("a peak");
        for verse in sections_of(&chart, Part::Verse) {
            let highest = verse
                .tune
                .iter()
                .map(|note| note.step)
                .max()
                .expect("the verse has a tune");
            assert!(
                highest <= peak - VERSE_UNDER_PEAK,
                "seed {seed}: {highest} against {peak}"
            );
        }
    }
}

#[test]
fn the_main_ideas_long_note_stands_on_its_chord() {
    for seed in SEEDS {
        let chart = chart_of(seed);
        let chorus = sections_of(&chart, Part::Chorus)[0];
        let longest = longest_note(&chart.main_idea.notes).expect("a long note");
        let chord = chorus.chords[longest.start / TICKS_IN_A_BAR];
        assert!(
            chord.tones_in_key().contains(&longest.degree()),
            "seed {seed}"
        );
    }
}

#[test]
fn the_main_ideas_peak_lands_in_the_singers_high_window() {
    for seed in SEEDS {
        let chart = chart_of(seed);
        let peak = chart
            .main_idea
            .notes
            .iter()
            .map(|note| note.step)
            .max()
            .expect("a peak");
        let tonic = lookup(SEMITONES_ABOVE_C, &chart.frame.key)
            .copied()
            .expect("a known key");
        let midi = midi_of(peak, tonic, chart.frame.shape());
        assert!(
            (PEAK_LOWEST..=PEAK_HIGHEST).contains(&midi),
            "seed {seed}: {midi} in {}",
            chart.frame.key
        );
    }
}

#[test]
fn a_chosen_key_is_kept_and_only_the_tunes_octave_moves() {
    let subgenre = presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock");
    for seed in SEEDS {
        let mut choices = Choices::new(subgenre, seed);
        choices.set_key(Some(CHOSEN_KEY));
        let chart = Chart::write(&choices);
        assert_eq!(chart.frame.key, CHOSEN_KEY, "seed {seed}");
    }
}

#[test]
fn different_seeds_give_different_main_ideas() {
    let mut ideas: Vec<Vec<TuneNote>> = SEEDS
        .iter()
        .map(|seed| chart_of(*seed).main_idea.notes)
        .collect();
    ideas.sort_by_key(|notes| {
        notes
            .iter()
            .map(|note| (note.start, note.length, note.step))
            .collect::<Vec<_>>()
    });
    ideas.dedup();
    let least_different = SEEDS.len() / 2;
    assert!(
        ideas.len() >= least_different,
        "only {} different main ideas",
        ideas.len()
    );
}
