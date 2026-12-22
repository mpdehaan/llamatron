// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll on a drum voice's pattern (3895 A), by keys as a person uses it: the pattern's tabs are a melodic
//! pattern's, its rows every half step named by its letter, it offers no chord, and a note's length only where the
//! drum's engine plays it, a note on a drum whose hit rings out on its own drawn one step long.

use std::collections::BTreeSet;

use llamatron_core::data::Data;
use llamatron_document::testing::sets::read_set;
use llamatron_document::testing::test_names::TUNE;
use llamatron_document::Document;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::{PatternRowWords, NOTE_LETTERS};
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_session::input::key::Key;

use super::pattern_edits_tests::{down_into_drawing, press};
use super::*;
use crate::window::input::UiGlassRoom;

/// The set of two drum voice tracks and a melodic one, and its patterns: the beat of the drum whose hit rings out on
/// its own, the beat of the drum played by voices that last as long as their notes, and the melodic track's tune.
const DRUM_VOICES: &str = "pages/drum_voices.yml";
const HIT_BEAT: &str = "hit beat";
pub(super) const VOICED_BEAT: &str = "voiced beat";
/// A step of both beats that holds no note, and the letter and the octave, as the file counts octaves, of the row under
/// the kick's C1.
const EMPTY_STEP: usize = 2;
const B_LETTER: &str = "B";
const B_OCTAVE: i64 = 2;
/// The hit beat's tied note, and the step its tie is on.
const TIED_NOTE: usize = 4;
const TIED_STEP: usize = 5;
/// The half steps of an octave.
const HALF_STEPS_PER_OCTAVE: usize = 12;
/// A glass with room for more than an octave of the roll's rows.
const TALL_GLASS: u16 = 48;
const WIDE_GLASS: u16 = 100;

/// The window on a pattern's Roll tab, its cursor put in the piano roll by Down from the tab, on a step with no note.
pub(super) fn on_roll(name: &str) -> UiWindow {
    let document = Document::new(read_set(DRUM_VOICES), None);
    let mut window = UiWindow::new(SetSession::new(document));
    assert!(window.open(PageAddress::pattern(name)));
    window.session.navigation.trail_mut().top_mut().pattern.go_to_step(EMPTY_STEP);
    down_into_drawing(&mut window, tabs::ROLL);
    window
}

/// The titles of the tabs of the page shown.
fn tab_titles(window: &mut UiWindow) -> Vec<String> {
    let Some(UiPageDescription::Details(page)) = window.description().page else {
        panic!("a pattern's page is a page of details");
    };
    page.tabs.labels.into_iter().map(|label| label.title).collect()
}

/// The lines of the piano roll drawn, each split at its spaces, that name a note: a row's label, its note and what
/// stands after it.
fn row_labels(window: &mut UiWindow) -> Vec<Vec<String>> {
    let Some(UiPageDescription::Details(page)) = window.description().page else {
        panic!("a pattern's page is a page of details");
    };
    let grid = page.grid.expect("the Roll draws the piano roll");
    let is_note =
        |word: &&str| word.chars().next().is_some_and(|letter| NOTE_LETTERS.contains(letter));
    let words = |line: &String| line.split_whitespace().map(str::to_string).collect::<Vec<_>>();
    grid.drawing
        .lines
        .iter()
        .filter(|line| line.split_whitespace().next().as_ref().is_some_and(is_note))
        .map(words)
        .collect()
}

/// A step of a pattern of the window's set, on a row; none where the set holds no such pattern.
fn step_value(window: &UiWindow, name: &str, row: &str, step: usize) -> Option<Data> {
    let pattern = window.session.document.setlist().pattern(name)?;
    value(pattern, row, step).cloned()
}

#[test]
fn a_drum_voice_pattern_has_the_tabs_of_a_melodic_pattern_its_roll_first() {
    let drum = tab_titles(&mut on_roll(HIT_BEAT));
    assert_eq!(drum, tab_titles(&mut on_roll(TUNE)), "a drum voice's tabs are a melodic pattern's");
    assert_eq!(
        drum.first().map(String::as_str),
        Some(llamatron_strings::text::window::MSG_WINDOW_ROLL_TAB)
    );
}

/// Every row of a drum voice's roll is a half step named by its letter, its sign and its octave, with no degree
/// after it: twelve rows in a row name twelve notes.
#[test]
fn a_drum_voice_rolls_rows_are_every_half_step_named_by_letter_with_no_degree() {
    let mut window = on_roll(HIT_BEAT);
    window.perform(UiUserInput::Room(UiGlassRoom { lines: TALL_GLASS, columns: WIDE_GLASS }));
    let rows = row_labels(&mut window);
    assert!(rows.len() >= HALF_STEPS_PER_OCTAVE, "an octave of rows shows: {rows:?}");
    assert!(rows.iter().all(|words| words.len() == 1), "no degree follows a note: {rows:?}");
    let names: BTreeSet<String> = rows[..HALF_STEPS_PER_OCTAVE]
        .iter()
        .map(|words| words[0].trim_end_matches(|letter: char| letter.is_ascii_digit()).to_string())
        .collect();
    assert_eq!(names.len(), HALF_STEPS_PER_OCTAVE, "each row a half step: {names:?}");
}

/// Down from the row of the pattern's first note, C1, and Space writes B0, which the file stores as B in octave 2, by its
/// letter in the Note row; on the drum whose hit rings out on its own the note is one step long, on the drum played by
/// voices it lasts the entry size, tied on.
#[test]
fn space_on_a_drum_voice_roll_writes_the_rows_letter_one_step_long_where_the_hit_rings_out() {
    for (name, is_tied) in [(HIT_BEAT, false), (VOICED_BEAT, true)] {
        let mut window = on_roll(name);
        press(&mut window, &[Key::Down, Key::Space]);
        let letter = step_value(&window, name, PatternRowWords::DEGREE, EMPTY_STEP);
        assert_eq!(letter, Some(Data::text(B_LETTER)), "{name}: the row's letter");
        let octave = step_value(&window, name, PatternRowWords::OCTAVE, EMPTY_STEP);
        assert_eq!(octave, Some(Data::whole(B_OCTAVE)), "{name}: the row's octave");
        let tie = step_value(&window, name, PatternRowWords::TIE, EMPTY_STEP + 1);
        assert_eq!(tie.is_some_and(|tie| tie.is_true()), is_tied, "{name}: tied on");
    }
}

/// The drum voice's roll offers no chord; Split and Entry size, and Adjust on a note, only on the drum played by voices;
/// the melodic tune's roll offers each.
#[test]
fn a_drum_voice_roll_offers_no_chord_and_a_note_length_only_where_its_drum_plays_lengths() {
    let lengths = [Command::Split, Command::EntrySize];
    for (name, has_chords, has_lengths) in
        [(HIT_BEAT, false, false), (VOICED_BEAT, false, true), (TUNE, true, true)]
    {
        let window = on_roll(name);
        let offered = |command: Command| window.availability(command) != Availability::Hidden;
        assert_eq!(offered(Command::Chord), has_chords, "{name}: Chord");
        assert_eq!(window.can_act(Command::Adjust), has_lengths, "{name}: Adjust");
        for command in lengths {
            assert_eq!(offered(command), has_lengths, "{name}: {command:?}");
        }
    }
}

/// `]` on the note of the drum whose hit rings out on its own changes nothing, since its length is not offered.
#[test]
fn lengthening_a_note_of_a_drum_whose_hit_rings_out_changes_nothing() {
    let mut window = on_roll(HIT_BEAT);
    window.session.navigation.trail_mut().top_mut().pattern.go_to_step(0);
    let before = window.session.document.setlist().clone();
    press(&mut window, &[Key::Character(']')]);
    assert_eq!(*window.session.document.setlist(), before);
}

/// A note tied on is drawn over the step it is tied to on the drum played by voices, and on its own first step alone on
/// the drum whose hit rings out on its own.
#[test]
fn a_tied_note_of_a_drum_whose_hit_rings_out_is_drawn_one_step_long() {
    let window = on_roll(HIT_BEAT);
    let scope = window.session.document.scope();
    assert_eq!(Roll::of(scope, HIT_BEAT).covering.get(&TIED_STEP), None);
    assert_eq!(Roll::of(scope, HIT_BEAT).covering.get(&TIED_NOTE), Some(&TIED_NOTE));
    assert_eq!(
        Roll::of(scope, VOICED_BEAT).covering.get(&1),
        Some(&0),
        "the voiced note is tied on"
    );
}
