// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A value of every kind changed by the pointer on the real page, the new value read from what the page then shows: a row
//! of each kind of cell that a setting is edited as; a field of every kind of control; a step of a pattern, in a box
//! under its notes; and a cell of a table of fields.

use std::collections::BTreeMap;
use std::mem::discriminant;
use std::ops::RangeInclusive;

use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::{PatternRowWords, DRAW_NAMES};
use llamatron_model::objects::generators::accompaniment::{self, MSG_BAR_LABEL};
use llamatron_model::objects::generators::arp::{self, MSG_OFFSET_STEPS_LABEL};
use llamatron_model::objects::generators::timing::{
    self, MSG_DRAG_STEPS_LABEL, MSG_GLIDE_STEPS_LABEL, MSG_RUSH_STEPS_LABEL,
    MSG_SHORTEN_STEPS_LABEL,
};
use llamatron_model::objects::pattern::rows::row_label;
use llamatron_model::pages::own_editors::{EditedRow, OwnEditor, OWN_EDITORS};
use llamatron_model::pages::row_sections::RowSection;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_ux::description::details::{UiFieldControl, UiFieldDescription};
use llamatron_ux::testing::constants::{ARPEGGIO_FIELD, MATRIX_TAB, MATRIX_TRACK, TYPE_FIELD};
use llamatron_ux::testing::live_pages::{
    click_tab, details, every_page_address, open_page, shown_editor,
};
use llamatron_ux::testing::test_window;
use llamatron_ux::window::UiWindow;
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{ADD, ENTER, ESCAPE, INSERT, SINGLE_CLICK, UNDO};
use crate::every_page::open;
use crate::keyboard::open_track_on;
use crate::tour::UiTour;
use crate::{UiDoorStep, UiSubwindowShown};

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
/// The most lines under a cell's number that a press is made on, and the line under them, another level of a gauge.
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

/// The glass's drawing: its text, a line each, how many solid bars it has, and the line and column its cursor is on.
#[derive(Deserialize, Debug, PartialEq, Clone)]
struct UiRowDrawn {
    lines: Vec<String>,
    bars: usize,
    cursor: Option<(u32, u32)>,
}

impl UiRowDrawn {
    /// The line of the cells' numbers, and the column of each cell's, from the first shown.
    fn cells(&self) -> (u32, Vec<u32>) {
        let numbered = (0..).zip(&self.lines).map(|(line, text)| (line, numbers_in(text)));
        numbered.max_by_key(|(_, columns)| columns.len()).unwrap_or_default()
    }

    /// The last line that a press on a cell is made on, under a line of numbers.
    fn last_pressed(&self, numbers: u32) -> u32 {
        let last = (self.lines.len() as u32).saturating_sub(1);
        last.min(numbers + LINES_PRESSED)
    }

    /// Whether a row shows other values than it did.
    fn has_changed_from(&self, before: &UiRowDrawn) -> bool {
        self.lines != before.lines || self.bars != before.bars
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

/// The settings of a track's generators that are a row of steps in their window, by the generator's button and the field.
const ROWS_IN_WINDOWS: [(&str, &str); 5] = [
    (timing::MSG_TAB_LABEL, MSG_RUSH_STEPS_LABEL),
    (timing::MSG_TAB_LABEL, MSG_DRAG_STEPS_LABEL),
    (timing::MSG_TAB_LABEL, MSG_SHORTEN_STEPS_LABEL),
    (timing::MSG_TAB_LABEL, MSG_GLIDE_STEPS_LABEL),
    (arp::MSG_TAB_LABEL, MSG_OFFSET_STEPS_LABEL),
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
    close_what_opens_at(tour, |tour| tour.click_place(field.target, SINGLE_CLICK));
}

/// ENTER on a field.
fn enter_field(tour: &mut UiTour, label: &str) {
    put_cursor_on(tour, label);
    tour.press(&[ENTER]);
}

/// Whether the tab shows a field of a label.
fn offers(tour: &UiTour, label: &str) -> bool {
    fields_shown(tour).iter().any(|field| field.label == label)
}

/// An instrument's arpeggio, its type chosen over the tiles until it is the one that has it.
fn open_arpeggio(tour: &mut UiTour) {
    tour.open_track_page(MATRIX_TRACK);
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
pub(crate) fn a_row_of_each_kind_of_cell_takes_the_pointer(tour: &mut UiTour) {
    let mut kinds_tried = Vec::new();
    visit_every_row(tour, |tour, editor| {
        let kind = discriminant(&editor.row);
        if !kinds_tried.contains(&kind) {
            kinds_tried.push(kind);
            cells_take_the_pointer(tour, editor);
        }
    });
}

/// The page of each setting edited as a row of cells following every rule of the layout in the window as it is, and the
/// first in a window and the first on a page of its own given as many cells as it takes.
pub(crate) fn every_row_shows_whole_and_one_of_many_cells_has_each_in_reach(tour: &mut UiTour) {
    let mut places_tried = Vec::new();
    visit_every_row(tour, |tour, editor| {
        let place = discriminant(&editor.place);
        if !places_tried.contains(&place) {
            places_tried.push(place);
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
    for (tab, label) in ROWS_IN_WINDOWS {
        open_track_on(tour, tab);
        tour.turn_on_switches();
        put_cursor_on(tour, label);
        stop_at_row(tour);
        tour.press(&[ESCAPE]);
    }
    open_track_on(tour, accompaniment::MSG_TAB_LABEL);
    tour.turn_on_switches();
    enter_field(tour, MSG_BAR_LABEL);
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
fn cells_take_the_pointer(tour: &mut UiTour, editor: &OwnEditor) {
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
    let lines = numbers..=row.last_pressed(numbers);
    the_cells_at_the_ends_take_the_pointer(tour, name, (lines, &columns));
    a_cell_takes_a_value_by_the_pointer(tour, editor, (numbers, &columns));
}

/// A press on the first and on the last cell of a row, on its number and on each line down to its value, puts the cursor
/// in it.
fn the_cells_at_the_ends_take_the_pointer(
    tour: &mut UiTour,
    name: &str,
    (lines, columns): (RangeInclusive<u32>, &[u32]),
) {
    for column in [columns.first(), columns.last()].into_iter().flatten() {
        for line in lines.clone() {
            let pressed = press_cell(tour, (line, *column));
            tour.expect(
                pressed.has_cursor_at(*column),
                format!(
                    "a click on line {line} of {name}'s cell at {column} leaves the cursor at {:?}",
                    pressed.cursor
                ),
            );
        }
    }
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
    let before = drawn(tour);
    let value = before.last_pressed(line);
    let pressed = press_cell(tour, (value, column));
    match editor.row {
        EditedRow::Switches(_) | EditedRow::Bar => {
            tour.expect(
                pressed.has_changed_from(&before),
                format!("a click on {name}'s cell changes nothing"),
            );
        }
        EditedRow::Gauge(_) => {
            let set = press_cell(tour, (line + NEXT_LEVEL, column));
            tour.expect(
                set.has_changed_from(&pressed),
                format!("a click on {name}'s gauge changes nothing"),
            );
        }
        EditedRow::Amounts(_) | EditedRow::Slots => {
            tour.press(&[&DIGIT.to_string()]);
            let typed = drawn(tour);
            tour.expect(
                typed.has_changed_from(&pressed),
                format!("{DIGIT} typed in {name}'s cell a click is in changes nothing"),
            );
            if matches!(editor.row, EditedRow::Slots) {
                let blanked = press_cell_with_second(tour, (value, column));
                tour.expect(
                    !blanked.has_changed_from(&pressed),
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
        | UiFieldControl::PromptButton { .. }
        | UiFieldControl::OwnEditor
        | UiFieldControl::Steps { .. }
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

/// The first field of a kind on the pages of a set: its page, its tab and its label.
struct UiFirstField {
    address: PageAddress,
    tab: String,
    label: String,
}

/// The label of each field of the tab a window shows that can be changed, with its kind of control.
fn labels_by_kind(window: &UiWindow) -> Vec<(UiKindChanged, String)> {
    let labeled = |field: UiFieldDescription| Some((kind_changed(&field.control)?, field.label));
    changeable_fields(window).into_iter().filter_map(labeled).collect()
}

/// The first field of each kind of control on the pages of the tests' set, read from a window with no page drawn.
fn first_field_of_each_kind() -> BTreeMap<UiKindChanged, UiFirstField> {
    let mut window = test_window();
    let mut first = BTreeMap::new();
    // A change of the program's own settings is no step of Undo.
    let is_undone = |address: &PageAddress| !matches!(address, PageAddress::Global);
    for address in every_page_address().into_iter().filter(is_undone) {
        open_page(&mut window, &address);
        let tabs = details(&window).map(|page| page.tabs.labels).unwrap_or_default();
        for tab in tabs {
            click_tab(&mut window, &tab.title);
            for (kind, label) in labels_by_kind(&window) {
                first.entry(kind).or_insert_with(|| UiFirstField {
                    address: address.clone(),
                    tab: tab.title.clone(),
                    label,
                });
            }
        }
        if first.len() == KINDS_CHANGED {
            break;
        }
    }
    first
}

/// The first field of each kind of control on the pages, each changed by the pointer.
pub(crate) fn a_field_of_each_kind_is_changed_by_the_pointer(tour: &mut UiTour) {
    let first = first_field_of_each_kind();
    let kinds: Vec<&UiKindChanged> = first.keys().collect();
    tour.expect(kinds.len() == KINDS_CHANGED, format!("the pages show only {kinds:?}"));
    for (kind, UiFirstField { address, tab, label }) in &first {
        open(tour, address);
        tour.click(tab);
        match fields_shown(tour).into_iter().find(|field| field.label == *label) {
            Some(field) => a_field_takes_the_pointer(tour, &field, *kind),
            None => tour.fault(format!("{tab} shows no {label}")),
        }
    }
}

/// The fields of the tab the page shows that can be changed, each of a label no other on the tab has.
pub(crate) fn fields_shown(tour: &UiTour) -> Vec<UiFieldDescription> {
    tour.door_window(|window| changeable_fields(window))
}

/// The fields of the tab a window shows that can be changed, each of a label no other on the tab has.
fn changeable_fields(window: &UiWindow) -> Vec<UiFieldDescription> {
    let page = details(window);
    let fields: Vec<UiFieldDescription> =
        page.iter().flat_map(|page| page.column_fields().cloned()).collect();
    let labeled = |label: &str| fields.iter().filter(|field| field.label == label).count();
    let is_changed = |field: &&UiFieldDescription| {
        !field.is_locked && !field.has_no_effect && labeled(&field.label) == 1
    };
    fields.iter().filter(is_changed).cloned().collect()
}

/// The value a field shows, by its label.
pub(crate) fn value_of(tour: &mut UiTour, label: &str) -> UiValueShown {
    tour.ask(&UiDoorStep::Field { label: label.to_string() })
}

/// A field changed by the pointer, seen on the page and taken back by Undo.
fn a_field_takes_the_pointer(tour: &mut UiTour, field: &UiFieldDescription, kind: UiKindChanged) {
    let label = &field.label;
    let before = value_of(tour, label);
    close_what_opens_at(tour, |tour| change_by_pointer(tour, field, &before));
    let after = value_of(tour, label);
    tour.expect(after != before, format!("the pointer changes nothing in the {kind:?} {label}"));
    tour.press(&[UNDO]);
    let undone = value_of(tour, label);
    let is_undone = undone == before;
    tour.expect(
        is_undone,
        format!("Undo leaves the {kind:?} {label} at {undone:?}, not {before:?}"),
    );
}

/// The box Velocity opened by a click on its button under the piano roll of the first pattern with notes: the line of a
/// row of the box, and the first of its cells that a press switches; none where no pattern has such a cell.
fn cell_switched_by_a_press(tour: &mut UiTour, row: &str) -> Option<(u32, u32)> {
    let is_pattern =
        |page: &&PageAddress| matches!(page, PageAddress::Item { mode: SidebarMode::Patterns, .. });
    for address in every_page_address().iter().filter(is_pattern) {
        open(tour, address);
        let has_boxes =
            |window: &UiWindow| details(window).is_some_and(|page| !page.box_buttons.is_empty());
        if !tour.door_window(move |window| has_boxes(window)) {
            continue;
        }
        tour.click(RowSection::Velocity.label());
        let shown = drawn(tour);
        let named = |line: &String| line.trim_start().starts_with(row);
        let Some(line) = shown.lines.iter().position(named) else { continue };
        let is_switched = |tour: &mut UiTour, column: u32| {
            press_cell(tour, (line as u32, column)).lines.get(line) != shown.lines.get(line)
        };
        let (_, columns) = shown.cells();
        if let Some(column) = columns.into_iter().find(|column| is_switched(tour, *column)) {
            return Some((line as u32, column));
        }
    }
    None
}

/// The accent of a note of a pattern switched by a press on its cell in the box under the piano roll, and put back by a
/// second press.
pub(crate) fn a_step_is_changed_by_the_pointer(tour: &mut UiTour) {
    let accent = row_label(PatternRowWords::ACCENT);
    let Some((line, column)) = cell_switched_by_a_press(tour, accent) else {
        return tour.fault(format!("a press switches no cell of a pattern's row {accent}"));
    };
    let row = |lines: Vec<String>| lines.get(line as usize).cloned();
    let switched = row(drawn(tour).lines);
    let pressed_again = row(press_cell(tour, (line, column)).lines);
    tour.expect(pressed_again != switched, format!("a second press leaves {accent} {switched:?}"));
    tour.press(&[UNDO, UNDO]);
}

/// The words of the table's cells of the tab shown, as the page draws them.
fn page_text(tour: &mut UiTour) -> String {
    tour.stop_in_any_size().shown.text
}

/// The first cell of an instrument's table of fields given another choice by the pointer.
pub(crate) fn a_tables_cell_is_changed_by_the_pointer(tour: &mut UiTour) {
    tour.open_track_page(MATRIX_TRACK);
    tour.click(MATRIX_TAB);
    let cell = tour.door_window(|window| {
        details(window)?.table.as_ref()?.cells().next().map(|field| field.target)
    });
    let Some(cell) = cell else {
        tour.fault(format!("{MATRIX_TAB} shows no table"));
        return;
    };
    let before = page_text(tour);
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

/// The title of what is open over the page, a dropdown's the words of what it opened from.
fn title_over_page(tour: &mut UiTour) -> Option<String> {
    let shown: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    shown.map(|subwindow| subwindow.title)
}

/// A step, and what it opens over the page or over a window of settings closed again.
pub(crate) fn close_what_opens_at(tour: &mut UiTour, step: impl FnOnce(&mut UiTour)) {
    let before = title_over_page(tour);
    step(tour);
    if title_over_page(tour) != before {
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
            let other = rows.into_iter().rfind(|row| *row != shown);
            tour.click(&other.unwrap_or_default());
        }
        _ => {
            let _: Value = tour.ask(&UiDoorStep::DoubleClick { text: label });
            type_in_box(tour, field, before);
        }
    }
}
