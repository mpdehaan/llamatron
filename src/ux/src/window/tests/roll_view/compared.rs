// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Compare with, over a pattern's piano roll: another pattern of the set chosen, whose notes are then drawn behind the
//! pattern's own at the time and the pitch where they sound, to look at and nothing more.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::pattern::STEP_SIZE;
use llamatron_strings::labels::MSG_COMPARE_WITH_LABEL;
use llamatron_strings::marks::MSG_NONE_SHOWN;

use super::constants::{BORROWED_SCALE, CHOICES, COMPARED_EXPORT_FOLDER, SPARE_LETTERS};
use super::*;
use crate::testing::box_areas;
use crate::testing::patterns::UiTilePart;
use crate::testing::roll::UiShownNote;

/// A pattern the tests add, no clip playing it, and its name after it is renamed.
const SPARE: &str = "spare tune";
const RENAMED: &str = "other tune";
/// The steps of the pattern added, 1/8 each where the tune's are 1/16, and the notes on them: a step, a degree, and a
/// scale borrowed there. The first is where the tune has the same note; the second is between two rows of G Major.
const SPARE_STEP: &str = "1/8";
const SPARE_STEPS: i64 = 8;
const SPARE_NOTES: [(usize, i64, Option<&str>); 3] =
    [(0, 5, None), (1, 3, Some(BORROWED_SCALE)), (4, 1, None)];
const SPARE_OCTAVE: i64 = 6;
/// Those notes as they are drawn behind the tune: the first from where the tune's own note ends.
const SPARE_DRAWN: [(&str, usize, usize); 3] = [("G4", 9, 10), ("A#4", 3, 4), ("D5", 2, 2)];
/// How many rows are over those of the tune's notes, which are higher than the bass's.
const ROWS_OVER_THE_TUNE: u32 = 20;

/// The notes of the pattern added, written on its steps of 1/8.
fn write_spare_notes(pattern: &mut Pattern) -> Result<(), Refused> {
    let size = STEP_SIZE.kind().lengths().into_iter().find(|size| size.to_string() == SPARE_STEP);
    pattern.set(&STEP_SIZE, size)?;
    for (step, degree, scale) in SPARE_NOTES {
        pattern.set_value(PatternRowWords::DEGREE, step, Some(Data::whole(degree)))?;
        pattern.set_value(PatternRowWords::OCTAVE, step, Some(Data::whole(SPARE_OCTAVE)))?;
        pattern.set_value(PatternRowWords::CHORD_SCALE, step, scale.map(Data::text))?;
    }
    Ok(())
}

/// The tests' set with the pattern added.
fn set_with_spare() -> Document {
    let mut document = test_document();
    let blank = Pattern::blank_of_kind(SPARE_STEPS, None, TrackType::Normal).expect("blank steps");
    document.change_set(|set| set.add_pattern(SPARE, blank).expect("the pattern is added"));
    document.change_pattern(SPARE, write_spare_notes).expect("its notes are written");
    document.record_edit();
    document
}

/// The reader on the verse's tune, every step on screen, the pattern added compared with it.
fn on_tune_compared() -> UiDescriptionReader {
    let mut reader = on_clips_roll(set_with_spare(), TUNES, VERSE);
    reader.resize_glass(WIDE_ROOM);
    compare_with(&mut reader, SPARE);
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), SPARE);
    reader
}

fn compare_with(reader: &mut UiDescriptionReader, name: &str) {
    reader.click(MSG_COMPARE_WITH_LABEL, UiClickCount::Single);
    reader.take_tile(name);
}

/// The notes drawn behind the pattern's own.
fn behind(reader: &UiDescriptionReader) -> BTreeSet<UiShownNote> {
    roll(reader).notes(Role::NoteBehind)
}

/// Compare with starts on none. ENTER and a click each open the window of the patterns with none first and the set's other
/// patterns by name, without kits'. A search narrows them, and the window opens again on the one chosen.
#[test]
fn compare_with_starts_on_none_and_offers_the_sets_other_patterns_with_no_kits() {
    let mut reader = on_clips_roll(test_document(), TUNES, VERSE);
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), MSG_NONE_SHOWN);
    assert!(behind(&reader).is_empty());
    reader.click(MSG_COMPARE_WITH_LABEL, UiClickCount::Single);
    assert_eq!(reader.tiles(), CHOICES, "a click opens the window");
    reader.arrow_to(Key::Right, CHOICES[0]);
    reader.arrow_to(Key::Left, MSG_NONE_SHOWN);
    reader.press(Key::Escape);
    reader.press(Key::Enter);
    assert_eq!(reader.tiles(), CHOICES, "so does ENTER");

    let mut reader = on_clips_roll(set_with_spare(), TUNES, VERSE);
    reader.click(MSG_COMPARE_WITH_LABEL, UiClickCount::Single);
    assert_eq!(reader.tiles().len(), CHOICES.len() + 1);
    reader.type_in_box(SPARE_LETTERS);
    assert_eq!(reader.tiles(), [SPARE], "typing narrows the patterns");
    reader.press(Key::Enter);
    reader.press(Key::Enter);
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), SPARE, "ENTER on its tile chooses it");
    reader.press(Key::Enter);
    assert_eq!(reader.tile_under_cursor(), Some(SPARE), "the window opens on it");
    reader.click_titled_tile(MSG_NONE_SHOWN, UiClickCount::Double);
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), MSG_NONE_SHOWN);
}

/// The other pattern's notes are drawn where they sound, though its steps are longer and a note is of another scale: one
/// between two rows has a row, a note of the pattern's own covers what is behind it, and no line of the grid crosses
/// one (17).
#[test]
fn the_notes_of_the_pattern_compared_are_drawn_where_they_sound_and_nowhere_under_a_note() {
    let reader = on_tune_compared();
    let expected = SPARE_DRAWN.map(|(note, first, last)| (note.to_string(), first, last));
    assert_eq!(behind(&reader), BTreeSet::from(expected));
    let drawing = reader.drawing().expect("the Roll's drawing");
    let crosses = |area: &DotArea| {
        drawing.primitives.iter().any(|shape| match shape {
            Primitive::Line { from, to, role: Role::StepLine | Role::BeatLine } => {
                let is_inside = area.left < from.x && from.x < area.left + area.width;
                from.x == to.x && is_inside && from.y < area.top + area.height && area.top < to.y
            }
            _ => false,
        })
    };
    let areas = box_areas(drawing, Role::NoteBehind);
    assert!(!areas.iter().any(crosses), "no line crosses a note behind");
}

/// A shorter pattern is drawn once, from the start; the end of a longer one is not drawn (18).
#[test]
fn a_shorter_pattern_is_drawn_once_and_the_end_of_a_longer_one_is_not_drawn() {
    let reader = on_tune_compared();
    let last = behind(&reader).into_iter().map(|(_, _, last)| last).max();
    assert_eq!(last, Some(SPARE_DRAWN[0].2), "once");
    let mut reader = on_clips_roll(set_with_bass_of_a_bar(), BASS, VERSE);
    compare_with(&mut reader, VERSE_TUNE);
    assert_eq!(roll(&reader).steps().len(), BAR_OF_EIGHTHS, "the pattern is no longer than it was");
    reader.resize_glass(TALL_ROOM);
    reader.scroll_rows(ROWS_OVER_THE_TUNE);
    let rows = roll(&reader).rows();
    assert!(rows.iter().any(|(note, _)| note == "D5"), "the tune's rows on screen: {rows:?}");
    let first_bar = [("D5", 1), ("D5", 2), ("D5", 3), ("B3", 4), ("D5", 5), ("E5", 6), ("D5", 7)];
    let drawn: BTreeSet<(String, usize)> =
        behind(&reader).into_iter().map(|(note, first, _)| (note, first)).collect();
    assert_eq!(
        drawn,
        first_bar.map(|(note, first)| (note.to_string(), first)).into(),
        "its first bar"
    );
}

/// A click and a drag on a note behind act as on an empty cell, and Bksp there erases nothing: the pattern compared stays
/// as it is. Listen plays the pattern's own notes alone. Bksp on the field gives none (19).
#[test]
fn the_notes_behind_take_no_click_no_drag_and_no_key_and_are_not_heard() {
    let mut reader = on_tune_compared();
    let shared = behind(&reader);
    let (note, first, last) = SPARE_DRAWN[0];
    let is_own = |reader: &UiDescriptionReader, step: usize| {
        roll(reader).notes(Role::Note).iter().any(|(row, at, _)| row == note && *at == step)
    };
    assert!(!is_own(&reader, first));
    reader.click_step(note, first, UiClickCount::Single);
    assert!(is_own(&reader, first), "a click puts a note there, as on any empty cell");
    reader.press(Key::Backspace);
    assert!(!is_own(&reader, first), "Bksp takes the pattern's own note away");
    assert_eq!(behind(&reader), shared, "the pattern compared stays as it is");
    reader.drag_steps((note, last), &[(note, last + PAIR)]);
    assert!(is_own(&reader, last), "a drag draws a note from there, as on any empty cell");
    reader.press(Key::Backspace);
    assert_eq!(behind(&reader), shared, "the pattern compared stays as it is");

    let listened = |compared: Option<&str>| {
        let mut reader = UiDescriptionReader::of(window_on(set_with_spare()));
        reader.open_pattern(VERSE_TUNE);
        if let Some(name) = compared {
            compare_with(&mut reader, name);
        }
        reader.listened_notes()
    };
    assert_eq!(listened(Some(SPARE)), listened(None));

    let mut reader = on_tune_compared();
    reader.move_to(MSG_COMPARE_WITH_LABEL);
    reader.press(Key::Backspace);
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), MSG_NONE_SHOWN);
    assert!(behind(&reader).is_empty());
}

/// The choice lasts while the set is open: it is there when the pattern is opened again, follows the pattern renamed, and
/// is none once that one is deleted. It is no change of the set and none of an export (20).
#[test]
fn the_pattern_compared_lasts_while_the_set_is_open_and_is_no_change_of_the_set() {
    let mut reader = on_clips_roll(set_with_spare(), TUNES, VERSE);
    let exported_before = exported(&mut reader, COMPARED_EXPORT_FOLDER);
    let before = (reader.has_unsaved_changes(), reader.saved_set());
    compare_with(&mut reader, SPARE);
    assert_eq!((reader.has_unsaved_changes(), reader.saved_set()), before, "no change");
    assert_eq!(
        exported(&mut reader, COMPARED_EXPORT_FOLDER),
        exported_before,
        "the export is the same"
    );

    reader.press(ARRANGE_KEY);
    open_clips_roll(&mut reader, TUNES, VERSE);
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), SPARE, "as it was on the page before");
    reader.open_patterns();
    reader.click_tile(SPARE, UiTilePart::Name, UiClickCount::Double);
    reader.type_in_box(RENAMED);
    reader.press(Key::Enter);
    reader.press(Key::Escape);
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), RENAMED, "the renamed one");
    reader.open_patterns();
    reader.click_tile(RENAMED, UiTilePart::Picture, UiClickCount::Single);
    reader.press(Key::Backspace);
    assert!(!reader.tiles().iter().any(|name| name == RENAMED), "it is deleted");
    reader.press(Key::Escape);
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), MSG_NONE_SHOWN, "none is left");
}
