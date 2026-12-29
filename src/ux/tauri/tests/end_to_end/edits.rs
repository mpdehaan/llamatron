// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A value of every kind changed as a person changes it on the real page, once by keys and once by the pointer, the new
//! value read from what the page then shows and taken back by Undo: a row of each kind of cell that a setting is edited
//! as; a field of every kind of control; a step of a pattern's Grid; and a cell of a table of fields.

use std::collections::BTreeSet;
use std::mem::discriminant;

use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::{PatternRowWords, DRAW_NAMES};
use llamatron_model::objects::generators::accompaniment::MSG_BAR_LABEL;
use llamatron_model::objects::generators::arp::MSG_OFFSETS_LABEL;
use llamatron_model::objects::generators::chords::{self, MSG_MODE_LABEL};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::timing::{
    MSG_DRAG_STEPS_LABEL, MSG_GLIDE_STEPS_LABEL, MSG_RUSH_STEPS_LABEL, MSG_SHORTEN_STEPS_LABEL,
};
use llamatron_model::objects::pattern::rows::row_label;
use llamatron_model::pages::own_editors::{EditedRow, OwnEditor, OWN_EDITORS};
use llamatron_model::pages::row_sections::RowSection;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_ux::description::details::{UiFieldControl, UiFieldDescription};
use llamatron_ux::testing::constants::{ARPEGGIO_FIELD, MATRIX_TAB, MATRIX_TRACK, TYPE_FIELD};
use llamatron_ux::testing::live_pages::{
    added_generator_name, details, every_page_address, shown_editor,
};
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{ADD, DOWN, ENTER, ESCAPE, INSERT, SINGLE_CLICK, UNDO, UP};
use crate::every_page::open;
use crate::main_paths::DELETE;
use crate::tour::{UiTour, STEPS_TAB};
use crate::{UiDoorStep, UiSubwindowShown};

/// The key that flips a switch or accents a stroke, and the one that steps a number up.
const FLIP: &str = " ";
const STEP_UP: &str = "]";
const STEP_DOWN: &str = "[";
/// The clicks that close an open section and open it again.
const CLICKS_TO_OPEN_AGAIN: usize = 2;
/// The key that shows the sidebar's grooves, by the web engine's name.
const GROOVES_KEY: &str = "Control+r";
/// A digit typed on a number's cell.
const DIGIT: i64 = 5;
/// The cells a row has at least before it is pressed: a row of none is given these by Insert step.
const FEWEST_CELLS: usize = 3;
/// The cell the pointer changes, by its place in the row from 0.
const CELL_CHANGED: usize = 2;
/// How far from its number's column a cell's cursor may be drawn, in characters.
const CELL_REACH: u32 = 3;
/// The lines under its numbers a press on a cell is made on, down to the cell's value, and the line under them, another
/// level of a gauge.
const LINES_PRESSED: u32 = 2;
const NEXT_LEVEL: u32 = LINES_PRESSED + 1;
/// Presses of Insert step that take a row past what the least window shows of it.
const MANY_CELLS: usize = 40;
/// Where along a gauge a drag ends, as shares of its width, one of which is not where the gauge is.
const DRAGGED_TO: [f64; 2] = [0.8, 0.3];
const DRAG_MOVES: u32 = 3;
/// A text and two numbers typed into a box, one of which a number does not have yet.
const TYPED_TEXT: &str = "Typed text";
const TYPED_NUMBERS: [i64; 2] = [7, 9];

/// The glass's drawing: its text, a line each, and the line and column its cursor is on.
#[derive(Deserialize, Debug, PartialEq, Clone)]
struct UiRowDrawn {
    lines: Vec<String>,
    cursor: Option<(u32, u32)>,
}

impl UiRowDrawn {
    /// The line of the cells' numbers, and the column of each cell's, from the first shown.
    fn cells(&self) -> (u32, Vec<u32>) {
        let numbered = (0..).zip(&self.lines).map(|(line, text)| (line, numbers_in(text)));
        numbered.max_by_key(|(_, columns)| columns.len()).unwrap_or_default()
    }

    /// Whether the cursor is drawn over a cell, by the column of its number.
    fn has_cursor_at(&self, column: u32) -> bool {
        self.cursor.is_some_and(|(_, at)| at.abs_diff(column) <= CELL_REACH)
    }
}

/// The columns of numbers that follow each other by one in a line, such as a row's cells' numbers.
fn numbers_in(text: &str) -> Vec<u32> {
    let characters: Vec<char> = text.chars().collect();
    let mut words: Vec<(u32, String)> = Vec::new();
    let mut is_in_word = false;
    for (column, character) in (0..).zip(&characters) {
        match (character.is_whitespace(), is_in_word) {
            (true, _) => is_in_word = false,
            (false, false) => {
                words.push((column, character.to_string()));
                is_in_word = true;
            }
            (false, true) => words.last_mut().into_iter().for_each(|word| word.1.push(*character)),
        }
    }
    let numbers: Vec<(u32, u32)> = words
        .iter()
        .filter_map(|(column, word)| Some((*column, Rational::parse_whole(word).ok()?)))
        .collect();
    let is_after = |one: &(u32, u32), next: &(u32, u32)| next.1 == one.1 + 1;
    if numbers.len() > 1 && numbers.is_sorted_by(is_after) {
        numbers.into_iter().map(|(column, _)| column).collect()
    } else {
        Vec::new()
    }
}

fn drawn(tour: &mut UiTour) -> UiRowDrawn {
    tour.ask(&UiDoorStep::Drawing)
}

/// A character of the drawing pressed by the main button: the drawing then shown.
fn press_cell(tour: &mut UiTour, at: (u32, u32)) -> UiRowDrawn {
    tour.ask(&UiDoorStep::ClickDrawing { at, is_second: false })
}

/// A character of the drawing pressed by the second button: the drawing then shown.
fn press_cell_with_second(tour: &mut UiTour, at: (u32, u32)) -> UiRowDrawn {
    tour.ask(&UiDoorStep::ClickDrawing { at, is_second: true })
}

/// The settings a named generator's page opens an editor of their own for, by the generator's kind and the field.
const GENERATOR_ROWS: [(&str, &str); 6] = [
    (generators::TIMING, MSG_RUSH_STEPS_LABEL),
    (generators::TIMING, MSG_DRAG_STEPS_LABEL),
    (generators::TIMING, MSG_SHORTEN_STEPS_LABEL),
    (generators::TIMING, MSG_GLIDE_STEPS_LABEL),
    (generators::ARP, MSG_OFFSETS_LABEL),
    (generators::ACCOMPANIMENT, MSG_BAR_LABEL),
];

fn open_item(tour: &mut UiTour, mode: SidebarMode, name: String) {
    open(tour, &PageAddress::Item { mode, name });
}

/// The cursor put on a field of the tab shown by a click on it, what the click opens closed; a fault where the tab has
/// none of its label.
fn put_cursor_on(tour: &mut UiTour, label: &str) {
    let Some(field) = fields_shown(tour).into_iter().find(|field| field.label == label) else {
        tour.fault(format!("the tab shows no field {label}"));
        return;
    };
    let _: Value = tour.ask(&UiDoorStep::ClickPlace { target: field.target, count: 1 });
    close_what_is_open(tour);
}

/// ENTER on a field.
fn enter_field(tour: &mut UiTour, label: &str) {
    put_cursor_on(tour, label);
    tour.press(&[ENTER]);
}

/// A Chords' progression, its Mode stepped to the one that plays it.
fn open_progression(tour: &mut UiTour) {
    open_item(tour, SidebarMode::Generators, added_generator_name(generators::CHORDS));
    if !offers(tour, chords::MSG_LABEL) {
        put_cursor_on(tour, MSG_MODE_LABEL);
        tour.press(&[STEP_DOWN]);
    }
    enter_field(tour, chords::MSG_LABEL);
}

/// Whether the tab shows a field of a label.
fn offers(tour: &UiTour, label: &str) -> bool {
    fields_shown(tour).iter().any(|field| field.label == label)
}

/// An instrument's arpeggio, its type chosen over the tiles until it is the one that has it.
fn open_arpeggio(tour: &mut UiTour) {
    tour.open_track_page(MATRIX_TRACK, TrackHalf::Instrument);
    tour.click(TYPE_FIELD);
    let offered: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    tour.press(&[ESCAPE]);
    for row in offered.map(|subwindow| subwindow.rows).unwrap_or_default() {
        if offers(tour, ARPEGGIO_FIELD) {
            break;
        }
        tour.click(TYPE_FIELD);
        tour.click(&row);
    }
    enter_field(tour, ARPEGGIO_FIELD);
}

/// Each setting edited as a row of cells opened as a person opens it, its page following every rule of the layout; and
/// one row of each kind of cell pressed and typed in.
pub(crate) fn a_row_of_each_kind_of_cell_takes_keys_and_the_pointer(tour: &mut UiTour) {
    let mut kinds_tried = Vec::new();
    visit_every_row(tour, |tour, editor| {
        let kind = discriminant(&editor.row);
        if !kinds_tried.contains(&kind) {
            kinds_tried.push(kind);
            cells_take_keys_and_the_pointer(tour, editor);
        }
    });
}

/// The page of each setting edited as a row of cells following every rule of the layout in the window as it is, and the
/// first given more cells than it has room for.
pub(crate) fn every_row_shows_whole_and_one_of_many_cells_has_each_in_reach(tour: &mut UiTour) {
    let mut is_first = true;
    visit_every_row(tour, |tour, editor| {
        if std::mem::take(&mut is_first) {
            a_row_of_many_cells_has_each_in_reach(tour, editor.label);
        }
    });
}

/// The row of each setting edited as a row of cells opened as a person opens it, each at a stop and then visited, once
/// in the model's own list of them.
fn visit_every_row(tour: &mut UiTour, mut visit: impl FnMut(&mut UiTour, &'static OwnEditor)) {
    let mut walked: Vec<&OwnEditor> = Vec::new();
    let mut stop_at_row = |tour: &mut UiTour| {
        let Some(editor) = tour.door_window(|window| shown_editor(window)) else {
            return tour.fault("no row of a setting's own is shown");
        };
        tour.stop_in_any_size();
        visit(tour, editor);
        walked.push(editor);
    };
    for (kind, label) in GENERATOR_ROWS {
        open_item(tour, SidebarMode::Generators, added_generator_name(kind));
        enter_field(tour, label);
        stop_at_row(tour);
    }
    open_progression(tour);
    stop_at_row(tour);
    open_arpeggio(tour);
    stop_at_row(tour);
    tour.press(&[GROOVES_KEY, ADD]);
    stop_at_row(tour);
    let draw = DRAW_NAMES.first().map(|name| name.to_string()).unwrap_or_default();
    open_item(tour, SidebarMode::Draws, draw);
    stop_at_row(tour);
    let missing: Vec<&str> = OWN_EDITORS
        .iter()
        .filter(|editor| walked.iter().all(|each| each.setting() != editor.setting()))
        .map(|editor| editor.label)
        .collect();
    tour.expect(missing.is_empty(), format!("no page of the walk edits {missing:?}"));
}

/// The row of the editor shown, given cells where it has too few, pressed and typed in.
fn cells_take_keys_and_the_pointer(tour: &mut UiTour, editor: &OwnEditor) {
    let name = editor.label;
    if drawn(tour).cells().1.len() < FEWEST_CELLS {
        tour.press(&[INSERT; FEWEST_CELLS]);
    }
    let row = drawn(tour);
    let (numbers, columns) = row.cells();
    tour.expect(
        columns.len() >= FEWEST_CELLS,
        format!("{name}'s row shows the cells {columns:?}: {:#?}", row.lines),
    );
    every_cell_takes_the_pointer(tour, name, (numbers, &columns));
    a_cell_takes_a_key(tour, editor, (numbers, &columns));
    a_cell_takes_a_value_by_the_pointer(tour, editor, (numbers, &columns));
}

/// A press on each cell of a row, on its number and on each line down to its value, puts the cursor in it.
fn every_cell_takes_the_pointer(tour: &mut UiTour, name: &str, (line, columns): (u32, &[u32])) {
    for (at, column) in columns.iter().enumerate() {
        for below in 0..=LINES_PRESSED {
            let pressed = press_cell(tour, (line + below, *column));
            tour.expect(
                pressed.has_cursor_at(*column),
                format!("a click {below} lines under cell {at} of {name} leaves the cursor at {:?}, not {column}", pressed.cursor),
            );
        }
    }
}

/// The key that changes a cell of a row by one press.
fn key_of(row: EditedRow) -> &'static str {
    match row {
        EditedRow::Switches(_) | EditedRow::Bar => FLIP,
        EditedRow::Gauge(_) | EditedRow::Amounts(_) | EditedRow::Slots | EditedRow::Progression => {
            STEP_UP
        }
    }
}

/// On the second cell of a row, its key changes what is drawn, and Undo draws the row as it was.
fn a_cell_takes_a_key(tour: &mut UiTour, editor: &OwnEditor, (line, columns): (u32, &[u32])) {
    let Some(column) = columns.get(1) else { return };
    let before = press_cell(tour, (line, *column)).lines;
    let key = key_of(editor.row);
    tour.press(&[key]);
    let changed = drawn(tour).lines;
    tour.expect(changed != before, format!("{key:?} on {}'s cell changes nothing", editor.label));
    tour.press(&[UNDO]);
    let undone = drawn(tour).lines;
    tour.expect(undone == before, format!("Undo leaves {}'s row changed", editor.label));
}

/// On a cell the pointer pressed: a switch or an accent flipped by that press, a gauge set to another height by a press
/// there, and a number typed into the cell, which a press of the second button blanks where a cell may be blank.
fn a_cell_takes_a_value_by_the_pointer(
    tour: &mut UiTour,
    editor: &OwnEditor,
    (line, columns): (u32, &[u32]),
) {
    let Some(&column) = columns.get(CELL_CHANGED) else { return };
    let name = editor.label;
    let before = drawn(tour).lines;
    let value = line + LINES_PRESSED;
    let pressed = press_cell(tour, (value, column)).lines;
    match editor.row {
        EditedRow::Switches(_) | EditedRow::Bar => {
            tour.expect(pressed != before, format!("a click on {name}'s cell changes nothing"));
        }
        EditedRow::Gauge(_) => {
            let set = press_cell(tour, (line + NEXT_LEVEL, column)).lines;
            tour.expect(set != pressed, format!("a click on {name}'s gauge changes nothing"));
        }
        EditedRow::Amounts(_) | EditedRow::Slots | EditedRow::Progression => {
            tour.press(&[&DIGIT.to_string()]);
            let typed = drawn(tour).lines;
            tour.expect(
                typed != pressed,
                format!("{DIGIT} typed in {name}'s cell a click is in changes nothing"),
            );
            if matches!(editor.row, EditedRow::Slots) {
                let blanked = press_cell_with_second(tour, (value, column)).lines;
                tour.expect(
                    blanked == pressed,
                    format!("the second button on {name}'s cell does not blank it"),
                );
            }
        }
    }
}

/// A row of more cells than the window has room for shows those around the cursor, a press on the last shown putting the
/// cursor in it.
fn a_row_of_many_cells_has_each_in_reach(tour: &mut UiTour, name: &str) {
    tour.press(&[INSERT; MANY_CELLS]);
    let (line, columns) = drawn(tour).cells();
    let ends = [columns.first(), columns.last()].map(|column| column.copied().unwrap_or_default());
    for column in ends {
        let pressed = press_cell(tour, (line, column));
        tour.expect(
            pressed.has_cursor_at(column),
            format!(
                "with many cells a click on {name}'s cell at {column} leaves the cursor at {:?}",
                pressed.cursor
            ),
        );
    }
}

/// The kinds of field a person changes a value with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum UiKindChanged {
    Gauge,
    Number,
    Choice,
    Switch,
    Text,
    TextOfSeveralLines,
}

/// The kind of field a control is; none for one that only shows its text, and for one that opens a row of cells, whose
/// editor is walked apart.
fn kind_changed(control: &UiFieldControl) -> Option<UiKindChanged> {
    match control {
        UiFieldControl::Gauge { .. } => Some(UiKindChanged::Gauge),
        UiFieldControl::Stepped => Some(UiKindChanged::Number),
        UiFieldControl::Choice { .. } => Some(UiKindChanged::Choice),
        UiFieldControl::Toggle { .. } => Some(UiKindChanged::Switch),
        UiFieldControl::Typed => Some(UiKindChanged::Text),
        UiFieldControl::TextArea(_) => Some(UiKindChanged::TextOfSeveralLines),
        // A choice of several shows on a page as a switch for each.
        UiFieldControl::MultiPicker
        | UiFieldControl::Prompted
        | UiFieldControl::OwnEditor
        | UiFieldControl::Button { .. }
        | UiFieldControl::Level { .. }
        | UiFieldControl::Fixed => None,
    }
}

/// How many kinds `kind_changed` names.
const KINDS_CHANGED: usize = 6;

/// What a field shows on the page: its value's text, and whether a switch is on.
#[derive(Deserialize, Debug, PartialEq, Clone)]
pub(crate) struct UiValueShown {
    pub(crate) value: Option<String>,
    is_on: bool,
}

/// The first field of each kind of control on the pages, each changed by keys and then by the pointer.
pub(crate) fn every_kind_of_field_is_changed_by_keys_and_by_the_pointer(tour: &mut UiTour) {
    let mut changed: BTreeSet<UiKindChanged> = BTreeSet::new();
    // The set's page starts with the program's own settings, whose changes are no steps of Undo.
    let is_undone = |address: &&PageAddress| !matches!(address, PageAddress::SetFile);
    for address in every_page_address().iter().filter(is_undone) {
        if changed.len() == KINDS_CHANGED {
            break;
        }
        for title in open(tour, address).tabs {
            tour.click(&title);
            new_kinds_are_changed(tour, &mut changed);
        }
    }
    tour.expect(changed.len() == KINDS_CHANGED, format!("the pages show only {changed:?}"));
}

/// On the tab shown, the first field of each kind not changed before.
fn new_kinds_are_changed(tour: &mut UiTour, changed: &mut BTreeSet<UiKindChanged>) {
    for field in fields_shown(tour) {
        let Some(kind) = kind_changed(&field.control) else { continue };
        if changed.insert(kind) {
            field_takes_keys_and_the_pointer(tour, &field, kind);
        }
    }
}

/// The fields of the tab shown that can be changed, each of a label no other on the tab has.
pub(crate) fn fields_shown(tour: &UiTour) -> Vec<UiFieldDescription> {
    let fields: Vec<UiFieldDescription> = tour.door_window(|window| {
        details(window).iter().flat_map(|page| page.column_fields().cloned()).collect()
    });
    let labeled = |label: &str| fields.iter().filter(|field| field.label == label).count();
    let is_changed = |field: &&UiFieldDescription| !field.is_locked && labeled(&field.label) == 1;
    fields.iter().filter(is_changed).cloned().collect()
}

/// The value a field shows, by its label.
pub(crate) fn value_of(tour: &mut UiTour, label: &str) -> UiValueShown {
    tour.ask(&UiDoorStep::Field { label: label.to_string() })
}

/// A way a person changes a field's value from the one shown.
type UiChange = fn(&mut UiTour, &UiFieldDescription, &UiValueShown);

/// A field changed by keys, then by the pointer, each seen on the page and taken back by Undo.
fn field_takes_keys_and_the_pointer(
    tour: &mut UiTour,
    field: &UiFieldDescription,
    kind: UiKindChanged,
) {
    let ways: &[(&str, UiChange)] =
        &[("The keys", change_by_keys), ("The pointer", change_by_pointer)];
    let label = &field.label;
    // A click puts the cursor on the field; the list a click opens is closed.
    tour.click(label);
    close_what_is_open(tour);
    for (way, change) in ways {
        let before = value_of(tour, &field.label);
        change(tour, field, &before);
        close_what_is_open(tour);
        let after = value_of(tour, &field.label);
        tour.expect(after != before, format!("{way} change nothing in the {kind:?} {label}"));
        tour.press(&[UNDO]);
        let undone = value_of(tour, &field.label);
        tour.expect(
            undone == before,
            format!("Undo leaves the {kind:?} {label} at {undone:?} after {way}, not {before:?}"),
        );
    }
}

/// The first melodic pattern's Grid shown, and the line its degrees are on; none where no pattern has them.
fn open_degrees(tour: &mut UiTour) -> Option<u32> {
    let is_pattern =
        |page: &&PageAddress| matches!(page, PageAddress::Item { mode: SidebarMode::Patterns, .. });
    let degree = row_label(PatternRowWords::DEGREE);
    for address in every_page_address().iter().filter(is_pattern) {
        if !open(tour, address).tabs.iter().any(|tab| tab == STEPS_TAB) {
            continue;
        }
        tour.click(STEPS_TAB);
        let lines = drawn(tour).lines;
        let found = (0..).zip(&lines).find(|(_, line)| line.trim_start().starts_with(degree));
        if let Some((line, _)) = found {
            return Some(line);
        }
    }
    tour.fault(format!("no pattern's Grid has the row {degree}"));
    None
}

/// The degree of a step of a pattern's Grid stepped by a key, then set by a press on the gauge over it.
pub(crate) fn a_step_is_changed_by_keys_and_by_the_pointer(tour: &mut UiTour) {
    let Some(line) = open_degrees(tour) else { return };
    let (numbers, columns) = drawn(tour).cells();
    let Some(&column) = columns.get(1) else { return };
    let before = press_cell(tour, (line, column)).lines;
    tour.press(&[STEP_UP]);
    let stepped = drawn(tour).lines;
    tour.expect(stepped != before, format!("{STEP_UP} on a step's degree changes nothing"));
    tour.press(&[UNDO]);
    let undone = drawn(tour).lines;
    tour.expect(undone == before, "Undo leaves the step's degree changed");
    let gauge = [LINES_PRESSED, NEXT_LEVEL].map(|below| {
        press_cell(tour, (numbers + below, column));
        drawn(tour).lines.get(line as usize).cloned()
    });
    tour.expect(
        gauge[0] != gauge[1],
        format!("presses on two levels of a step's gauge both show {:?}", gauge[0]),
    );
    tour.press(&[UNDO, UNDO]);
    let undone = drawn(tour).lines;
    tour.expect(undone == before, "Undo leaves the step's degree as the pointer set it");
}

/// The heading of a section of a pattern's Grid clicked twice, which closes it and opens it again, with the cursor on a
/// step of another row before: Backspace then clears nothing of that step.
pub(crate) fn a_sections_heading_clicked_takes_the_next_key(tour: &mut UiTour) {
    let Some(line) = open_degrees(tour) else { return };
    let (_, columns) = drawn(tour).cells();
    let Some(&column) = columns.get(1) else { return };
    press_cell(tour, (line, column));
    tour.press(&[STEP_UP]);
    let before = drawn(tour).lines;
    let title = RowSection::Timing.shown_name();
    for _ in 0..CLICKS_TO_OPEN_AGAIN {
        let shown: Vec<String> = tour.ask(&UiDoorStep::Sections);
        match shown.iter().find(|shown| shown.ends_with(title)) {
            Some(heading) => tour.click(heading),
            None => tour.fault(format!("the Grid shows no {title} among {shown:?}")),
        }
    }
    tour.press(&[DELETE]);
    let after = drawn(tour).lines;
    tour.expect(
        after == before,
        format!("{DELETE} on the heading {title} clears a step elsewhere"),
    );
    tour.press(&[UNDO]);
}

/// The words of the table's cells of the tab shown, as the page draws them.
fn page_text(tour: &mut UiTour) -> String {
    tour.stop_in_any_size().shown.text
}

/// The first cell of an instrument's table of fields given another choice by keys, then by the pointer.
pub(crate) fn a_tables_cell_is_changed_by_keys_and_by_the_pointer(tour: &mut UiTour) {
    tour.open_track_page(MATRIX_TRACK, TrackHalf::Instrument);
    tour.click(MATRIX_TAB);
    let cell = tour.door_window(|window| {
        details(window)?.table.as_ref()?.cells().next().map(|field| field.target)
    });
    let Some(cell) = cell else {
        tour.fault(format!("{MATRIX_TAB} shows no table"));
        return;
    };
    tour.click_place(cell, SINGLE_CLICK);
    close_what_is_open(tour);
    let before = page_text(tour);
    tour.press(&[ENTER, DOWN, ENTER]);
    let by_keys = page_text(tour);
    tour.expect(by_keys != before, format!("keys change nothing in {MATRIX_TAB}'s first cell"));
    tour.press(&[UNDO]);
    let undone = page_text(tour);
    tour.expect(undone == before, format!("Undo leaves {MATRIX_TAB}'s first cell changed"));
    tour.click_place(cell, SINGLE_CLICK);
    let offered: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    let last = offered.and_then(|subwindow| subwindow.rows.last().cloned()).unwrap_or_default();
    tour.click(&last);
    let by_pointer = page_text(tour);
    tour.expect(
        by_pointer != before,
        format!("a click on {last} changes nothing in {MATRIX_TAB}'s first cell"),
    );
    tour.press(&[UNDO]);
}

fn close_what_is_open(tour: &mut UiTour) {
    if tour.ask::<Option<UiSubwindowShown>>(&UiDoorStep::Subwindow).is_some() {
        tour.press(&[ESCAPE]);
    }
}

/// A text a box is typed that is not what the field shows.
fn text_for(field: &UiFieldDescription, before: &UiValueShown) -> String {
    let shown = before.value.clone().unwrap_or_default();
    let texts: Vec<String> = match field.control {
        UiFieldControl::Stepped => TYPED_NUMBERS.map(|number| number.to_string()).to_vec(),
        _ => vec![TYPED_TEXT.to_string()],
    };
    texts.into_iter().find(|text| *text != shown).unwrap_or_default()
}

fn type_in_box(tour: &mut UiTour, field: &UiFieldDescription, before: &UiValueShown) {
    let _: Value = tour.ask(&UiDoorStep::TypeBox { text: text_for(field, before) });
    tour.press(&[ENTER]);
}

fn change_by_keys(tour: &mut UiTour, field: &UiFieldDescription, before: &UiValueShown) {
    match field.control {
        UiFieldControl::Gauge { .. } | UiFieldControl::Stepped => {
            tour.press(&[STEP_UP]);
            if value_of(tour, &field.label) == *before {
                tour.press(&[STEP_DOWN]);
            }
        }
        UiFieldControl::Toggle { .. } => tour.press(&[FLIP]),
        UiFieldControl::Choice { .. } => {
            tour.press(&[ENTER, DOWN, ENTER]);
            if value_of(tour, &field.label) == *before {
                tour.press(&[ENTER, UP, ENTER]);
            }
        }
        _ => {
            tour.press(&[ENTER]);
            type_in_box(tour, field, before);
        }
    }
}

fn change_by_pointer(tour: &mut UiTour, field: &UiFieldDescription, before: &UiValueShown) {
    let label = field.label.clone();
    match field.control {
        UiFieldControl::Gauge { .. } => {
            for to in DRAGGED_TO {
                let drag = UiDoorStep::Drag { label: label.clone(), to, moves: DRAG_MOVES };
                let dragged: UiValueShown = tour.ask(&drag);
                if dragged != *before {
                    return;
                }
            }
        }
        UiFieldControl::Toggle { .. } => {
            let _: Value = tour.ask(&UiDoorStep::ClickToggle { label });
        }
        UiFieldControl::Choice { .. } => {
            tour.click(&label);
            let offered: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
            let rows = offered.map(|subwindow| subwindow.rows).unwrap_or_default();
            let shown = before.value.clone().unwrap_or_default();
            let other = rows.into_iter().find(|row| *row != shown);
            tour.click(&other.unwrap_or_default());
        }
        _ => {
            let _: Value = tour.ask(&UiDoorStep::DoubleClick { text: label });
            type_in_box(tour, field, before);
        }
    }
}
