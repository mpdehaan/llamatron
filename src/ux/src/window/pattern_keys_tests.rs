// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's steps edited by keys on its Grid tab, on the wizard's song: the cursor put in the drawing and moved,
//! every row's kind's key making the session's own edit as one undo step, a number typed digit by digit and asked in a
//! box, a step put in and taken out, the step playing lit, and ENTER on the Chord row opening the Chord dialog.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures::wizard_song;
use llamatron_document::Document;
use llamatron_drawing::drawn::{DotArea, Role, DOTS_ACROSS};
use llamatron_engine::realizer::TEST_SEED;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::Target;
use llamatron_model::file::constants::file_format::{PatternRowWords, NOTE_LETTERS};
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::generators::chords::MSG_CHORDS_FROM_LABEL;
use llamatron_model::objects::pattern::rows::RowKind;
use llamatron_model::objects::pattern::step_rows::{StepWrite, WRITE_STEP};
use llamatron_model::objects::pattern::DIRECTION;
use llamatron_model::objects::song::clip_patterns::patterns_for_track;
use llamatron_model::objects::song::DEFAULT_VELOCITY;
use llamatron_model::pages::chord_lists::ChordList;
use llamatron_model::pages::pattern_rows::edits::{RowAct, RowCell, RowInput};
use llamatron_model::pages::pattern_rows::RowName;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::history::HistoryDirection;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::FieldId;
use llamatron_session::open_dialog::OpenDialog;
use llamatron_strings::labels::{
    MSG_COMPARE_WITH_LABEL, MSG_DIRECTION_SHORT_LABEL, MSG_ENTRY_SHORT_LABEL, MSG_KIND_LABEL,
    MSG_SCALE_LABEL, MSG_STEPS_SHORT_LABEL, MSG_STEP_SIZE_LABEL, MSG_TIME_SHORT_LABEL,
};
use llamatron_strings::marks;

use super::pattern_edits_tests::{
    down_into_drawing, melodic_pattern, on_pattern, operated, press, set,
};
use super::tests::{choose, ARRANGE_KEY, MODE_KEYS, WAIT_STEP, WAIT_STEPS};
use super::*;
use crate::description::details::{
    UiColumnDescription, UiFieldControl, UiFieldDescription, UiGroupStyle, UiPageSection,
};
use crate::description::subwindow::UiSubwindowDescription;
use crate::looks::bespoke::pattern::shown_pattern;
use crate::looks::details::cells;
use crate::looks::measures::VALUE_GAP_CELLS;
use crate::testing::{box_areas, cursor_line, UiDescriptionReader};
use crate::window::input::{
    UiClickCount, UiGridCell, UiKeyStroke, UiModifiers, UiPointerButton, UiPointerPress,
    UiUserInput,
};
use crate::window::kit_keys_tests::on_kit;
use crate::window::targets::UiTargetId;
use crate::window::tests::type_and_answer;

/// The keys this file presses, each by what it does here.
const INSERT_STEP_KEY: Key = Key::Character('i');
const REMOVE_STEP_KEY: Key = Key::Character('d');

/// The web engine's names of the keys the tests press.
const DOWN_KEY: Key = Key::Down;
const UP_KEY: Key = Key::Up;
const RIGHT_KEY: Key = Key::Right;
const ENTER_KEY: Key = Key::Enter;
const SPACE_KEY: Key = Key::Space;
const MORE_KEY: Key = Key::Character(']');
const LESS_KEY: Key = Key::Character('[');
/// The values a test steps each field over a drawing through.
const STEPPED_VALUES: usize = 8;
/// A number far past the end of any row's range either way.
const FAR_PAST: i64 = 1_000_000;
const LISTEN_KEY: Key = Key::Character('l');
/// The most rows of a pattern's steps a walk passes, past every row of every section.
const MOST_ROWS: usize = 200;
/// A number typed into a row, digit by digit, and its digits.
const TYPED: i64 = 12;
const TYPED_DIGITS: [Key; 2] = [Key::Character('1'), Key::Character('2')];
/// A number answered in a row's box.
const ANSWERED: i64 = 64;
/// The digit that puts the scale's first degree on a step.
const FIRST_DEGREE: Key = Key::Character('1');

/// The window on a melodic pattern's Grid tab, the cursor put in its steps by Down from the tab.
pub(super) fn on_grid() -> (UiWindow, String) {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    down_into_drawing(&mut window, tabs::GRID);
    (window, name)
}

/// The steps' row the cursor is on, and its step.
pub(super) fn cursor_row(window: &UiWindow) -> (RowName, usize) {
    let document = &window.session.document;
    let shown =
        shown_pattern(document, window.session.navigation.trail().top()).expect("a pattern's page");
    let page = shown.page(document);
    (page.rows().reachable_row(page.view.row()).1, page.cursor_step())
}

/// Every section of the steps opened, so that a walk meets every row.
pub(super) fn open_every_section(window: &mut UiWindow) {
    for section in RowSection::ALL {
        let document = &window.session.document;
        let shown =
            shown_pattern(document, window.session.navigation.trail().top()).expect("a page");
        if !shown.page(document).rows().is_open(section.word()) {
            let mut opened = shown.page(document).with_section_switched(section);
            opened.go_to(shown.view.cursor());
            window.session.navigation.trail_mut().top_mut().pattern = opened;
        }
    }
}

/// The clicks that close an open section and open it again.
const CLICKS_TO_OPEN_AGAIN: usize = 2;

/// The key a walk presses on a row of a kind, and the act the session makes of that key there.
fn key_of(kind: RowKind) -> (Key, RowAct) {
    match kind {
        RowKind::Toggle | RowKind::KeyswitchSlot => (SPACE_KEY, RowAct::Toggle),
        _ => (MORE_KEY, RowAct::More),
    }
}

/// The value a step's row holds, as a whole number.
fn whole_at(window: &UiWindow, name: &str, row: &str, step: usize) -> Option<i64> {
    let pattern = window.session.document.setlist().pattern(name)?;
    pattern.row(row)?.get(step)?.as_i64()
}

/// Down from the Grid's tab reaches the pattern's fields over the steps, Steps first; Down from their lower row puts
/// the cursor in the steps, and Up from the steps' top row takes it back to the lowest field, Time.
#[test]
fn down_from_the_grid_tab_reaches_the_fields_then_the_steps_and_up_from_their_top_takes_it_back() {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    let grid = tabs::GRID;
    window.session.navigation.trail_mut().top_mut().show_tab(Some(grid));
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::Tab(grid));
    press(&mut window, &[DOWN_KEY]);
    let cursor = window.session.navigation.trail().top().cursor.clone();
    assert_eq!(cursor, Some(Focus::Field(FieldId::Size)), "Down from the tab reaches Steps");
    down_into_drawing(&mut window, grid);
    assert_eq!(window.session.navigation.trail().top().cursor, Some(Focus::GridCell));
    let page = window.live_page().expect("the pattern's page");
    let drawn = page.grid.as_ref().expect("the steps' drawing");
    assert!(drawn.drawing.has_cursor(), "the drawing's cursor is drawn");
    assert_eq!(page.cursor, drawn.target, "the page's cursor is in the drawing");
    let (_, step) = cursor_row(&window);
    press(&mut window, &[RIGHT_KEY]);
    assert_eq!(cursor_row(&window).1, step + 1, "Right moves along the steps");
    press(&mut window, &[UP_KEY]);
    let page = window.live_page().expect("the pattern's page");
    let landed = page.cursor.and_then(|target| page.fields().find(|field| field.target == target));
    let label = landed.map(|field| field.label.as_str());
    assert_eq!(label, Some(MSG_TIME_SHORT_LABEL), "Up from the top row reaches the lowest field");
}

/// The lines of fields over a melodic pattern's drawing, top to bottom, each by its labels (3257, 3411).
const MELODIC_LINES: [&[&str]; 2] = [
    &[MSG_STEPS_SHORT_LABEL, MSG_STEP_SIZE_LABEL, MSG_KIND_LABEL, MSG_DIRECTION_SHORT_LABEL],
    &[MSG_TIME_SHORT_LABEL, MSG_SCALE_LABEL, MSG_ENTRY_SHORT_LABEL],
];
/// The lower line over a drum voice's or a kit's pattern's drawing, which leaves Scale out (3393).
const DRUM_LOWER_LINE: [&str; 2] = [MSG_TIME_SHORT_LABEL, MSG_ENTRY_SHORT_LABEL];
/// The most presses of Up a walk from a drawing's cursor to the fields over it takes.
const MOST_UPS: usize = 64;

/// The labels of each line of the header's fields over the drawing shown, top to bottom; none where the page's groups
/// are not one header.
fn field_lines(window: &UiWindow) -> Vec<Vec<String>> {
    let page = window.live_page().expect("the pattern's page");
    let [group] = page.groups.as_slice() else { return Vec::new() };
    if group.style != UiGroupStyle::Header {
        return Vec::new();
    }
    let labels =
        |line: Vec<UiFieldDescription>| line.into_iter().map(|field| field.label).collect();
    group.header_lines().into_iter().map(labels).collect()
}

/// A click on the field of a label on the page shown; false where it shows none.
fn click_field(reader: &mut UiDescriptionReader, label: &str) -> bool {
    let Some(id) = reader.field(label).and_then(|field| field.id().cloned()) else { return false };
    reader.click_place(&Focus::Field(id), UiClickCount::Single)
}

/// The picker one click on a field of choices opens closed by ESC, where one is open.
fn close_picker(reader: &mut UiDescriptionReader) {
    if !reader.subwindow_rows().is_empty() {
        reader.press(Key::Escape);
    }
}

/// The window on each tab a pattern is drawn on, by its kind, the cursor in the drawing: a melodic pattern's Roll and
/// Grid, a drum voice's pattern's Grid, and a kit pattern's Kit.
fn on_every_drawing() -> Vec<(TabName, UiWindow)> {
    let melodic = melodic_pattern(&wizard_song());
    let drum = drum_pattern(&wizard_song());
    let on = |name: &str, tab: TabName| {
        let mut window = on_pattern(name);
        down_into_drawing(&mut window, tab);
        (tab, window)
    };
    vec![
        on(&melodic, tabs::ROLL),
        on(&melodic, tabs::GRID),
        on(&drum, tabs::GRID),
        (tabs::KIT, on_kit()),
    ]
}

/// Over a melodic pattern's Roll and Grid its fields are in two lines, the lower directly under the upper: Steps, Step
/// size, Kind and Direction over Time, Scale and Entry; a drum voice's and a kit's pattern leave Scale out. The Roll
/// has two more in the lower line, Chords from under Direction and Compare with after it.
#[test]
fn over_each_drawing_stand_the_patterns_fields_in_two_lines_scale_left_out_on_drums() {
    for (tab, window) in on_every_drawing() {
        let lines = field_lines(&window);
        let is_drum = window.shown_pattern().is_some_and(|shown| {
            let pattern = window.session.document.setlist().pattern(&shown.name);
            pattern.is_some_and(|pattern| pattern.is_drum())
        });
        let lower: Vec<&str> =
            if is_drum { DRUM_LOWER_LINE.to_vec() } else { MELODIC_LINES[1].to_vec() };
        let mut expected = [MELODIC_LINES[0].to_vec(), lower];
        if tab == tabs::ROLL {
            expected[1].extend([MSG_CHORDS_FROM_LABEL, MSG_COMPARE_WITH_LABEL]);
        }
        let shown: Vec<Vec<&str>> =
            lines.iter().map(|labels| labels.iter().map(String::as_str).collect()).collect();
        assert_eq!(shown, expected, "the fields over {tab:?}");
    }
}

/// The fields over the drawings whose ENTER opens a list, the Roll's own two last.
const LISTED_FIELDS: [&str; 6] = [
    MSG_STEP_SIZE_LABEL,
    MSG_DIRECTION_SHORT_LABEL,
    MSG_TIME_SHORT_LABEL,
    MSG_ENTRY_SHORT_LABEL,
    MSG_CHORDS_FROM_LABEL,
    MSG_COMPARE_WITH_LABEL,
];

/// Over every drawing the fields whose ENTER opens a list are described as a field of choices, which the page draws with
/// its mark, and no other field is.
#[test]
fn over_each_drawing_every_field_that_opens_a_list_has_its_mark() {
    for (tab, window) in on_every_drawing() {
        let mut reader = UiDescriptionReader::of(window);
        let labels: Vec<String> = field_lines(reader.window()).into_iter().flatten().collect();
        for label in &labels {
            assert!(click_field(&mut reader, label), "{label} on {tab:?}");
            close_picker(&mut reader);
            reader.press(ENTER_KEY);
            let opens_list = !reader.subwindow_rows().is_empty();
            assert_eq!(opens_list, LISTED_FIELDS.contains(&label.as_str()), "{label} on {tab:?}");
            if reader.is_subwindow_open() {
                reader.press(Key::Escape);
            }
            let control = reader.field(label).map(|field| field.control.clone());
            let has_mark = matches!(control, Some(UiFieldControl::Choice { .. }));
            assert_eq!(has_mark, opens_list, "the mark of {label} on {tab:?}");
        }
    }
}

/// The cells a header's field shows: its label, its value and where a value from above comes from, a cell apart.
fn shown_cells(field: &UiFieldDescription) -> u32 {
    let source = field.source_text.as_ref().map_or(0, |source| VALUE_GAP_CELLS + cells(source));
    cells(&field.label) + cells(&field.value_text) + source
}

/// The widths of the columns of fields over a drawing, none of their fields wider than its column.
fn header_widths(reader: &UiDescriptionReader) -> Vec<u32> {
    let groups = reader.details().map(|details| details.groups.clone()).unwrap_or_default();
    let [group] = groups.as_slice() else { panic!("one header over a drawing") };
    let width = |column: &UiColumnDescription| {
        let width = column.measure.label_cells + column.measure.value_cells;
        let widest = column.fields.iter().map(shown_cells).max().unwrap_or(0);
        assert!(widest <= width, "{widest} cells of a field in a column of {width}");
        width
    };
    group.columns.iter().map(width).collect()
}

/// Over every drawing the columns of fields stay as wide as they are, and so every field where it is, whatever value a
/// person steps a field to, a line's last field too.
#[test]
fn over_each_drawing_the_fields_stay_in_place_as_their_values_change() {
    for (tab, window) in on_every_drawing() {
        let mut reader = UiDescriptionReader::of(window);
        let opened = header_widths(&reader);
        let fields = [MSG_STEP_SIZE_LABEL, MSG_TIME_SHORT_LABEL, MSG_ENTRY_SHORT_LABEL];
        for label in fields.into_iter().chain([MSG_DIRECTION_SHORT_LABEL]) {
            assert!(click_field(&mut reader, label), "{label} on {tab:?}");
            close_picker(&mut reader);
            for _ in 0..STEPPED_VALUES {
                reader.press(MORE_KEY);
                assert_eq!(header_widths(&reader), opened, "] on {label} over {tab:?}");
            }
        }
    }
}

/// On every drawing a click on each field over it puts the cursor on it, and the fields edit as on Details: `]` steps
/// Step size, Bksp gives Time back to the song's, ENTER on Steps asks the count of steps, and Kind keeps its kind.
#[test]
fn the_fields_over_each_drawing_take_a_click_and_edit_as_on_details() {
    for (tab, window) in on_every_drawing() {
        let mut reader = UiDescriptionReader::of(window);
        let labels: Vec<String> = field_lines(reader.window()).into_iter().flatten().collect();
        for label in &labels {
            assert!(click_field(&mut reader, label), "{label} on {tab:?}");
            close_picker(&mut reader);
            let name = reader.cursor_name();
            assert_eq!(name.as_deref(), Some(label.as_str()), "{label} clicked on {tab:?}");
        }
        let shown = |reader: &UiDescriptionReader| {
            let field = reader.field(MSG_STEP_SIZE_LABEL);
            field.map(|field| (field.value_text.clone(), field.source_text.clone()))
        };
        let before = shown(&reader);
        assert!(click_field(&mut reader, MSG_STEP_SIZE_LABEL));
        close_picker(&mut reader);
        reader.press(MORE_KEY);
        assert_ne!(shown(&reader), before, "] steps Step size on {tab:?}");
        assert!(click_field(&mut reader, MSG_TIME_SHORT_LABEL));
        close_picker(&mut reader);
        reader.press(MORE_KEY);
        let own = reader.field(MSG_TIME_SHORT_LABEL).and_then(|field| field.source_text.clone());
        assert_eq!(own, None, "] gives the pattern its own time on {tab:?}");
        reader.press(Key::Backspace);
        let source = reader.field(MSG_TIME_SHORT_LABEL).and_then(|field| field.source_text.clone());
        assert!(source.is_some(), "Bksp gives Time back to the song's on {tab:?}");
        let kind = reader.value(MSG_KIND_LABEL).map(str::to_string);
        assert!(click_field(&mut reader, MSG_KIND_LABEL));
        reader.press(MORE_KEY);
        assert_eq!(reader.value(MSG_KIND_LABEL).map(str::to_string), kind, "Kind on {tab:?}");
        assert!(click_field(&mut reader, MSG_STEPS_SHORT_LABEL));
        reader.press(ENTER_KEY);
        let is_asked = matches!(reader.subwindow(), Some(UiSubwindowDescription::Open { .. }));
        assert!(is_asked, "ENTER on Steps asks the count on {tab:?}");
        reader.press(Key::Escape);
    }
}

/// On every drawing Up from the drawing's top reaches the lowest field over it, Time, and Down from there goes back
/// into the drawing.
#[test]
fn up_from_each_drawings_top_reaches_its_fields_and_down_goes_back() {
    for (tab, window) in on_every_drawing() {
        let mut reader = UiDescriptionReader::of(window);
        for _ in 0..MOST_UPS {
            if matches!(reader.cursor(), Some(Focus::Field(_))) {
                break;
            }
            reader.press(UP_KEY);
        }
        assert_eq!(reader.cursor_name().as_deref(), Some(MSG_TIME_SHORT_LABEL), "Up on {tab:?}");
        reader.press(DOWN_KEY);
        assert_eq!(reader.cursor(), Some(Focus::GridCell), "Down from Time on {tab:?}");
    }
}

/// Down through every row of every section: on each row, its kind's key leaves the set as the session's edit of that
/// row with that key's act does, as one undo step; every kind of row a melodic pattern shows is met.
#[test]
fn every_row_of_the_steps_takes_its_kinds_key_as_the_session_makes_it() {
    let (mut window, name) = on_grid();
    open_every_section(&mut window);
    let mut kinds = Vec::new();
    for _ in 0..MOST_ROWS {
        let (row, step) = cursor_row(&window);
        if let RowName::Row(row) = row {
            let kind = RowKind::of(row);
            let (key, act) = key_of(kind);
            let before = set(&window);
            let document = &window.session.document;
            let shown =
                shown_pattern(document, window.session.navigation.trail().top()).expect("a page");
            let edit = shown
                .page(document)
                .rows()
                .edit(RowCell { row, step }, &RowInput { act, character: None, typed: "" });
            let write = StepWrite { name: name.clone(), step, rows: edit.rows };
            let expected = operated(&window, &WRITE_STEP, Target::Step(write));
            press(&mut window, &[key]);
            assert_eq!(set(&window), expected, "{key:?} on {row}");
            if set(&window) != before {
                window.session.step_history(HistoryDirection::Undo);
                assert_eq!(set(&window), before, "{key:?} on {row} is one undo step");
            }
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        let was = cursor_row(&window);
        press(&mut window, &[DOWN_KEY]);
        if cursor_row(&window) == was {
            break;
        }
    }
    for kind in [
        RowKind::Degree,
        RowKind::Octave,
        RowKind::Cycle,
        RowKind::Toggle,
        RowKind::Chord(ChordList::Quality),
        RowKind::Gate,
        RowKind::Number,
        RowKind::Statement,
    ] {
        assert!(kinds.contains(&kind), "the walk met no {kind:?} row");
    }
}

/// On a number's row, digits typed in turn make one number, one undo step; ENTER asks the number in a box, and the
/// number answered is written.
#[test]
fn a_number_is_typed_digit_by_digit_or_answered_in_its_box() {
    let (mut window, name) = on_grid();
    open_every_section(&mut window);
    for _ in 0..MOST_ROWS {
        if cursor_row(&window).0 == RowName::Row(PatternRowWords::VELOCITY) {
            break;
        }
        press(&mut window, &[DOWN_KEY]);
    }
    let (row, step) = cursor_row(&window);
    assert_eq!(row, RowName::Row(PatternRowWords::VELOCITY), "the walk reaches Velocity");
    let before = set(&window);
    press(&mut window, &TYPED_DIGITS);
    assert_eq!(whole_at(&window, &name, PatternRowWords::VELOCITY, step), Some(TYPED));
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(set(&window), before, "the number's digits are one undo step");
    press(&mut window, &[ENTER_KEY]);
    type_and_answer(&mut window, &ANSWERED.to_string());
    assert_eq!(whole_at(&window, &name, PatternRowWords::VELOCITY, step), Some(ANSWERED));
}

/// OK in the box of a row of numbers and in the picker of a row that the pattern does not use, on what each opened on,
/// leaves the set as it was, so that the next undo takes back the edit made before.
#[test]
fn ok_with_nothing_changed_in_a_rows_box_or_picker_leaves_the_last_edit_to_undo() {
    let (mut window, _) = on_grid();
    open_every_section(&mut window);
    press(&mut window, &[Key::Backspace]);
    let before = set(&window);
    press(&mut window, &[FIRST_DEGREE]);
    let edited = set(&window);
    assert_ne!(edited, before, "a note is put");
    let rows: &[(&str, &[Key])] = &[
        (PatternRowWords::VELOCITY, &[ENTER_KEY]),
        (PatternRowWords::MUTE_C1, &[ENTER_KEY, DOWN_KEY, UP_KEY]),
    ];
    for &(row, keys) in rows {
        walk_to(&mut window, row);
        press(&mut window, keys);
        assert!(window.session.prompt().is_some(), "{row} is asked");
        press(&mut window, &[ENTER_KEY]);
        assert!(window.session.prompt().is_none(), "{row} is answered");
        assert_eq!(set(&window), edited, "{row}");
    }
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(set(&window), before, "one undo takes back the note");
}

/// A number typed over one it begins with, 100 over 10, passes through the number that was there; it is one undo step of
/// its own, and leaves the step before it.
#[test]
fn a_number_typed_over_one_it_begins_with_leaves_the_undo_step_before_it() {
    let (first_number, over_it) = (10, 100);
    let type_number = |window: &mut UiWindow, number: i64| {
        let digits: Vec<Key> = number.to_string().chars().map(Key::Character).collect();
        press(window, &digits);
    };
    let (mut window, name) = on_grid();
    let step = to_a_notes_velocity(&mut window);
    let velocity = |window: &UiWindow| whole_at(window, &name, PatternRowWords::VELOCITY, step);
    type_number(&mut window, first_number);
    press(&mut window, &[UP_KEY, DOWN_KEY]);
    type_number(&mut window, over_it);
    assert_eq!(velocity(&window), Some(over_it));
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(velocity(&window), Some(first_number), "one undo takes back the last number alone");
}

/// A chord changed in the Chord dialog, changed back and changed again is one undo step of its own, and leaves the step
/// before it.
#[test]
fn a_chord_changed_back_and_again_in_its_dialog_leaves_the_undo_step_before_it() {
    let (mut window, _) = on_grid();
    open_every_section(&mut window);
    press(&mut window, &[FIRST_DEGREE]);
    walk_to(&mut window, PatternRowWords::CHORD);
    let before = set(&window);
    press(&mut window, &[ENTER_KEY, DOWN_KEY, ENTER_KEY]);
    let chosen = set(&window);
    assert_ne!(chosen, before, "a chord is chosen");
    press(&mut window, &[ENTER_KEY, DOWN_KEY, UP_KEY, DOWN_KEY]);
    assert!(matches!(window.session.dialog(), Some(OpenDialog::Chord(_))), "the dialog is open");
    press(&mut window, &[ENTER_KEY]);
    assert_ne!(set(&window), chosen, "another chord is chosen");
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(set(&window), chosen, "one undo takes back the second chord alone");
}

/// Down pressed until the cursor is on a row of the steps.
pub(super) fn walk_to(window: &mut UiWindow, row: &'static str) {
    for _ in 0..MOST_ROWS {
        if cursor_row(window).0 == RowName::Row(row) {
            return;
        }
        press(window, &[DOWN_KEY]);
    }
    panic!("the walk reaches no {row}");
}

/// A number answered in a row's box past either end of the row's range takes that end, with no refusal: a step on
/// out from it changes nothing more.
#[test]
fn a_number_answered_past_either_end_of_its_row_takes_that_end() {
    let (mut window, name) = on_grid();
    open_every_section(&mut window);
    for _ in 0..MOST_ROWS {
        if cursor_row(&window).0 == RowName::Row(PatternRowWords::VELOCITY) {
            break;
        }
        press(&mut window, &[DOWN_KEY]);
    }
    let (_, step) = cursor_row(&window);
    for (past, outward) in [(FAR_PAST, MORE_KEY), (-FAR_PAST, LESS_KEY)] {
        press(&mut window, &[ENTER_KEY]);
        type_and_answer(&mut window, &past.to_string());
        assert!(!window.session.status().is_refusal, "{past} shows no refusal");
        let taken = whole_at(&window, &name, PatternRowWords::VELOCITY, step);
        assert!(taken.is_some_and(|taken| taken != past), "{past} is held to the row: {taken:?}");
        press(&mut window, &[outward]);
        let stepped = whole_at(&window, &name, PatternRowWords::VELOCITY, step);
        assert_eq!(stepped, taken, "{past} took the end of the row's range");
    }
}

/// The cells the Grid draws inherited, in its pinned rows and in every section, each a step showing the velocity its
/// track or song gives.
fn inherited_cells(window: &UiWindow) -> Vec<String> {
    let page = window.live_page().expect("the pattern's page");
    let grids = page.grid.iter().chain(page.sections.iter().map(|section| &section.grid));
    grids
        .flat_map(|grid| {
            grid.drawing.runs_of(Role::Inherited).map(|span| {
                let line: Vec<char> = grid.drawing.lines[span.line as usize].chars().collect();
                let (from, to) = (span.column as usize, (span.column + span.width) as usize);
                line[from..to].iter().collect::<String>().trim().to_string()
            })
        })
        .collect()
}

/// The cursor put on the Velocity row of the first step from the cursor's that plays a note, every section open; that
/// step.
fn to_a_notes_velocity(window: &mut UiWindow) -> usize {
    open_every_section(window);
    for _ in 0..MOST_ROWS {
        if cursor_row(window).0 == RowName::Row(PatternRowWords::VELOCITY) {
            break;
        }
        press(window, &[DOWN_KEY]);
    }
    let is_note = |window: &UiWindow| {
        let document = &window.session.document;
        let shown =
            shown_pattern(document, window.session.navigation.trail().top()).expect("a page");
        shown.page(document).rows().is_note(cursor_row(window).1)
    };
    while !is_note(window) {
        press(window, &[RIGHT_KEY]);
    }
    let (row, step) = cursor_row(window);
    assert_eq!(row, RowName::Row(PatternRowWords::VELOCITY), "the walk reaches a note's Velocity");
    step
}

/// `]` on a blank velocity steps up from the velocity the step plays at, the song's Default velocity on a page opened
/// from no track (1960).
#[test]
fn stepping_a_blank_velocity_starts_from_the_default_velocity() {
    let (mut window, name) = on_grid();
    let step = to_a_notes_velocity(&mut window);
    press(&mut window, &[Key::Backspace, MORE_KEY]);
    let song = window.session.document.song();
    let expected = song.get(&DEFAULT_VELOCITY) + 1;
    assert_eq!(whole_at(&window, &name, PatternRowWords::VELOCITY, step), Some(expected));
}

/// Bksp on a note's velocity blanks it, and the Grid then shows the step's cell as "?" in the inherited ink, the step
/// playing its track's Default velocity, else the song's.
#[test]
fn bksp_on_a_velocity_blanks_it_and_the_grid_shows_it_inherited() {
    let (mut window, name) = on_grid();
    let step = to_a_notes_velocity(&mut window);
    press(&mut window, &TYPED_DIGITS);
    press(&mut window, &[UP_KEY]);
    let typed = inherited_cells(&window);
    press(&mut window, &[DOWN_KEY, Key::Backspace]);
    assert_eq!(whole_at(&window, &name, PatternRowWords::VELOCITY, step), None, "Bksp blanks it");
    press(&mut window, &[UP_KEY]);
    let blanked = inherited_cells(&window);
    assert_eq!(blanked.len(), typed.len() + 1, "the blanked step's cell is drawn inherited");
    assert!(blanked.iter().all(|cell| cell == marks::MSG_INHERITED_CELL), "{blanked:?}");
}

/// I puts a step in before the cursor's, and D takes the cursor's step out.
#[test]
fn insert_step_and_remove_step_change_the_patterns_count_of_steps() {
    let (mut window, name) = on_grid();
    let count = |window: &UiWindow| {
        window.session.document.setlist().pattern(&name).map(|pattern| pattern.step_count())
    };
    let steps = count(&window).expect("the pattern");
    press(&mut window, &[INSERT_STEP_KEY]);
    assert_eq!(count(&window), Some(steps + 1), "Insert step");
    press(&mut window, &[REMOVE_STEP_KEY]);
    assert_eq!(count(&window), Some(steps), "Remove step");
}

/// A click on a section's heading opens or closes it with the cursor on the heading, so that Backspace then clears no
/// step of the row the cursor was on before, and Down goes to the row right under the heading.
#[test]
fn a_click_on_a_sections_heading_puts_the_cursor_on_it_so_that_no_step_elsewhere_takes_the_next_key(
) {
    let (window, _) = on_grid();
    let mut reader = UiDescriptionReader::of(window);
    let heading = Focus::Section(RowSection::Timing);
    for _ in 0..CLICKS_TO_OPEN_AGAIN {
        assert!(reader.press_place(&heading), "the Timing heading takes a press");
    }
    let before = set(reader.window());
    reader.press(Key::Backspace);
    assert_eq!(set(reader.window()), before, "Backspace on a heading clears nothing");
    let (row, step) = cursor_row(reader.window());
    assert_eq!(row, RowName::Section(RowSection::Timing.word()));
    reader.press(DOWN_KEY);
    let under = reader.window().shown_pattern().expect("the pattern's page");
    let rows = under.page(&reader.window().session.document).rows().reachable_rows();
    let at = rows.iter().position(|shown| *shown == row).expect("the heading");
    assert_eq!(cursor_row(reader.window()), (rows[at + 1].clone(), step));
}

/// L starts listening to the pattern and, while it plays, L stops it; Space meanwhile does only what it does on the
/// cell, here putting a note on a rest's Degree, and the listening goes on (2561, 2568 A).
#[test]
fn l_starts_and_stops_listening_and_space_puts_a_note_meanwhile() {
    let (mut window, _) = on_grid();
    let is_rest = |window: &UiWindow| {
        let document = &window.session.document;
        let shown = shown_pattern(document, window.session.navigation.trail().top());
        let shown = shown.expect("a pattern's page");
        !shown.page(document).rows().is_note(cursor_row(window).1)
    };
    while !is_rest(&window) {
        press(&mut window, &[RIGHT_KEY]);
    }
    press(&mut window, &[LISTEN_KEY]);
    assert!(window.is_playing(), "L starts listening");
    let before = set(&window);
    press(&mut window, &[SPACE_KEY]);
    assert_ne!(set(&window), before, "Space puts a note on the rest");
    assert!(!is_rest(&window), "a note now");
    assert!(window.is_playing(), "Space does not stop the listening");
    press(&mut window, &[LISTEN_KEY]);
    assert!(!window.is_playing(), "L stops it");
}

/// While the pattern's Listen plays it, the Grid and the Roll draw just as they do silent, nothing lighting the step
/// playing, and only the play head shows where play stands, across the steps on screen (the user, 2026-12-17).
#[test]
fn only_the_play_head_shows_the_step_playing_on_the_grid_and_the_roll() {
    let (mut window, _) = on_grid();
    let clock = TestClock::default();
    window.session.playback.use_test_clock(&clock);
    let silent = [tabs::GRID, tabs::ROLL].map(|tab| {
        window.session.navigation.trail_mut().top_mut().show_tab(Some(tab));
        window.live_page().and_then(|page| page.grid)
    });
    window.perform(choose(Command::Listen));
    for _ in 0..WAIT_STEPS {
        if window.lights().play_head.is_some() {
            break;
        }
        clock.advance(WAIT_STEP);
        window.tick();
    }
    for (tab, silent) in [tabs::GRID, tabs::ROLL].into_iter().zip(silent) {
        window.session.navigation.trail_mut().top_mut().show_tab(Some(tab));
        let _ = window.description();
        let drawn = window.live_page().and_then(|page| page.grid);
        assert_eq!(drawn, silent, "{tab:?}: nothing lights the step playing");
        let span =
            drawn.and_then(|grid| grid.drawing.play_head).expect("where the play head stands");
        let dot = window.lights().play_head.expect("the play head while the pattern plays");
        let first = span.dot(span.first_step, 0.0).expect("the first step on screen");
        let steps = f64::from(span.last_step - span.first_step);
        let shown = f64::from(span.last_step - span.first_step);
        let step_width = f64::from(span.width) / shown;
        assert!((first..=first + steps * step_width).contains(&dot), "{tab:?}");
    }
    window.perform(choose(Command::Stop));
    assert_eq!(window.lights().play_head, None, "Stop takes the play head away");
}

/// How many times the jumping play head is read, a frame's time apart, about eight steps of the pattern's Listen.
const FRAMES_READ: usize = 100;
/// Two readings one after the other.
const READINGS_SIDE_BY_SIDE: usize = 2;

/// A pattern in Brownian, which chooses each next step as it plays: while its Listen plays, the play head stands on
/// the step playing, wherever the walk jumps, and sweeps forward across each step as it plays (the user, 2026-12-17).
#[test]
fn the_play_head_follows_a_jumping_direction_step_by_step() {
    let (mut window, name) = on_grid();
    let clock = TestClock::default();
    window.session.playback.use_test_clock(&clock);
    window.session.playback.seed_plays(TEST_SEED);
    window.session.document.change_set(|setlist| {
        let pattern = setlist.pattern_mut(&name).expect("the pattern");
        pattern.set(&DIRECTION, Some(StepDirection::Brownian)).expect("a direction it takes");
    });
    window.perform(choose(Command::Listen));
    let mut read = Vec::new();
    for _ in 0..FRAMES_READ {
        window.tick();
        let span =
            window.live_page().and_then(|page| page.grid).and_then(|grid| grid.drawing.play_head);
        let shown = window.lights().play_head;
        let place = window.session.playback.playing_place(&name);
        if let Some((span, place)) = span.zip(place) {
            let on_screen =
                u32::try_from(place.step).ok().and_then(|step| span.dot(step, place.across()));
            assert_eq!(shown, on_screen, "the play head on the step playing");
            read.push(place);
        }
        clock.advance(WAIT_STEP);
    }
    window.perform(choose(Command::Stop));
    assert!(!read.is_empty(), "a play head while the pattern plays in Brownian");
    let steps: std::collections::BTreeSet<usize> = read.iter().map(|place| place.step).collect();
    assert!(steps.len() > 1, "it lands on the steps the walk plays: {steps:?}");
    assert!(
        read.iter().all(|place| !place.is_backward),
        "a jumping direction plays each step forward"
    );
    let sweeps = read
        .windows(READINGS_SIDE_BY_SIDE)
        .any(|pair| pair[0].step == pair[1].step && pair[1].through > pair[0].through);
    assert!(sweeps, "it moves across a step as the step plays");
}

/// A click on a cell of an open section of the steps, on every row of every section, puts the steps' cursor on that
/// cell, drawn where it was clicked, and the row's kind's key then edits it; every kind of row a melodic pattern shows
/// is reached by a click.
#[test]
fn a_click_on_a_cell_of_every_row_puts_the_cursor_there_to_edit() {
    let (mut window, _) = on_grid();
    open_every_section(&mut window);
    let sections = window.live_page().expect("the pattern's page").sections;
    let mut kinds = Vec::new();
    for section in sections.iter().filter(|section| section.is_open) {
        for (line, text) in (0..).zip(&section.grid.drawing.lines) {
            kinds.extend(click_and_edit(&mut window, section, line, text));
        }
    }
    let shown = [RowKind::Cycle, RowKind::Toggle, RowKind::Gate, RowKind::Number];
    for kind in shown {
        assert!(kinds.contains(&kind), "no {kind:?} row was clicked and edited: {kinds:?}");
    }
}

/// A click along a line of a section's drawing, character by character, until one puts the steps' cursor on a cell,
/// which must be drawn where it was clicked; then the row's kind's key, undone: the kind where the key edited the cell.
fn click_and_edit(
    window: &mut UiWindow,
    section: &UiPageSection,
    line: u32,
    text: &str,
) -> Option<RowKind> {
    let target = section.grid.target?;
    let clicked = (0..).zip(text.chars()).find_map(|(column, _)| {
        let before = cursor_row(window);
        let press =
            UiPointerPress { cell: Some(UiGridCell::new(line, column)), ..press_of(target) };
        window.perform(UiUserInput::Pointer(press));
        let is_moved =
            cursor_row(window) != before || is_cursor_at(window, &section.title, line, column);
        is_moved.then_some(column)
    })?;
    let (RowName::Row(row), _) = cursor_row(window) else { return None };
    if window.has_subwindow() {
        // A row of choices' click opens its picker under the cell (3373 B), which ESC closes before the key.
        press(window, &[Key::Escape]);
    }
    assert!(
        is_cursor_at(window, &section.title, line, clicked),
        "{row}'s cursor is drawn where clicked"
    );
    let before = set(window);
    let kind = RowKind::of(row);
    press(window, &[key_of(kind).0]);
    let is_edited = set(window) != before;
    if is_edited {
        window.session.step_history(HistoryDirection::Undo);
    }
    is_edited.then_some(kind)
}

/// A press of the main button on a target, on no character.
fn press_of(target: UiTargetId) -> UiPointerPress {
    UiPointerPress {
        target,
        button: UiPointerButton::Main,
        clicks: UiClickCount::Single,
        cell: None,
    }
}

/// Whether the steps' cursor is drawn in a section at a line and column.
fn is_cursor_at(window: &UiWindow, title: &str, line: u32, column: u32) -> bool {
    let page = window.live_page().expect("the pattern's page");
    let section = page.sections.iter().find(|section| section.title == title);
    let across = column * DOTS_ACROSS + DOTS_ACROSS / 2;
    section.is_some_and(|section| {
        let outlines = box_areas(&section.grid.drawing, Role::Cursor);
        let is_over = |area: &DotArea| (area.left..area.left + area.width).contains(&across);
        cursor_line(&section.grid.drawing) == Some(line) && outlines.iter().any(is_over)
    })
}

/// A drum pattern of the wizard's song.
fn drum_pattern(document: &Document) -> String {
    let song = document.song();
    let drums =
        song.shown_tracks().into_iter().find(|track| track.is_drum()).map(|track| track.id());
    let names = patterns_for_track(document.scope(), drums.expect("the wizard's song has drums"));
    names.into_iter().next().expect("the drum track plays a pattern")
}

/// On a drum pattern's Degree row every note's letter types its note, alone and with Shift, C and D among them, each
/// written to the step, though D takes a step out on the rows under it; every mode's Control key shows its mode and
/// leaves the pattern's page shown, and Ctrl+A goes back to Arrange.
#[test]
fn on_the_degree_row_letters_type_notes_and_the_control_keys_choose_modes_and_arrange() {
    let name = drum_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    down_into_drawing(&mut window, tabs::GRID);
    let (row, step) = cursor_row(&window);
    assert_eq!(row, RowName::Row(PatternRowWords::DEGREE), "the cursor starts on the Degree row");
    let degree = |window: &UiWindow| {
        let pattern = window.session.document.setlist().pattern(&name);
        pattern.and_then(|pattern| pattern.row(PatternRowWords::DEGREE)?.get(step).cloned())
    };
    let steps = |window: &UiWindow| {
        let pattern = window.session.document.setlist().pattern(&name);
        pattern.map(|pattern| pattern.step_count())
    };
    let (mode, step_count) = (window.shown_mode(), steps(&window));
    for letter in NOTE_LETTERS.chars() {
        for typed in [letter.to_ascii_lowercase(), letter] {
            press(&mut window, &[Key::Backspace]);
            let modifiers =
                UiModifiers { shift: typed.is_ascii_uppercase(), ..UiModifiers::default() };
            let key = typed.to_string();
            window.perform(UiUserInput::Key(UiKeyStroke { key, modifiers, is_held: false }));
            let written = degree(&window).and_then(|data| data.as_str().map(str::to_string));
            assert_eq!(written, Some(letter.to_string()), "{typed} types its note");
            assert_eq!(window.shown_mode(), mode, "{typed} chooses no mode");
            assert_eq!(steps(&window), step_count, "{typed} takes no step out");
        }
    }
    let page = window.page_address().clone();
    for (pressed, mode) in MODE_KEYS.iter().zip(SidebarMode::ALL) {
        press(&mut window, &[*pressed]);
        assert_eq!(window.shown_mode(), mode, "{pressed:?}");
        assert_eq!(*window.page_address(), page, "{pressed:?} leaves the pattern's page shown");
    }
    press(&mut window, &[ARRANGE_KEY]);
    assert_eq!(*window.page_address(), PageAddress::Arrange, "Ctrl+A goes back to Arrange");
}

/// On a drum's Note row Remove step's button takes the step out, though D types its note there; on a melodic pattern's
/// Degree row, which takes no letters, D itself takes the step out.
#[test]
fn remove_steps_button_acts_on_a_drums_notes_and_d_on_a_melodic_patterns_degrees() {
    let song = wizard_song();
    for name in [drum_pattern(&song), melodic_pattern(&song)] {
        let mut window = on_pattern(&name);
        down_into_drawing(&mut window, tabs::GRID);
        let steps = |window: &UiWindow| {
            let pattern = window.session.document.setlist().pattern(&name);
            pattern.map(|pattern| pattern.step_count())
        };
        let before = steps(&window).expect("the pattern");
        if window.is_on_drum_notes() {
            window.perform(choose(Command::RemoveStep));
        } else {
            press(&mut window, &[REMOVE_STEP_KEY]);
        }
        assert_eq!(steps(&window), Some(before - 1), "{name}");
    }
}

#[test]
fn enter_on_the_chord_row_opens_the_chord_dialog() {
    let (mut window, _) = on_grid();
    open_every_section(&mut window);
    for _ in 0..MOST_ROWS {
        if cursor_row(&window).0 == RowName::Row(PatternRowWords::CHORD) {
            break;
        }
        press(&mut window, &[DOWN_KEY]);
    }
    press(&mut window, &[ENTER_KEY]);
    assert!(
        matches!(window.session.dialog(), Some(OpenDialog::Chord(_))),
        "ENTER on the Chord row opens the Chord dialog"
    );
}

/// On a chord's step, a digit typed on the Inversion row chooses that inversion and 0 none, each one undo step; a
/// digit past the last inversion writes nothing (3221 A).
#[test]
fn a_digit_typed_on_the_inversion_row_chooses_that_inversion_and_0_none() {
    const SECOND: Key = Key::Character('2');
    const NONE: Key = Key::Character('0');
    const PAST_LAST: char = '9';
    let second_inversion = 2;
    let (mut window, name) = on_grid();
    open_every_section(&mut window);
    assert_eq!(cursor_row(&window).0, RowName::Row(PatternRowWords::DEGREE), "Degree is first");
    press(&mut window, &[FIRST_DEGREE]);
    walk_to(&mut window, PatternRowWords::CHORD);
    press(&mut window, &[MORE_KEY]);
    walk_to(&mut window, PatternRowWords::INVERSION);
    let step = cursor_row(&window).1;
    let inversion = |window: &UiWindow| whole_at(window, &name, PatternRowWords::INVERSION, step);
    press(&mut window, &[SECOND]);
    assert_eq!(inversion(&window), Some(second_inversion));
    let before = set(&window);
    press(&mut window, &[Key::Character(PAST_LAST)]);
    assert_eq!(set(&window), before, "{PAST_LAST} is past the last inversion");
    press(&mut window, &[NONE]);
    assert_eq!(inversion(&window), None, "0 is no inversion");
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(inversion(&window), Some(second_inversion), "the digit is one undo step");
}
