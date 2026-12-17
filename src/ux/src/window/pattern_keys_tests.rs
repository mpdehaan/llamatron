// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's steps edited by keys on its Grid tab, on the wizard's song: the cursor put in the drawing and moved,
//! every row's kind's key making the session's own edit as one undo step, a number typed digit by digit and asked in a
//! box, a step put in and taken out, the step playing lit, and ENTER on the Chord row opening the Chord dialog.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::Target;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::step_rows::{StepWrite, WRITE_STEP};
use llamatron_model::objects::song::clip_patterns::patterns_for_track;
use llamatron_model::objects::song::DEFAULT_VELOCITY;
use llamatron_model::pages::pattern_rows::RowName;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_session::input::key::Key;
use llamatron_session::pattern_page::rows::edits::{RowAct, RowCell, RowInput, RowKeys, RowKind};
use llamatron_strings::marks;

use super::pattern_edits_tests::{melodic_pattern, on_pattern, operated, press, set, wizard_song};
use super::tests::{choose, ARRANGE_KEY, MODE_KEYS, WAIT_STEPS, WAIT_STEP_MILLISECONDS};
use super::*;
use crate::description::details::UiPageSection;
use crate::description::grid::UiGridMark;
use crate::looks::bespoke::pattern::shown_pattern;
use crate::subwindows::step_dialog::UiStepDialog;
use crate::window::history::UiHistoryDirection;
use crate::window::input::{
    UiClickCount, UiGridCell, UiKeyStroke, UiModifiers, UiPointerButton, UiPointerPress,
    UiUserInput,
};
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
const LISTEN_KEY: Key = Key::Character('l');
/// The note A's letter as the web engine sends it pressed alone.
const NOTE_A: char = 'a';
/// The note D's letter as the web engine sends it pressed with Shift.
const NOTE_D: char = 'D';
/// The most rows of a pattern's steps a walk passes, past every row of every section.
const MOST_ROWS: usize = 200;
/// A number typed into a row, digit by digit, and its digits.
const TYPED: i64 = 12;
const TYPED_DIGITS: [Key; 2] = [Key::Character('1'), Key::Character('2')];
/// A number answered in a row's box.
const ANSWERED: i64 = 64;

/// The window on a melodic pattern's Grid tab, the cursor put in its steps by Down from the tab.
pub(super) fn on_grid() -> (UiWindow, String) {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    let grid = tabs::GRID;
    window.session.navigation.trail_mut().top_mut().tab = Some(grid);
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::Tab(grid));
    press(&mut window, &[DOWN_KEY]);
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
            window.session.navigation.trail_mut().top_mut().pattern.open_or_close(section);
        }
    }
}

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

#[test]
fn down_from_the_grid_tab_puts_the_cursor_in_the_steps_and_up_from_their_top_takes_it_back() {
    let (mut window, _) = on_grid();
    assert_eq!(window.session.navigation.trail().top().cursor, Some(Focus::GridCell));
    let page = window.live_page().expect("the pattern's page");
    let grid = page.grid.as_ref().expect("the steps' drawing");
    assert!(grid.marked(UiGridMark::Cursor).next().is_some(), "the drawing's cursor is drawn");
    assert_eq!(page.cursor, grid.target, "the page's cursor is in the drawing");
    let (_, step) = cursor_row(&window);
    press(&mut window, &[RIGHT_KEY]);
    assert_eq!(cursor_row(&window).1, step + 1, "Right moves along the steps");
    press(&mut window, &[UP_KEY]);
    let grid = tabs::GRID;
    assert_eq!(
        window.session.navigation.trail().top().cursor,
        Some(Focus::Tab(grid)),
        "Up from the top row"
    );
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
            let edit = RowKeys { rows: shown.page(document).rows() }
                .edit(RowCell { row, step }, &RowInput { act, character: None, typed: "" });
            let write = StepWrite { name: name.clone(), step, rows: edit.rows };
            let expected = operated(&window, &WRITE_STEP, Target::Step(write));
            press(&mut window, &[key]);
            assert_eq!(set(&window), expected, "{key:?} on {row}");
            if set(&window) != before {
                window.step_history(UiHistoryDirection::Undo);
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
        RowKind::Chord,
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
    window.step_history(UiHistoryDirection::Undo);
    assert_eq!(set(&window), before, "the number's digits are one undo step");
    press(&mut window, &[ENTER_KEY]);
    type_and_answer(&mut window, &ANSWERED.to_string());
    assert_eq!(whole_at(&window, &name, PatternRowWords::VELOCITY, step), Some(ANSWERED));
}

/// The cells the Grid draws inherited, in its pinned rows and in every section, each a step showing the velocity its
/// track or song gives.
fn inherited_cells(window: &UiWindow) -> Vec<String> {
    let page = window.live_page().expect("the pattern's page");
    let grids = page.grid.iter().chain(page.sections.iter().map(|section| &section.grid));
    grids
        .flat_map(|grid| {
            grid.marked(UiGridMark::Inherited).map(|span| {
                let line: Vec<char> = grid.lines[span.line as usize].chars().collect();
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

/// While the pattern's Listen plays it, the Grid lights the number of the step playing, and the Roll draws its read
/// head down the pitch rows.
#[test]
fn the_step_playing_is_lit_on_the_grid_and_drawn_on_the_roll() {
    let (mut window, _) = on_grid();
    let silent_roll = {
        window.session.navigation.trail_mut().top_mut().tab = Some(tabs::ROLL);
        window.live_page().and_then(|page| page.grid)
    };
    window.session.navigation.trail_mut().top_mut().tab = Some(tabs::GRID);
    window.perform(choose(Command::Listen));
    let wait = std::time::Duration::from_millis(WAIT_STEP_MILLISECONDS);
    for _ in 0..WAIT_STEPS {
        if window.lights().playing_step.is_some() {
            break;
        }
        window.tick();
        std::thread::sleep(wait);
    }
    let _ = window.description();
    let grid = window.live_page().and_then(|page| page.grid).expect("the steps");
    assert!(grid.marked(UiGridMark::Lit).next().is_some(), "the step playing is lit");
    window.session.navigation.trail_mut().top_mut().tab = Some(tabs::ROLL);
    let _ = window.description();
    let roll = window.live_page().and_then(|page| page.grid);
    assert_ne!(roll, silent_roll, "the read head is drawn");
    window.perform(choose(Command::Stop));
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
        for (line, text) in (0..).zip(&section.grid.lines) {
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
        let press = UiPointerPress { cell: Some(UiGridCell { line, column }), ..press_of(target) };
        window.perform(UiUserInput::Pointer(press));
        let is_moved =
            cursor_row(window) != before || is_cursor_at(window, &section.title, line, column);
        is_moved.then_some(column)
    })?;
    let (RowName::Row(row), _) = cursor_row(window) else { return None };
    assert!(
        is_cursor_at(window, &section.title, line, clicked),
        "{row}'s cursor is drawn where clicked"
    );
    let before = set(window);
    let kind = RowKind::of(row);
    press(window, &[key_of(kind).0]);
    let is_edited = set(window) != before;
    if is_edited {
        window.step_history(UiHistoryDirection::Undo);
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
    section.is_some_and(|section| {
        section.grid.marked(UiGridMark::Cursor).any(|span| {
            span.line == line && (span.column..span.column + span.width).contains(&column)
        })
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

/// On a drum pattern's Degree row a letter keeps its meaning, alone or with Shift: Shift+D and A type the notes D and
/// A, each written to the step; every mode's Control key shows its mode and leaves the pattern's page shown, and Ctrl+A
/// goes back to Arrange.
#[test]
fn on_the_degree_row_letters_type_notes_and_the_control_keys_choose_modes_and_arrange() {
    let name = drum_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    let grid = tabs::GRID;
    window.session.navigation.trail_mut().top_mut().tab = Some(grid);
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::Tab(grid));
    press(&mut window, &[DOWN_KEY]);
    let (row, step) = cursor_row(&window);
    assert_eq!(row, RowName::Row(PatternRowWords::DEGREE), "the cursor starts on the Degree row");
    let degree = |window: &UiWindow| {
        let pattern = window.session.document.setlist().pattern(&name);
        pattern.and_then(|pattern| pattern.row(PatternRowWords::DEGREE)?.get(step).cloned())
    };
    let shift = UiModifiers { shift: true, ..UiModifiers::default() };
    let note_a = UiUserInput::Key(UiKeyStroke {
        key: NOTE_A.to_string(),
        modifiers: UiModifiers::default(),
        is_held: false,
    });
    let shifted_d =
        UiUserInput::Key(UiKeyStroke { key: NOTE_D.to_string(), modifiers: shift, is_held: false });
    for (typed, note) in [(shifted_d, NOTE_D), (note_a, NOTE_A)] {
        let mode = window.shown_mode();
        window.perform(typed);
        let written = degree(&window).and_then(|data| data.as_str().map(str::to_string));
        let expected = note.to_ascii_uppercase().to_string();
        assert_eq!(written, Some(expected), "{note} types its note on the Degree row");
        assert_eq!(window.shown_mode(), mode, "{note} chooses no mode");
    }
    let page = window.page_address().clone();
    for (pressed, mode) in MODE_KEYS.iter().zip(window.modes()) {
        press(&mut window, &[*pressed]);
        assert_eq!(window.shown_mode(), mode, "{pressed:?}");
        assert_eq!(*window.page_address(), page, "{pressed:?} leaves the pattern's page shown");
    }
    press(&mut window, &[ARRANGE_KEY]);
    assert_eq!(*window.page_address(), PageAddress::Arrange, "Ctrl+A goes back to Arrange");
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
        matches!(window.step_dialog, Some(UiStepDialog::Chord(_))),
        "ENTER on the Chord row opens the Chord dialog"
    );
}

/// On a chord's step, a digit typed on the Inversion row chooses that inversion and 0 none, each one undo step; a
/// digit past the last inversion writes nothing (3221 A).
#[test]
fn a_digit_typed_on_the_inversion_row_chooses_that_inversion_and_0_none() {
    const FIRST_DEGREE: Key = Key::Character('1');
    const SECOND: Key = Key::Character('2');
    const NONE: Key = Key::Character('0');
    const PAST_LAST: char = '9';
    let second_inversion = 2;
    let (mut window, name) = on_grid();
    open_every_section(&mut window);
    let walk_to = |window: &mut UiWindow, row: &'static str| {
        for _ in 0..MOST_ROWS {
            if cursor_row(window).0 == RowName::Row(row) {
                return;
            }
            press(window, &[DOWN_KEY]);
        }
        panic!("the walk reaches no {row}");
    };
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
    window.step_history(UiHistoryDirection::Undo);
    assert_eq!(inversion(&window), Some(second_inversion), "the digit is one undo step");
}
