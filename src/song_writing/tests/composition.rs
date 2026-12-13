// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Composition tab's choices, as the song is written from them: another take of the chorus keeps the main idea
//! and draws its other lines again, another take of the main idea draws a new hook, and another take of the verse
//! leaves the chorus alone; a chosen writer and plans are the ones written to; notes written by hand stand as written,
//! and a hook written by hand is the chorus's hook; and a node's later nodes written by hand are the ones a change
//! would leave standing.

use llamatron_core::editing::described::HasSettings;
use llamatron_model::schema::tables::constants::genres::{ARENA_ROCK, ROCK};
use llamatron_music_theory::tune::TuneNote;
use llamatron_song_writing::chart::Chart;
use llamatron_song_writing::choices::composition::{
    Composition, TuneNode, CHORUS_PLAN, PRE_CHORUS_PLAN, THREAD, VERSE_PLAN, WRITER,
};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::chorus_methods::plans::LinePlan;
use llamatron_song_writing::chorus_methods::ChorusWriter;
use llamatron_song_writing::genres::presets_of;
use llamatron_song_writing::pre_chorus_tune::PreChorusPlan;
use llamatron_song_writing::subgenre::TICKS_IN_A_BAR;
use llamatron_song_writing::verse_tune::HookBorrowing;

const SEED: i64 = 3;
const HAND_STEP: i64 = 26;
const WRITES_ARENA_ROCK: &str = "the wizard writes arena rock";

/// An arena rock song written with some Composition choices.
fn song_with(composition: Composition) -> Option<Chart> {
    let subgenre = presets_of(ROCK, ARENA_ROCK)?;
    let mut choices = WizardChoices::new(subgenre, SEED);
    *choices.composition_mut() = composition;
    Some(Chart::write(&choices))
}

fn another_take_of(node: TuneNode) -> Composition {
    let mut composition = Composition::default();
    composition.draw_another_take(node);
    composition
}

/// A plain run of notes a person might write: a held note a bar.
fn notes_by_hand(bars: usize) -> Vec<TuneNote> {
    (0..bars)
        .map(|bar| TuneNote {
            start: bar * TICKS_IN_A_BAR,
            length: TICKS_IN_A_BAR,
            step: HAND_STEP + bar as i64,
        })
        .collect()
}

#[test]
fn another_take_of_the_chorus_keeps_the_main_idea_and_draws_its_other_lines_again() {
    let first = song_with(Composition::default()).expect(WRITES_ARENA_ROCK);
    let again = song_with(another_take_of(TuneNode::Chorus)).expect(WRITES_ARENA_ROCK);
    let (Some(first), Some(again)) = (first.chorus, again.chorus) else {
        panic!("arena rock songs have a chorus");
    };
    assert_eq!(first.hook, again.hook);
    assert_ne!(first.notes, again.notes);
}

#[test]
fn another_take_of_the_main_idea_draws_a_new_hook() {
    let first = song_with(Composition::default()).expect(WRITES_ARENA_ROCK);
    let again = song_with(another_take_of(TuneNode::MainIdea)).expect(WRITES_ARENA_ROCK);
    assert_ne!(first.main_idea.notes, again.main_idea.notes);
}

#[test]
fn another_take_of_the_verse_leaves_the_chorus_alone() {
    let first = song_with(Composition::default()).expect(WRITES_ARENA_ROCK);
    let again = song_with(another_take_of(TuneNode::Verse)).expect(WRITES_ARENA_ROCK);
    assert_eq!(first.chorus.map(|tune| tune.notes), again.chorus.map(|tune| tune.notes));
    assert_ne!(first.verse.map(|tune| tune.notes), again.verse.map(|tune| tune.notes));
}

#[test]
fn the_chosen_writer_and_plans_are_the_ones_written_to() {
    let mut composition = Composition::default();
    let chosen = [
        composition.set(&WRITER, Some(ChorusWriter::Expectation)),
        composition.set(&CHORUS_PLAN, Some(LinePlan::QuestionAndAnswerTwice)),
        composition.set(&VERSE_PLAN, Some(LinePlan::VerseOneLineTurning)),
        composition.set(&THREAD, Some(HookBorrowing::OppositeShape)),
        composition.set(&PRE_CHORUS_PLAN, Some(PreChorusPlan::LineAndLineRaised)),
    ];
    assert!(chosen.iter().all(Result::is_ok));
    let chart = song_with(composition).expect(WRITES_ARENA_ROCK);
    assert_eq!(chart.chorus.map(|tune| tune.plan), Some(LinePlan::QuestionAndAnswerTwice));
    assert_eq!(chart.verse.map(|tune| tune.plan), Some(LinePlan::VerseOneLineTurning));
    if let Some(pre_chorus) = chart.pre_chorus {
        assert_eq!(pre_chorus.choices.plan, PreChorusPlan::LineAndLineRaised);
    }
}

#[test]
fn notes_written_by_hand_stand_and_a_hook_by_hand_is_the_chorus_hook() {
    let verse_bars = 8;
    let hook_bars = 2;
    let mut composition = Composition::default();
    composition.set_by_hand(TuneNode::Verse, Some(notes_by_hand(verse_bars)));
    composition.set_by_hand(TuneNode::MainIdea, Some(notes_by_hand(hook_bars)));
    let chart = song_with(composition).expect(WRITES_ARENA_ROCK);
    assert_eq!(chart.verse.map(|tune| tune.notes), Some(notes_by_hand(verse_bars)));
    let hook = chart.chorus.map(|tune| tune.hook).unwrap_or_default();
    let written = notes_by_hand(hook_bars);
    assert_eq!(all_but_the_last(&hook), all_but_the_last(&written));
}

/// Each note's start and step but the last's, which a line's plan ends as it has it.
fn all_but_the_last(notes: &[TuneNote]) -> Vec<(usize, i64)> {
    notes.iter().take(notes.len().saturating_sub(1)).map(|note| (note.start, note.step)).collect()
}
