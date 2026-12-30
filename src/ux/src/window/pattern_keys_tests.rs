// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's steps edited by keys on its Roll and Kit tabs, on the wizard's song: the cursor put in the drawing and
//! moved, every row of a box under the notes taking its kind's key as the session's own edit in one undo step, a number
//! typed digit by digit and asked in a box, a step put in and taken out, the play head on the step playing, and C
//! opening the window of a chord.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures::wizard_song;
use llamatron_document::Document;
use llamatron_drawing::drawn::{DotArea, Role, RoleRun, DOTS_ACROSS};
use llamatron_engine::realizer::TEST_SEED;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::Target;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::choices::step_order::StepOrder;
use llamatron_model::objects::ids::ClipId;
use llamatron_model::objects::pattern::playing_clips::PlayingClips;
use llamatron_model::objects::pattern::rows::RowKind;
use llamatron_model::objects::pattern::step_rows::{StepWrite, WRITE_STEP};
use llamatron_model::objects::pattern::STEP_ORDER;
use llamatron_model::objects::song::clip_patterns::patterns_for_track;
use llamatron_model::objects::song::DEFAULT_VELOCITY;
use llamatron_model::pages::pattern_rows::box_lines::BoxLine;
use llamatron_model::pages::pattern_rows::edits::{RowAct, RowCell, RowInput};
use llamatron_model::pages::row_sections::RowSection;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::history::HistoryDirection;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::FieldId;
use llamatron_session::pattern_page::CursorGrid;
use llamatron_strings::labels::{
    PageName, MSG_KIND_LABEL, MSG_STEPS_SHORT_LABEL, MSG_STEP_SIZE_LABEL, MSG_TIME_SHORT_LABEL,
};
use llamatron_strings::marks;

use super::pattern_edits_tests::{
    down_into_drawing, melodic_pattern, on_pattern, operated, press, set,
};
use super::tests::{choose, ARRANGE_KEY, MODE_KEYS, WAIT_STEP, WAIT_STEPS};
use super::*;
use crate::description::details::{UiFieldDescription, UiGroupStyle};
use crate::description::drawing::UiDrawing;
use crate::description::subwindow::UiSubwindowDescription;
use crate::testing::{box_areas, cursor_line, UiDescriptionReader};
use crate::window::input::{
    UiClickCount, UiGridCell, UiPointerButton, UiPointerPress, UiUserInput,
};
use crate::window::kit_keys_tests::on_kit;
use crate::window::tests::type_and_answer;

/// The keys this file presses, each by what it does here.
const INSERT_STEP_KEY: Key = Key::Character('i');
const REMOVE_STEP_KEY: Key = Key::Character('d');
const CHORD_KEY: Key = Key::Character('c');
const LISTEN_KEY: Key = Key::Character('l');
const DOWN_KEY: Key = Key::Down;
const UP_KEY: Key = Key::Up;
const RIGHT_KEY: Key = Key::Right;
const ENTER_KEY: Key = Key::Enter;
const SPACE_KEY: Key = Key::Space;
const MORE_KEY: Key = Key::Character(']');
const LESS_KEY: Key = Key::Character('[');
/// A number far past the end of any row's range either way.
const FAR_PAST: i64 = 1_000_000;
/// A number typed into a row, digit by digit, and its digits.
const TYPED: i64 = 12;
const TYPED_DIGITS: [Key; 2] = [Key::Character('1'), Key::Character('2')];
/// A number answered in a row's box.
const ANSWERED: i64 = 64;

/// The window on a melodic pattern's Roll, a section's box open under the notes and the cursor on the button that opened
/// it.
fn on_box_button(section: RowSection) -> (UiWindow, String) {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    down_into_drawing(&mut window, tabs::ROLL);
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::BoxButton(section));
    press(&mut window, &[SPACE_KEY]);
    (window, name)
}

/// The window on a melodic pattern's Roll, the cursor in a section's box under the notes, on its lowest row and on a step
/// with a note.
pub(super) fn in_box(section: RowSection) -> (UiWindow, String) {
    let (mut window, name) = on_box_button(section);
    press(&mut window, &[UP_KEY]);
    (window, name)
}

/// The row of the box under the notes that the cursor is on, none where it is in the notes, and its step.
pub(super) fn cursor_row(window: &UiWindow) -> (Option<&'static str>, usize) {
    let shown = window.shown_pattern().expect("a pattern's page");
    let page = shown.page(&window.session.document);
    let line = match page.cursor_grid() {
        CursorGrid::Box(section) => page.rows().box_line_at(section, page.view.row()),
        CursorGrid::Roll | CursorGrid::Kit => None,
    };
    let row = line.and_then(|line| match line {
        BoxLine::Steps(row) => Some(row),
        BoxLine::Clip(_) => None,
    });
    (row, page.cursor_step())
}

/// Up pressed until the cursor is on a row of the box it is in.
fn climb_to(window: &mut UiWindow, row: &'static str) {
    while cursor_row(window).0 != Some(row) {
        assert!(cursor_row(window).0.is_some(), "the box has the row {row}");
        press(window, &[UP_KEY]);
    }
}

/// The window with the cursor on the Velocity row of a step with a note, the pattern's name, and the step.
fn on_velocity() -> (UiWindow, String, usize) {
    let (mut window, name) = in_box(RowSection::Velocity);
    climb_to(&mut window, PatternRowWords::VELOCITY);
    let step = cursor_row(&window).1;
    (window, name, step)
}

/// The key a walk presses on a row of a kind, and the act the session makes of that key there.
fn key_of(kind: RowKind) -> (Key, RowAct) {
    match kind {
        RowKind::Toggle | RowKind::KeyswitchSlot => (SPACE_KEY, RowAct::Toggle),
        _ => (MORE_KEY, RowAct::More),
    }
}

/// The value a step's row has, as a whole number.
fn whole_at(window: &UiWindow, name: &str, row: &str, step: usize) -> Option<i64> {
    let pattern = window.session.document.setlist().pattern(name)?;
    pattern.row(row)?.get(step)?.as_i64()
}

/// Down from the Roll's tab reaches the pattern's fields over the notes, Steps first; Down from their lower row puts
/// the cursor in the notes, where Right moves it along the steps.
#[test]
fn down_from_the_roll_tab_reaches_the_fields_then_the_notes() {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    let roll = tabs::ROLL;
    window.session.navigation.trail_mut().top_mut().show_tab(Some(roll));
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::Tab(roll));
    press(&mut window, &[DOWN_KEY]);
    let cursor = window.session.navigation.trail().top().cursor.clone();
    assert_eq!(cursor, Some(Focus::Field(FieldId::Size)), "Down from the tab reaches Steps");
    down_into_drawing(&mut window, roll);
    assert_eq!(window.session.navigation.trail().top().cursor, Some(Focus::GridCell));
    let page = window.live_page().expect("the pattern's page");
    let drawn = page.grid.as_ref().expect("the notes' drawing");
    assert!(drawn.drawing.has_cursor(), "the drawing's cursor is drawn");
    assert_eq!(page.cursor, drawn.target, "the page's cursor is in the drawing");
    let (_, step) = cursor_row(&window);
    press(&mut window, &[RIGHT_KEY]);
    assert_eq!(cursor_row(&window).1, step + 1, "Right moves along the steps");
}

/// The most presses of Up a walk from a drawing's cursor to the fields over it takes: more than the MIDI notes.
const MOST_UPS: usize = 150;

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

/// The window on each kind of drawing of a pattern, by what a person calls it, the cursor in the drawing.
fn on_every_drawing() -> Vec<(&'static str, UiWindow)> {
    let on_roll = |name: &str| {
        let mut window = on_pattern(name);
        down_into_drawing(&mut window, tabs::ROLL);
        window
    };
    vec![
        ("a melodic pattern's Roll", on_roll(&melodic_pattern(&wizard_song()))),
        ("a drum voice's Roll", on_roll(&drum_pattern(&wizard_song()))),
        ("the Kit", on_kit()),
    ]
}

/// On every drawing a click on each field over it puts the cursor on it, and the fields edit as on Details: `]` steps
/// Step size, Bksp gives Time back to the song's, ENTER on Steps asks the count of steps, and Kind does not change.
#[test]
fn the_fields_over_each_drawing_take_a_click_and_edit_as_on_details() {
    for (drawing, window) in on_every_drawing() {
        let mut reader = UiDescriptionReader::of(window);
        let labels: Vec<String> = field_lines(reader.window()).into_iter().flatten().collect();
        for label in &labels {
            assert!(click_field(&mut reader, label), "{label} on {drawing}");
            close_picker(&mut reader);
            let name = reader.cursor_name();
            assert_eq!(name.as_deref(), Some(label.as_str()), "{label} clicked on {drawing}");
        }
        let shown = |reader: &UiDescriptionReader| {
            let field = reader.field(MSG_STEP_SIZE_LABEL);
            field.map(|field| (field.value_text.clone(), field.source_text.clone()))
        };
        let before = shown(&reader);
        assert!(click_field(&mut reader, MSG_STEP_SIZE_LABEL));
        close_picker(&mut reader);
        reader.press(MORE_KEY);
        assert_ne!(shown(&reader), before, "] steps Step size on {drawing}");
        assert!(click_field(&mut reader, MSG_TIME_SHORT_LABEL));
        close_picker(&mut reader);
        reader.press(MORE_KEY);
        let own = reader.field(MSG_TIME_SHORT_LABEL).and_then(|field| field.source_text.clone());
        assert_eq!(own, None, "] gives the pattern its own time on {drawing}");
        reader.press(Key::Backspace);
        let source = reader.field(MSG_TIME_SHORT_LABEL).and_then(|field| field.source_text.clone());
        assert!(source.is_some(), "Bksp gives Time back to the song's on {drawing}");
        let kind = reader.value(MSG_KIND_LABEL).map(str::to_string);
        assert!(click_field(&mut reader, MSG_KIND_LABEL));
        reader.press(MORE_KEY);
        assert_eq!(reader.value(MSG_KIND_LABEL).map(str::to_string), kind, "Kind on {drawing}");
        assert!(click_field(&mut reader, MSG_STEPS_SHORT_LABEL));
        reader.press(ENTER_KEY);
        let is_asked = matches!(reader.subwindow(), Some(UiSubwindowDescription::Open { .. }));
        assert!(is_asked, "ENTER on Steps asks the count on {drawing}");
        reader.press(Key::Escape);
    }
}

/// On every drawing Up from the drawing's top reaches the lowest field over it, Time, and Down from there goes back
/// into the drawing.
#[test]
fn up_from_each_drawings_top_reaches_its_fields_and_down_goes_back() {
    for (drawing, window) in on_every_drawing() {
        let mut reader = UiDescriptionReader::of(window);
        for _ in 0..MOST_UPS {
            if matches!(reader.cursor(), Some(Focus::Field(_))) {
                break;
            }
            reader.press(UP_KEY);
        }
        assert_eq!(reader.cursor_name().as_deref(), Some(MSG_TIME_SHORT_LABEL), "Up on {drawing}");
        reader.press(DOWN_KEY);
        assert_eq!(reader.cursor(), Some(Focus::GridCell), "Down from Time on {drawing}");
    }
}

/// Up through every row of every box: on each row, its kind's key leaves the set as the session's edit of that row with
/// that key's act does, as one undo step.
#[test]
fn every_row_of_the_boxes_takes_its_kinds_key_as_the_session_makes_it() {
    let mut kinds = Vec::new();
    for section in RowSection::ALL {
        let (mut window, name) = in_box(section);
        while let (Some(row), step) = cursor_row(&window) {
            assert_key_makes_the_sessions_edit(&mut window, &name, RowCell { row, step });
            kinds.push(RowKind::of(row));
            press(&mut window, &[UP_KEY]);
        }
    }
    for kind in [RowKind::Toggle, RowKind::Number] {
        assert!(kinds.contains(&kind), "the walk met no {kind:?} row");
    }
}

/// Checks that the key of its kind on the cell under the cursor makes the session's edit of the cell, as one undo step,
/// which is then taken back.
fn assert_key_makes_the_sessions_edit(window: &mut UiWindow, name: &str, cell: RowCell<'_>) {
    let (key, act) = key_of(RowKind::of(cell.row));
    let before = set(window);
    let shown = window.shown_pattern().expect("a pattern's page");
    let rows = shown.page(&window.session.document).rows();
    let edit = rows.edit(cell, &RowInput { act, character: None, typed: "" });
    let write = StepWrite { name: name.to_string(), step: cell.step, rows: edit.rows };
    let expected = operated(window, &WRITE_STEP, Target::Step(write));
    press(window, &[key]);
    assert_eq!(set(window), expected, "{key:?} on {}", cell.row);
    if set(window) != before {
        window.session.step_history(HistoryDirection::Undo);
        assert_eq!(set(window), before, "{key:?} on {} is one undo step", cell.row);
    }
}

/// On a number's row, digits typed in turn make one number, one undo step; ENTER asks the number in a box, and the
/// number answered is written.
#[test]
fn a_number_is_typed_digit_by_digit_or_answered_in_its_box() {
    let (mut window, name, step) = on_velocity();
    let before = set(&window);
    press(&mut window, &TYPED_DIGITS);
    assert_eq!(whole_at(&window, &name, PatternRowWords::VELOCITY, step), Some(TYPED));
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(set(&window), before, "the number's digits are one undo step");
    press(&mut window, &[ENTER_KEY]);
    type_and_answer(&mut window, &ANSWERED.to_string());
    assert_eq!(whole_at(&window, &name, PatternRowWords::VELOCITY, step), Some(ANSWERED));
}

/// OK in the box of a row of numbers, on what it opened on, leaves the set as it was, so that the next undo takes back
/// the edit made before.
#[test]
fn ok_with_nothing_changed_in_a_rows_box_leaves_the_last_edit_to_undo() {
    let (mut window, _) = in_box(RowSection::Velocity);
    climb_to(&mut window, PatternRowWords::ACCENT);
    let before = set(&window);
    press(&mut window, &[SPACE_KEY]);
    let edited = set(&window);
    assert_ne!(edited, before, "the accent is turned");
    climb_to(&mut window, PatternRowWords::VELOCITY);
    press(&mut window, &[ENTER_KEY]);
    assert!(window.session.prompt().is_some(), "the number is asked");
    press(&mut window, &[ENTER_KEY]);
    assert!(window.session.prompt().is_none(), "the number is answered");
    assert_eq!(set(&window), edited);
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(set(&window), before, "one undo takes back the accent");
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
    let (mut window, name, step) = on_velocity();
    let velocity = |window: &UiWindow| whole_at(window, &name, PatternRowWords::VELOCITY, step);
    type_number(&mut window, first_number);
    press(&mut window, &[DOWN_KEY, UP_KEY]);
    type_number(&mut window, over_it);
    assert_eq!(velocity(&window), Some(over_it));
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(velocity(&window), Some(first_number), "one undo takes back the last number alone");
}

/// A number answered in a row's box past either end of the row's range takes that end, with no refusal: a step on
/// out from it changes nothing more.
#[test]
fn a_number_answered_past_either_end_of_its_row_takes_that_end() {
    let (mut window, name, step) = on_velocity();
    for (past, outward) in [(FAR_PAST, MORE_KEY), (-FAR_PAST, LESS_KEY)] {
        press(&mut window, &[ENTER_KEY]);
        type_and_answer(&mut window, &past.to_string());
        assert!(!window.session.status().is_refusal, "{past} shows no refusal");
        let taken = whole_at(&window, &name, PatternRowWords::VELOCITY, step);
        assert!(
            taken.is_some_and(|taken| taken != past),
            "{past} is limited to the row: {taken:?}"
        );
        press(&mut window, &[outward]);
        let stepped = whole_at(&window, &name, PatternRowWords::VELOCITY, step);
        assert_eq!(stepped, taken, "{past} took the end of the row's range");
    }
}

/// The cells the page's drawing draws inherited, each a step showing the velocity its track or song gives.
fn inherited_cells(window: &UiWindow) -> Vec<String> {
    let page = window.live_page().expect("the pattern's page");
    let Some(grid) = &page.grid else { return Vec::new() };
    let text_of = |span: &RoleRun| {
        let line: Vec<char> = grid.drawing.lines[span.line as usize].chars().collect();
        let (from, to) = (span.column as usize, (span.column + span.width) as usize);
        line[from..to].iter().collect::<String>().trim().to_string()
    };
    grid.drawing.runs_of(Role::Inherited).map(text_of).collect()
}

/// `]` on a blank velocity steps up from the velocity the step plays at, the song's Default velocity on a page opened
/// from no track (1960).
#[test]
fn stepping_a_blank_velocity_starts_from_the_default_velocity() {
    let (mut window, name, step) = on_velocity();
    press(&mut window, &[Key::Backspace, MORE_KEY]);
    let song = window.session.document.song();
    let expected = song.get(&DEFAULT_VELOCITY) + 1;
    assert_eq!(whole_at(&window, &name, PatternRowWords::VELOCITY, step), Some(expected));
}

/// Bksp on a note's velocity blanks it, and the box then shows the step's cell as "?" in the inherited ink, the step
/// playing its track's Default velocity, else the song's.
#[test]
fn bksp_on_a_velocity_blanks_it_and_its_box_shows_it_inherited() {
    let (mut window, name, step) = on_velocity();
    press(&mut window, &TYPED_DIGITS);
    press(&mut window, &[DOWN_KEY]);
    let typed = inherited_cells(&window);
    press(&mut window, &[UP_KEY, Key::Backspace]);
    assert_eq!(whole_at(&window, &name, PatternRowWords::VELOCITY, step), None, "Bksp blanks it");
    press(&mut window, &[DOWN_KEY]);
    let blanked = inherited_cells(&window);
    assert_eq!(blanked.len(), typed.len() + 1, "the blanked step's cell is drawn inherited");
    assert!(blanked.iter().all(|cell| cell == marks::MSG_INHERITED_CELL), "{blanked:?}");
}

/// I puts a step in before the cursor's, and D takes the cursor's step out, in the notes of every kind of pattern and in
/// a box under them.
#[test]
fn insert_step_and_remove_step_change_the_patterns_count_of_steps() {
    let in_a_box = ("a box under the notes", in_box(RowSection::Velocity).0);
    for (place, mut window) in on_every_drawing().into_iter().chain([in_a_box]) {
        let name = window.shown_pattern().expect("a pattern's page").name;
        let count = |window: &UiWindow| {
            window.session.document.setlist().pattern(&name).map(|pattern| pattern.step_count())
        };
        let steps = count(&window).expect("the pattern");
        press(&mut window, &[INSERT_STEP_KEY]);
        assert_eq!(count(&window), Some(steps + 1), "Insert step on {place}");
        press(&mut window, &[REMOVE_STEP_KEY]);
        assert_eq!(count(&window), Some(steps), "Remove step on {place}");
    }
}

/// A click on a button under the notes opens its box, in place of the one open, and a click on the button of the box
/// open closes it; the cursor is then on the button, where Backspace clears no step.
#[test]
fn a_click_on_a_button_under_the_notes_opens_or_closes_its_box() {
    let (window, _) = in_box(RowSection::Velocity);
    let mut reader = UiDescriptionReader::of(window);
    let open_box = |reader: &UiDescriptionReader| {
        let shown = reader.window().shown_pattern().expect("a pattern's page");
        shown.page(&reader.window().session.document).open_box()
    };
    let button = Focus::BoxButton(RowSection::Timing);
    for expected in [Some(RowSection::Timing), None] {
        assert!(reader.click_place(&button, UiClickCount::Single), "the button takes a click");
        assert_eq!(open_box(&reader), expected);
        assert_eq!(reader.cursor(), Some(button.clone()));
        let before = set(reader.window());
        reader.press(Key::Backspace);
        assert_eq!(set(reader.window()), before, "Backspace on a button clears nothing");
    }
}

/// L starts listening to the pattern and, while it plays, L stops it; Space meanwhile does only what it does on the
/// cell, here putting a note on an empty one, and the listening goes on (2561, 2568 A).
#[test]
fn l_starts_and_stops_listening_and_space_puts_a_note_meanwhile() {
    let mut window = on_pattern(&melodic_pattern(&wizard_song()));
    down_into_drawing(&mut window, tabs::ROLL);
    let has_note = |window: &UiWindow| {
        let shown = window.shown_pattern().expect("a pattern's page");
        shown.page(&window.session.document).note_place().note_under_cursor.is_some()
    };
    while has_note(&window) {
        press(&mut window, &[RIGHT_KEY]);
    }
    press(&mut window, &[LISTEN_KEY]);
    assert!(window.is_playing(), "L starts listening");
    let before = set(&window);
    press(&mut window, &[SPACE_KEY]);
    assert_ne!(set(&window), before, "Space puts a note on the empty cell");
    assert!(has_note(&window), "a note now");
    assert!(window.is_playing(), "Space does not stop the listening");
    press(&mut window, &[LISTEN_KEY]);
    assert!(!window.is_playing(), "L stops it");
}

/// While the pattern's Listen plays it, the notes and the box under them draw just as they do silent, nothing lighting
/// the step playing, and only the play head shows where play is, across the steps on screen (the user, 2026-12-17).
#[test]
fn only_the_play_head_shows_the_step_playing() {
    let (mut window, _) = in_box(RowSection::Velocity);
    let clock = TestClock::default();
    window.session.playback.use_test_clock(&clock);
    let drawn = |window: &mut UiWindow| {
        let _ = window.description();
        window.live_page().and_then(|page| page.grid)
    };
    let silent = drawn(&mut window);
    window.perform(choose(Command::Listen));
    for _ in 0..WAIT_STEPS {
        if window.lights().play_head.is_some() {
            break;
        }
        clock.advance(WAIT_STEP);
        window.tick();
    }
    let playing = drawn(&mut window);
    assert_eq!(playing, silent, "nothing lights the step playing");
    let span = playing.and_then(|grid| grid.drawing.play_head).expect("where the play head is");
    let dot = window.lights().play_head.expect("the play head while the pattern plays");
    let first = span.dot(span.first_step, 0.0).expect("the first step on screen");
    assert!((first..=first + f64::from(span.width)).contains(&dot), "on the steps on screen");
    window.perform(choose(Command::Stop));
    assert_eq!(window.lights().play_head, None, "Stop takes the play head away");
}

/// How many times the jumping play head is read, a frame's time apart, about eight steps of the pattern's Listen.
const FRAMES_READ: usize = 100;
/// Two readings one after the other.
const READINGS_SIDE_BY_SIDE: usize = 2;

/// A pattern in Brownian, which chooses each next step as it plays: while its Listen plays, the play head is on the step
/// playing, wherever the walk jumps, and sweeps forward across each step as it plays.
#[test]
fn the_play_head_follows_a_jumping_step_order_step_by_step() {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    down_into_drawing(&mut window, tabs::ROLL);
    let clock = TestClock::default();
    window.session.playback.use_test_clock(&clock);
    window.session.playback.seed_plays(TEST_SEED);
    window.session.document.change_set(|setlist| {
        let pattern = setlist.pattern_mut(&name).expect("the pattern");
        pattern.set(&STEP_ORDER, Some(StepOrder::Brownian)).expect("an order it takes");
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

/// A click on a cell of every row of every box, the cursor on the box's button before, puts the cursor on that cell,
/// drawn where it was clicked, and the row's kind's key then edits it.
#[test]
fn a_click_on_a_cell_of_every_row_puts_the_cursor_there_to_edit() {
    let mut kinds = Vec::new();
    for section in RowSection::ALL {
        let (window, _) = on_box_button(section);
        let shown = window.shown_pattern().expect("a pattern's page");
        let rows = shown.page(&window.session.document).rows().section_rows(section);
        kinds.extend(rows.into_iter().filter_map(|row| click_and_edit(section, row)));
    }
    for kind in [RowKind::Toggle, RowKind::Number] {
        assert!(kinds.contains(&kind), "no {kind:?} row was clicked and edited: {kinds:?}");
    }
}

/// A click on the first cell of a row of a section's box, which must be drawn where it was clicked; then the row's
/// kind's key: the kind where the key edited the cell.
fn click_and_edit(section: RowSection, row: &'static str) -> Option<RowKind> {
    let (mut window, _) = on_box_button(section);
    if row_line(&window, row).is_none() {
        // The rows past the box's room show as the cursor goes down to them.
        press(&mut window, &[UP_KEY]);
    }
    let clicked = click_on_row(&mut window, row);
    if window.has_subwindow() {
        // A row of choices' click opens its picker under the cell (3373 B), which ESC closes before the key.
        press(&mut window, &[Key::Escape]);
    }
    assert!(is_cursor_at(&window, clicked), "{row}'s cursor is drawn where clicked");
    let before = set(&window);
    let kind = RowKind::of(row);
    press(&mut window, &[key_of(kind).0]);
    (set(&window) != before).then_some(kind)
}

/// Whether the text after a label's words is another word of a longer label, as `Ratchet Offset` is after `Ratchet`.
fn is_going_on_with_a_word(after: &str) -> bool {
    after.strip_prefix(' ').is_some_and(|word| word.starts_with(char::is_alphabetic))
}

/// The page's drawing, and its line of a row of the box under the notes; none where the box has no room for it.
fn row_line(window: &UiWindow, row: &'static str) -> Option<(UiDrawing, usize)> {
    let label = window.shown_pattern()?.page(&window.session.document).rows().label(row);
    let grid = window.live_page()?.grid?;
    let lines = &grid.drawing.lines;
    let has_label = |line: &String| {
        let after = line.trim_start().strip_prefix(&label);
        after.is_some_and(|after| !is_going_on_with_a_word(after))
    };
    let line = lines.iter().rposition(has_label)?;
    Some((grid, line))
}

/// Clicks along the line of a row of the box under the notes, a character at a time, until one puts the cursor on the
/// row, drawn where it was clicked; where that one is.
fn click_on_row(window: &mut UiWindow, row: &'static str) -> UiGridCell {
    let (grid, line) = row_line(window, row).unwrap_or_else(|| panic!("the box draws {row}"));
    let target = grid.target.expect("a drawing to click on");
    let mut cells = (0..grid.drawing.lines[line].chars().count() as u32)
        .map(|column| UiGridCell::new(line as u32, column));
    let clicked = cells.find(|cell| {
        window.perform(UiUserInput::Pointer(UiPointerPress {
            target,
            button: UiPointerButton::Main,
            clicks: UiClickCount::Single,
            cell: Some(*cell),
        }));
        cursor_row(window).0 == Some(row) && is_cursor_at(window, *cell)
    });
    clicked.unwrap_or_else(|| panic!("no click on {row} puts the cursor there"))
}

/// Whether the cursor is drawn over a character of the page's drawing.
fn is_cursor_at(window: &UiWindow, cell: UiGridCell) -> bool {
    let page = window.live_page().expect("the pattern's page");
    let drawing = &page.grid.as_ref().expect("the page's drawing").drawing;
    let across = cell.x() + DOTS_ACROSS / 2;
    let is_over = |area: &DotArea| (area.left..area.left + area.width).contains(&across);
    cursor_line(drawing) == Some(cell.line) && box_areas(drawing, Role::Cursor).iter().any(is_over)
}

/// A drum pattern of the wizard's song.
fn drum_pattern(document: &Document) -> String {
    let song = document.song();
    let drums =
        song.shown_tracks().into_iter().find(|track| track.is_drum()).map(|track| track.id());
    let names = patterns_for_track(document.scope(), drums.expect("the wizard's song has drums"));
    names.into_iter().next().expect("the drum track plays a pattern")
}

/// In the notes of a pattern opened from Arrange every mode's Control key shows its mode and leaves the pattern's page
/// shown, and Ctrl+A goes back to Arrange.
#[test]
fn in_a_patterns_notes_the_control_keys_choose_modes_and_arrange() {
    let mut window = UiWindow::new(SetSession::new(wizard_song()));
    let document = &window.session.document;
    let name = drum_pattern(document);
    let clip = PlayingClips::of(document.setlist(), &name).first_clip(document.scope());
    let on_clip = clip.map(|ClipId { scene, track }| Focus::Clip { track, scene });
    window.session.navigation.trail_mut().top_mut().cursor = on_clip;
    let page = PageAddress::pattern(&name);
    assert!(window.open(page.clone()));
    down_into_drawing(&mut window, tabs::ROLL);
    for (pressed, mode) in MODE_KEYS.iter().zip(SidebarMode::ALL) {
        press(&mut window, &[*pressed]);
        assert_eq!(window.shown_mode(), mode, "{pressed:?}");
        assert_eq!(*window.page_address(), page, "{pressed:?} leaves the pattern's page shown");
    }
    press(&mut window, &[ARRANGE_KEY]);
    assert_eq!(*window.page_address(), PageAddress::Arrange, "Ctrl+A goes back to Arrange");
}

/// C on an empty cell of a melodic pattern's Roll puts a note there and opens the Chord window, and the note stays as the
/// window closes; C on it again opens the window and puts nothing.
#[test]
fn c_opens_the_chord_under_the_cursor_and_puts_a_note_on_an_empty_cell() {
    let mut window = on_pattern(&melodic_pattern(&wizard_song()));
    down_into_drawing(&mut window, tabs::ROLL);
    let mut reader = UiDescriptionReader::of(window);
    reader.press(Key::Backspace);
    let has_note = |reader: &UiDescriptionReader| {
        let shown = reader.window().shown_pattern().expect("a pattern's page");
        shown.page(&reader.window().session.document).note_place().covering.is_some()
    };
    assert!(!has_note(&reader), "an empty cell");
    reader.press(CHORD_KEY);
    assert_eq!(reader.subwindow_title(), Some(PageName::CHORD));
    reader.press(Key::Escape);
    assert!(!reader.is_subwindow_open(), "ESC closes the window");
    assert!(has_note(&reader), "the note stays");
    let put = set(reader.window());
    reader.press(CHORD_KEY);
    assert_eq!(reader.subwindow_title(), Some(PageName::CHORD), "again");
    assert_eq!(set(reader.window()), put, "nothing is put");
}
