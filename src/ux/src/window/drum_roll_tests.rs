// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll on a drum voice's pattern (3895 A), by keys as a person uses it: the pattern's tabs are a melodic
//! pattern's, its rows every half step named by its letter, it offers a note's length only where the
//! drum's engine plays it, a note on a drum whose hit rings out on its own drawn one step long; it opens on the octave
//! the drum is played in, C1 its lowest row, the rows outside that octave shaded and taking notes as the others do.

use std::collections::BTreeSet;

use llamatron_document::testing::sets::read_set;
use llamatron_document::testing::test_names::TUNE;
use llamatron_document::Document;
use llamatron_drawing::drawn::{Role, DOTS_DOWN};
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_strings::text::window::MSG_WINDOW_ROLL_TAB;

use super::roll_keys_tests::cursor_cell;
use crate::testing::roll::glass_of;
use crate::testing::{box_areas, window_on, UiDescriptionReader};
use crate::window::input::{UiClickCount, UiGlassRoom};

/// The set of two drum voice tracks and a melodic one, and its patterns: the beat of the drum whose hit rings out on
/// its own, the beat of the drum played by voices that last as long as their notes, and the melodic track's tune.
const DRUM_VOICES: &str = "pages/drum_voices.yml";
pub(super) const HIT_BEAT: &str = "hit beat";
pub(super) const VOICED_BEAT: &str = "voiced beat";
/// A step of both beats without a note, counted from 1.
const EMPTY_STEP: usize = 3;
/// The steps of the hit beat's tied note and of the voiced beat's, each tied on to the step after it.
const TIED_NOTE: usize = 5;
const VOICED_NOTE: usize = 1;
/// The half steps of an octave.
const HALF_STEPS_PER_OCTAVE: usize = 12;
/// A glass with room for more than an octave of the roll's rows.
const TALL_ROOM: UiGlassRoom = glass_of(48, 100);

/// A pattern's Roll, opened from the sidebar.
pub(super) fn roll(name: &str) -> UiDescriptionReader {
    let document = Document::new(read_set(DRUM_VOICES), None);
    let mut reader = UiDescriptionReader::of(window_on(document));
    reader.open_pattern(name);
    assert!(reader.is_cursor_in_drawing(), "{name} opens with the cursor on its Roll");
    reader
}

#[test]
fn a_drum_voice_pattern_has_the_tabs_of_a_melodic_pattern_its_roll_first() {
    let drum = roll(HIT_BEAT).tab_titles();
    assert_eq!(drum, roll(TUNE).tab_titles(), "a drum voice's tabs are a melodic pattern's");
    assert_eq!(drum.first().map(String::as_str), Some(MSG_WINDOW_ROLL_TAB));
}

/// The notes of the rows on screen, from the highest.
fn rows_shown(reader: &UiDescriptionReader) -> Vec<String> {
    reader.pattern_grid().rows().into_iter().map(|(note, _)| note).collect()
}

/// Every row of a drum voice's roll is a half step named by its letter, its sign and its octave, with no degree
/// after it: twelve rows in a row name twelve notes.
#[test]
fn a_drum_voice_rolls_rows_are_every_half_step_named_by_letter_with_no_degree() {
    let mut reader = roll(HIT_BEAT);
    reader.resize_glass(TALL_ROOM);
    let rows = rows_shown(&reader);
    assert!(rows.len() >= HALF_STEPS_PER_OCTAVE, "an octave of rows shows: {rows:?}");
    assert!(reader.pattern_grid().scale_rows().is_empty(), "no degree follows a note: {rows:?}");
    let names: BTreeSet<&str> = rows[..HALF_STEPS_PER_OCTAVE]
        .iter()
        .map(|note| note.trim_end_matches(|letter: char| letter.is_ascii_digit()))
        .collect();
    assert_eq!(names.len(), HALF_STEPS_PER_OCTAVE, "each row a half step: {names:?}");
}

/// Down from the row of the pattern's first note, C1, and Space puts the note B0; on the drum whose hit rings out on its
/// own the note is one step long, on the drum played by voices it lasts the entry size, tied on.
#[test]
fn space_on_a_drum_voice_roll_puts_the_rows_note_one_step_long_where_the_hit_rings_out() {
    for (name, last) in [(HIT_BEAT, EMPTY_STEP), (VOICED_BEAT, EMPTY_STEP + 1)] {
        let mut reader = roll(name);
        reader.press(Key::Down);
        while cursor_cell(&reader).1 < EMPTY_STEP {
            reader.press(Key::Right);
        }
        reader.press(Key::Space);
        let put = (UNDER_LOWEST.to_string(), EMPTY_STEP, last);
        let notes = reader.pattern_grid().notes(Role::Note);
        assert!(notes.contains(&put), "{name}: {put:?} in {notes:?}");
    }
}

/// The drum voice's roll offers Split, and Adjust on a note, only on the drum played by voices; the melodic tune's roll
/// offers both.
#[test]
fn a_drum_voice_roll_offers_a_note_length_only_where_its_drum_plays_lengths() {
    for (name, has_lengths) in [(HIT_BEAT, false), (VOICED_BEAT, true), (TUNE, true)] {
        let reader = roll(name);
        let is_split_offered = reader.window().availability(Command::Split) != Availability::Hidden;
        assert_eq!(is_split_offered, has_lengths, "{name}: Split");
        assert_eq!(reader.window().can_act(Command::Adjust), has_lengths, "{name}: Adjust");
    }
}

/// `]` on the note of the drum whose hit rings out on its own changes nothing, since its length is not offered.
#[test]
fn lengthening_a_note_of_a_drum_whose_hit_rings_out_changes_nothing() {
    let mut reader = roll(HIT_BEAT);
    assert_eq!(cursor_cell(&reader), (LOWEST_NOTE.to_string(), 1), "on the first note");
    let before = reader.saved_set();
    reader.press(Key::Character(']'));
    assert_eq!(reader.saved_set(), before);
}

/// A note tied on is drawn over the step it is tied to on the drum played by voices, and on its own first step alone on
/// the drum whose hit rings out on its own.
#[test]
fn a_tied_note_of_a_drum_whose_hit_rings_out_is_drawn_one_step_long() {
    for (name, first, last) in
        [(HIT_BEAT, TIED_NOTE, TIED_NOTE), (VOICED_BEAT, VOICED_NOTE, VOICED_NOTE + 1)]
    {
        let notes = roll(name).pattern_grid().notes(Role::Note);
        let from_first = notes.iter().find(|(_, step, _)| *step == first);
        assert_eq!(from_first.map(|(_, _, last)| *last), Some(last), "{name}: {notes:?}");
    }
}

/// The octave the set plays its drums in, as the roll's rows are labeled, and the octave's lowest note.
const DRUM_OCTAVE: i64 = 1;
const LOWEST_NOTE: &str = "C1";
/// The note under it, and the note over the octave's highest.
const UNDER_LOWEST: &str = "B0";
const OVER_HIGHEST: &str = "C2";
/// The steps of each beat.
const STEPS_OF_A_BEAT: usize = 8;
/// The label of a pattern's field for how long an entered note is.
const ENTRY_SIZE: &str = "Entry size";
/// The tab of a pattern's settings.
const DETAILS_TAB: &str = "Details";

/// Whether a row's label names a note of the octave the drums are played in.
fn is_in_drum_octave(label: &str) -> bool {
    label.trim_start_matches(|letter: char| !letter.is_ascii_digit() && letter != '-')
        == DRUM_OCTAVE.to_string()
}

/// A drum voice's Roll opens with C1 its lowest row and as much of octave 1 above it as fits, and Down from there goes
/// on to the row under it.
#[test]
fn a_drum_voice_roll_opens_with_c1_its_lowest_row_and_scrolls_on_from_there() {
    for name in [HIT_BEAT, VOICED_BEAT] {
        let mut reader = roll(name);
        let rows = rows_shown(&reader);
        assert_eq!(rows.last().map(String::as_str), Some(LOWEST_NOTE), "{name}");
        let in_octave = rows.iter().filter(|note| is_in_drum_octave(note)).count();
        assert_eq!(in_octave, rows.len().min(HALF_STEPS_PER_OCTAVE), "{name}: {rows:?}");
        reader.arrow_to(Key::Down, (UNDER_LOWEST, 1));
        let lowest = rows_shown(&reader).pop();
        assert_eq!(lowest.as_deref(), Some(UNDER_LOWEST), "{name}: Down goes on");
    }
}

/// Every row of a drum voice's Roll outside octave 1 is shaded, and no row of octave 1 is; a melodic pattern's Roll
/// shades none.
#[test]
fn the_rows_of_a_drum_voice_roll_outside_octave_1_are_shaded() {
    let mut reader = roll(HIT_BEAT);
    reader.resize_glass(TALL_ROOM);
    for _ in 0..HALF_STEPS_PER_OCTAVE {
        reader.press(Key::Up);
    }
    let shaded_boxes = |reader: &UiDescriptionReader| {
        let drawing = reader.drawing();
        drawing.map(|drawing| box_areas(drawing, Role::OutsideRow)).unwrap_or_default()
    };
    let shaded = shaded_boxes(&reader);
    let is_shaded = |line: u32| {
        shaded.iter().any(|area| (area.top..area.top + area.height).contains(&(line * DOTS_DOWN)))
    };
    let rows = reader.pattern_grid().rows();
    for (note, line) in &rows {
        assert_eq!(is_shaded(*line), !is_in_drum_octave(note), "{note}");
    }
    for note in [OVER_HIGHEST, LOWEST_NOTE, UNDER_LOWEST] {
        assert!(rows.iter().any(|(shown, _)| shown == note), "{note} is shown: {rows:?}");
    }
    assert!(shaded_boxes(&roll(TUNE)).is_empty(), "none on a tune");
}

/// Entry size, how long an entered note is, is a field of the drum played by voices and of the tune, and none of the
/// drum whose hit rings out on its own.
#[test]
fn entry_size_is_no_field_of_a_drum_whose_hit_rings_out() {
    for (name, is_shown) in [(HIT_BEAT, false), (VOICED_BEAT, true), (TUNE, true)] {
        let mut reader = roll(name);
        reader.click(DETAILS_TAB, UiClickCount::Single);
        assert_eq!(reader.is_shown(ENTRY_SIZE), is_shown, "{name}: on Details");
    }
}

/// The line under the Roll says no gate of a drum whose hit rings out on its own; of the drum played by voices it says
/// how long the whole note is, and that a step inside a note is empty.
#[test]
fn the_line_under_a_drum_voice_roll_says_a_notes_length_only_where_its_drum_plays_it() {
    for (name, line) in [
        (HIT_BEAT, "Step 1: C1"),
        (HIT_BEAT, "Step 6: empty"),
        (VOICED_BEAT, "Step 1: C1, length 1/8"),
        (VOICED_BEAT, "Step 2: empty"),
    ] {
        let mut reader = roll(name);
        let is_said = |reader: &UiDescriptionReader| {
            reader.details_text().lines().any(|shown| shown.trim() == line)
        };
        for _ in 0..STEPS_OF_A_BEAT {
            if is_said(&reader) {
                break;
            }
            reader.press(Key::Right);
        }
        assert!(is_said(&reader), "{name}: {line} in {}", reader.details_text());
    }
}
