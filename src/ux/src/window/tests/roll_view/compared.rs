// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Compare with, over a pattern's piano roll: another pattern of the set chosen, whose notes are then drawn behind the
//! pattern's own at the time and the pitch where they sound, to look at and nothing more.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::generators::chords::MSG_CHORDS_FROM_LABEL;
use llamatron_model::objects::pattern::STEP_SIZE;
use llamatron_session::dragging::LandingKind;
use llamatron_session::navigation::focus::FieldId;
use llamatron_session::pattern_page::roll_behind::RollSource;
use llamatron_strings::labels::MSG_COMPARE_WITH_LABEL;
use llamatron_strings::marks::MSG_NONE_SHOWN;

use super::constants::{BORROWED_SCALE, CHOICES, COMPARED_EXPORT_FOLDER, SPARE_LETTERS};
use super::*;
use crate::description::drag::UiDragLook;
use crate::testing::box_areas;
use crate::testing::roll::UiRollNote;
use crate::window::input::UiRowsScroll;
use crate::window::roll_keys_tests::listened_notes;

/// A pattern the tests add, no clip playing it, and its name after it is renamed.
const SPARE: &str = "spare tune";
const RENAMED: &str = "other tune";
/// A drum's pattern of the tests' set.
const KIT_PATTERN: &str = "verse beat";
/// The key that renames a row of the sidebar.
const RENAME_KEY: Key = Key::Character('n');
/// The steps of the pattern added, 1/8 each where the tune's are 1/16, and the notes on them: a step, a degree, and a
/// scale borrowed there. The first is where the tune has the same note; the second is between two rows of G Major.
const SPARE_STEP: &str = "1/8";
const SPARE_STEPS: i64 = 8;
const SPARE_NOTES: [(usize, i64, Option<&str>); 3] =
    [(0, 5, None), (1, 3, Some(BORROWED_SCALE)), (4, 1, None)];
const SPARE_OCTAVE: i64 = 6;
/// Those notes as they are drawn behind the tune: the first from where the tune's own note ends.
const SPARE_DRAWN: [(&str, usize, usize); 3] = [("G4", 9, 10), ("A#4", 3, 4), ("D5", 2, 2)];
/// The steps of the bass's pattern, one bar, shorter than the tune.
const BASS_STEPS: usize = 8;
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
fn window_with_spare() -> UiWindow {
    let mut window = test_window();
    let document = &mut window.session.document;
    let kind = TrackType::Normal;
    let blank = BlankPattern { name: SPARE, steps: SPARE_STEPS, group: None, kind };
    document.change_set(|set| set.add_blank_pattern(&blank).expect("the pattern is added"));
    document.change_pattern(SPARE, write_spare_notes).expect("its notes are written");
    document.record_edit();
    window
}

/// The reader on the verse's tune, every step on screen, the pattern added compared with it.
fn on_tune_compared() -> UiDescriptionReader {
    let mut reader = on_clips_roll(window_with_spare(), TUNES, VERSE);
    reader.send(UiUserInput::Room(WIDE_ROOM));
    choose_in(&mut reader, MSG_COMPARE_WITH_LABEL, SPARE);
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), Some(SPARE));
    reader
}

/// The notes drawn behind the pattern's own.
fn behind(reader: &UiDescriptionReader) -> BTreeSet<UiRollNote> {
    roll(reader).notes(Role::NoteBehind)
}

/// A pattern of the set.
fn pattern<'a>(reader: &'a UiDescriptionReader, name: &str) -> &'a Pattern {
    reader.window().session.document.setlist().pattern(name).expect("the set has the pattern")
}

/// Compare with starts on none. ENTER and a click each open the list of the set's patterns by name, none first, without
/// the one shown and without kits'. With ten choices it is searched by typing (15).
#[test]
fn compare_with_starts_on_none_and_lists_the_sets_other_patterns_with_no_kits() {
    let mut reader = on_clips_roll(test_window(), TUNES, VERSE);
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), Some(MSG_NONE_SHOWN));
    assert!(behind(&reader).is_empty());
    go_to_field(&mut reader, MSG_COMPARE_WITH_LABEL);
    reader.press(Key::Enter);
    assert_eq!(reader.subwindow_rows(), CHOICES, "ENTER opens the list");
    assert!(reader.search_line().is_none(), "nine choices are not searched");
    reader.press(Key::Escape);
    assert!(reader.click(MSG_COMPARE_WITH_LABEL, UiClickCount::Single));
    assert_eq!(reader.subwindow_rows(), CHOICES, "so does a click");

    let mut reader = on_clips_roll(window_with_spare(), TUNES, VERSE);
    go_to_field(&mut reader, MSG_COMPARE_WITH_LABEL);
    reader.press(Key::Enter);
    assert_eq!(reader.subwindow_rows().len(), CHOICES.len() + 1);
    assert!(reader.search_line().is_some(), "ten choices are searched");
    for letter in SPARE_LETTERS.chars() {
        reader.press(Key::Character(letter));
    }
    assert_eq!(reader.subwindow_rows(), [SPARE], "typing narrows the list");
    reader.press(Key::Enter);
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), Some(SPARE), "ENTER chooses what is left");
}

/// A pattern dragged from the sidebar's list onto the field is chosen there, which is no change of the set; the pattern
/// shown and a kit's land nowhere on it, and no pattern lands on Chords from (16).
#[test]
fn a_pattern_dragged_from_the_sidebar_onto_compare_with_is_chosen() {
    let mut reader = on_clips_roll(window_with_spare(), TUNES, VERSE);
    let is_unsaved = reader.window().session.document.is_dirty();
    let chords_from = reader.value(MSG_CHORDS_FROM_LABEL).map(str::to_string);
    let page = reader.window().page_address().clone();
    let [onto, elsewhere] = [RollSource::CompareWith, RollSource::ChordsFrom]
        .map(|source| Focus::Field(FieldId::RollSource(source)));
    for (name, place) in [(VERSE_TUNE, &onto), (KIT_PATTERN, &onto), (SPARE, &elsewhere)] {
        let letting_go = reader.carry(name, place).expect("the sidebar lists it");
        assert_eq!(reader.landing(), None, "{name} lands nowhere there");
        reader.send(letting_go);
    }
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), Some(MSG_NONE_SHOWN));
    assert_eq!(reader.value(MSG_CHORDS_FROM_LABEL), chords_from.as_deref());

    let letting_go = reader.carry(SPARE, &onto).expect("the sidebar lists it");
    assert_eq!(reader.landing(), Some((onto, LandingKind::Onto)), "the field is outlined");
    let look = reader.dragged().map(|drag| &drag.look);
    assert_eq!(look, Some(&UiDragLook::NameAtCorner), "its outline is seen over the name");
    reader.send(letting_go);
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), Some(SPARE));
    assert!(!behind(&reader).is_empty(), "its notes are drawn");
    assert_eq!(*reader.window().page_address(), page, "the page stays");
    assert_eq!(reader.window().session.document.is_dirty(), is_unsaved, "no change of the set");
}

/// The other pattern's notes are drawn where they sound, though its steps are longer and a note is of another scale: one
/// between two rows has a row, a note of the pattern's own covers what is behind it, and no line of the grid crosses
/// one (17).
#[test]
fn the_notes_of_the_pattern_compared_are_drawn_where_they_sound_and_nowhere_under_a_note() {
    let reader = on_tune_compared();
    let expected = SPARE_DRAWN.map(|(note, first, last)| (note.to_string(), first, last));
    assert_eq!(behind(&reader), BTreeSet::from(expected));
    let drawing = reader.drawings()[0];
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
    let mut reader = on_clips_roll(test_window(), BASS, VERSE);
    choose_in(&mut reader, MSG_COMPARE_WITH_LABEL, VERSE_TUNE);
    assert_eq!(roll(&reader).steps().len(), BASS_STEPS, "the pattern is no longer than it was");
    reader.send(UiUserInput::Room(TALL_ROOM));
    reader.send(UiUserInput::Rows(UiRowsScroll { first: ROWS_OVER_THE_TUNE }));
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
    let before = pattern(&reader, SPARE).clone();
    let (note, first, last) = SPARE_DRAWN[0];
    let cell = roll(&reader).cell(note, first).expect("the note is on screen");
    let is_own = |reader: &UiDescriptionReader, step: usize| {
        roll(reader).notes(Role::Note).iter().any(|(row, at, _)| row == note && *at == step)
    };
    assert!(!is_own(&reader, first));
    assert!(reader.drag_in_drawing(cell, &[cell]), "a click");
    assert!(is_own(&reader, first), "a click puts a note there, as on any empty cell");
    reader.press(Key::Backspace);
    assert!(!is_own(&reader, first), "Bksp takes the pattern's own note away");
    let cell = roll(&reader).cell(note, last).expect("the note's end");
    let aside = roll(&reader).cell(note, last + PAIR).expect("a cell after it");
    assert!(reader.drag_in_drawing(cell, &[aside]), "a drag");
    assert!(is_own(&reader, last), "a drag draws a note from there, as on any empty cell");
    assert_eq!(*pattern(&reader, SPARE), before, "the pattern compared stays as it is");

    let mut alone = on_clips_roll(window_with_spare(), TUNES, VERSE).into_window();
    let mut compared = on_tune_compared().into_window();
    assert_eq!(listened_notes(&mut compared), listened_notes(&mut alone), "heard alone");

    let mut reader = on_tune_compared();
    go_to_field(&mut reader, MSG_COMPARE_WITH_LABEL);
    reader.press(Key::Backspace);
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), Some(MSG_NONE_SHOWN));
    assert!(behind(&reader).is_empty());
}

/// The choice lasts while the set is open: it is there when the pattern is opened again, follows the pattern renamed, and
/// is none once that one is deleted. It is no change of the set and none of an export (20).
#[test]
fn the_pattern_compared_lasts_while_the_set_is_open_and_is_no_change_of_the_set() {
    let mut reader = on_clips_roll(window_with_spare(), TUNES, VERSE);
    let exported_before = exported(&mut reader, COMPARED_EXPORT_FOLDER);
    let is_unsaved = reader.window().session.document.is_dirty();
    let set = reader.window().session.document.setlist().clone();
    choose_in(&mut reader, MSG_COMPARE_WITH_LABEL, SPARE);
    let document = &reader.window().session.document;
    assert_eq!((document.is_dirty(), document.setlist()), (is_unsaved, &set), "no change");
    assert_eq!(
        exported(&mut reader, COMPARED_EXPORT_FOLDER),
        exported_before,
        "the export is the same"
    );

    reader.press(ARRANGE_KEY);
    open_clips_roll(&mut reader, TUNES, VERSE);
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), Some(SPARE), "as it was on the page before");
    assert!(reader.click(SPARE, UiClickCount::Single), "the sidebar lists it");
    reader.press(RENAME_KEY);
    assert!(reader.type_in_box(RENAMED), "Rename asks for a name");
    reader.press(Key::Enter);
    assert!(reader.click(VERSE_TUNE, UiClickCount::Double), "back to the tune");
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), Some(RENAMED), "the renamed one");
    assert!(reader.click(RENAMED, UiClickCount::Single), "the sidebar lists it");
    reader.press(Key::Backspace);
    if reader.is_subwindow_open() {
        reader.press(Key::Enter);
    }
    assert!(reader.click(VERSE_TUNE, UiClickCount::Double), "back to the tune");
    assert!(!reader.sidebar_rows().iter().any(|row| row == RENAMED), "it is deleted");
    assert_eq!(reader.value(MSG_COMPARE_WITH_LABEL), Some(MSG_NONE_SHOWN), "none is left");
}
