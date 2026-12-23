// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll on a drum voice's pattern (3895 A), by keys as a person uses it: the pattern's tabs are a melodic
//! pattern's, its rows every half step named by its letter, it offers no chord, and a note's length only where the
//! drum's engine plays it, a note on a drum whose hit rings out on its own drawn one step long; it opens on the octave
//! the drum is played in, C1 its lowest row, the rows outside that octave shaded and taking notes as the others do.

use std::collections::BTreeSet;

use llamatron_core::data::Data;
use llamatron_document::testing::sets::read_set;
use llamatron_document::testing::test_names::TUNE;
use llamatron_document::Document;
use llamatron_drawing::drawn::{Role, DOTS_DOWN};
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::{PatternRowWords, NOTE_LETTERS};
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_session::input::key::Key;

use super::pattern_edits_tests::{down_into_drawing, press};
use super::*;
use crate::testing::{box_areas, UiDescriptionReader};
use crate::window::input::UiGlassRoom;

/// The set of two drum voice tracks and a melodic one, and its patterns: the beat of the drum whose hit rings out on
/// its own, the beat of the drum played by voices that last as long as their notes, and the melodic track's tune.
const DRUM_VOICES: &str = "pages/drum_voices.yml";
pub(super) const HIT_BEAT: &str = "hit beat";
pub(super) const VOICED_BEAT: &str = "voiced beat";
/// A step of both beats that holds no note, and the letter and the octave, as the file counts octaves, of the row under
/// the kick's C1.
pub(super) const EMPTY_STEP: usize = 2;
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

/// The octave the set plays its drums in, as the roll's rows are labeled, and the octave's lowest note.
const DRUM_OCTAVE_LABEL: &str = "1";
const LOWEST_NOTE: &str = "C1";
/// The note under it, and the note over the octave's highest.
const UNDER_LOWEST: &str = "B0";
const OVER_HIGHEST: &str = "C2";
/// The steps of each beat.
const STEPS_OF_A_BEAT: usize = 8;
/// The labels of a pattern's field for how long an entered note is, over its Roll and on its Details tab.
const ENTRY_OVER_ROLL: &str = "Entry";
const ENTRY_SIZE: &str = "Entry size";
/// The tab of a pattern's settings.
const DETAILS_TAB: &str = "Details";

/// Whether a row's label names a note of the octave the drums are played in.
fn is_in_drum_octave(label: &str) -> bool {
    label.trim_start_matches(|letter: char| !letter.is_ascii_digit() && letter != '-')
        == DRUM_OCTAVE_LABEL
}

/// The line of a drawing that names a row's note first, with the note named.
fn named_line((line, text): (u32, &String)) -> Option<(u32, String)> {
    let name = text.split_whitespace().next()?;
    name.starts_with(|letter| NOTE_LETTERS.contains(letter)).then(|| (line, name.to_string()))
}

/// The rows of the piano roll the page shows, each by its line and its note.
pub(super) fn rows_shown(reader: &UiDescriptionReader) -> Vec<(u32, String)> {
    let drawings = reader.drawings();
    drawings.iter().flat_map(|drawing| (0..).zip(&drawing.lines)).filter_map(named_line).collect()
}

/// The note of the lowest row shown.
fn lowest_note(reader: &UiDescriptionReader) -> Option<String> {
    rows_shown(reader).pop().map(|(_, note)| note)
}

/// A drum voice's Roll opens with C1 its lowest row and as much of octave 1 above it as fits, and Down from there goes
/// on to the row under it.
#[test]
fn a_drum_voice_roll_opens_with_c1_its_lowest_row_and_scrolls_on_from_there() {
    for name in [HIT_BEAT, VOICED_BEAT] {
        let mut reader = UiDescriptionReader::of(on_roll(name));
        let rows = rows_shown(&reader);
        assert_eq!(lowest_note(&reader).as_deref(), Some(LOWEST_NOTE), "{name}");
        let in_octave = rows.iter().filter(|(_, note)| is_in_drum_octave(note)).count();
        assert_eq!(in_octave, rows.len().min(HALF_STEPS_PER_OCTAVE), "{name}: {rows:?}");
        reader.press(Key::Down);
        assert_eq!(lowest_note(&reader).as_deref(), Some(UNDER_LOWEST), "{name}: Down goes on");
    }
}

/// Every row of a drum voice's Roll outside octave 1 is shaded, and no row of octave 1 is; a melodic pattern's Roll
/// shades none.
#[test]
fn the_rows_of_a_drum_voice_roll_outside_octave_1_are_shaded() {
    let mut reader = UiDescriptionReader::of(on_roll(HIT_BEAT));
    reader.send(UiUserInput::Room(UiGlassRoom { lines: TALL_GLASS, columns: WIDE_GLASS }));
    for _ in 0..HALF_STEPS_PER_OCTAVE {
        reader.press(Key::Up);
    }
    let shaded_boxes = |reader: &UiDescriptionReader| {
        let drawings = reader.drawings();
        drawings.iter().flat_map(|drawing| box_areas(drawing, Role::OutsideRow)).collect::<Vec<_>>()
    };
    let shaded = shaded_boxes(&reader);
    let is_shaded = |line: u32| {
        shaded.iter().any(|area| (area.top..area.top + area.height).contains(&(line * DOTS_DOWN)))
    };
    let rows = rows_shown(&reader);
    for (line, note) in &rows {
        assert_eq!(is_shaded(*line), !is_in_drum_octave(note), "{note}");
    }
    for note in [OVER_HIGHEST, LOWEST_NOTE, UNDER_LOWEST] {
        assert!(rows.iter().any(|(_, shown)| shown == note), "{note} is shown: {rows:?}");
    }
    assert!(shaded_boxes(&UiDescriptionReader::of(on_roll(TUNE))).is_empty(), "none on a tune");
}

/// Entry size, how long an entered note is, is a field of the drum played by voices and of the tune, and none of the
/// drum whose hit rings out on its own.
#[test]
fn entry_size_is_no_field_of_a_drum_whose_hit_rings_out() {
    for (name, is_shown) in [(HIT_BEAT, false), (VOICED_BEAT, true), (TUNE, true)] {
        let mut reader = UiDescriptionReader::of(on_roll(name));
        assert_eq!(reader.field(ENTRY_OVER_ROLL).is_some(), is_shown, "{name}: over the Roll");
        assert!(reader.click(DETAILS_TAB, UiClickCount::Single), "{name}: the Details tab");
        assert_eq!(reader.field(ENTRY_SIZE).is_some(), is_shown, "{name}: on Details");
    }
}

/// The line under the Roll says no gate of a drum whose hit rings out on its own, and that a step its note is tied onto
/// is empty, as it is drawn; the drum played by voices has both.
#[test]
fn the_line_under_a_drum_voice_roll_says_a_notes_length_only_where_its_drum_plays_it() {
    for (name, key, line) in [
        (HIT_BEAT, Key::Left, "Step 1: C1"),
        (HIT_BEAT, Key::Right, "Step 6: empty"),
        (VOICED_BEAT, Key::Left, "Step 1: C1, gate 1/16"),
        (VOICED_BEAT, Key::Left, "Step 2: tie, holding the note before it"),
    ] {
        let mut reader = UiDescriptionReader::of(on_roll(name));
        let is_said = |reader: &UiDescriptionReader| {
            reader.details_text().lines().any(|shown| shown.trim() == line)
        };
        for _ in 0..STEPS_OF_A_BEAT {
            if is_said(&reader) {
                break;
            }
            reader.press(key);
        }
        assert!(is_said(&reader), "{name}: {line} in {}", reader.details_text());
    }
}
