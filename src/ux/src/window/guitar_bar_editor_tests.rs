// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An Accompaniment's bar editor as a person uses it: ENTER on Bar opens it on the folk strum, its remark naming the
//! cell and the line under it the cursor's cell's stroke; `[` and `]` step a cell's stroke round the strokes; Space
//! accents a cell as one undo step, and a click on the cursor's cell does the same; Insert step puts in a cell playing
//! nothing; Cell length makes the cells the next length, after the last the first; Ready-made bar writes the bar chosen
//! from every ready-made bar, each offered once, by name.

use std::path::Path;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kinds::time::Time;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_document::Document;
use llamatron_model::addresses::generator_address::GeneratorAddress;
use llamatron_model::objects::choices::guitar_stroke::GuitarStroke;
use llamatron_model::objects::generators::accompaniment::{
    self, CELL, CELL_LENGTHS, MSG_BAR_LABEL,
};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::ready_bars::{DEFAULT_READY_BAR, READY_BARS};
use llamatron_model::objects::generators::registry::GeneratorEntry;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::set_session::SetSession;
use llamatron_strings::labels::{MSG_DADGAD_STRUM, MSG_OPEN_D_STRUM, MSG_OPEN_G_STRUM};

use crate::testing::constants::{ADDED_GENERATOR, TEST_SET};
use crate::testing::live_pages::with_every_generator;
use crate::testing::UiDescriptionReader;
use crate::window::input::{
    UiClickCount, UiGridCell, UiPointerButton, UiPointerPress, UiUserInput,
};
use crate::window::UiWindow;

/// The lines of the editor's drawing: the remark, the cursor's cell's note under it, the cells' numbers, and the
/// strokes over the accents.
const REMARK_LINE: usize = 0;
const NOTE_LINE: usize = 1;
const NUMBERS_LINE: usize = 3;
const STROKES_LINE: usize = 5;
/// The first cell's number as the line of the cells' numbers shows it, between spaces.
const FIRST_CELL_NUMBER: &str = " 1 ";
/// The length each cell of the folk strum lasts, as its remark names it.
const FOLK_STRUM_CELL: Time = Time::whole_notes(1, 8);
/// The keys of Undo, `]` and Insert step.
const UNDO_KEY: Key = Key::Control('z');
const STEP_UP_KEY: Key = Key::Character(']');
const STEP_DOWN_KEY: Key = Key::Character('[');
const INSERT_STEP_KEY: Key = Key::Character('i');
/// The keys of Cell length and Ready-made bar.
const CELL_LENGTH_KEY: Key = Key::Character('s');
const READY_MADE_KEY: Key = Key::Character('r');

/// The presets that share the folk strum's bar, which is offered once, by its own name.
const SHARING_A_BAR: [&str; 3] = [MSG_OPEN_G_STRUM, MSG_OPEN_D_STRUM, MSG_DADGAD_STRUM];

/// The name of the Accompaniment the tests edit.
fn accompaniment_name() -> String {
    format!("{} {ADDED_GENERATOR}", generators::ACCOMPANIMENT)
}

/// A reader on the editor of an Accompaniment's bar, opened by ENTER on the field.
fn on_bar() -> UiDescriptionReader {
    let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let mut window = UiWindow::new(SetSession::new(with_every_generator(document)));
    let address = PageAddress::Item { mode: SidebarMode::Generators, name: accompaniment_name() };
    assert!(window.open(address), "the Accompaniment's page opens");
    let mut reader = UiDescriptionReader::of(window);
    reader.read();
    assert!(reader.move_to(MSG_BAR_LABEL), "the cursor reaches Bar");
    reader.press(Key::Enter);
    assert!(
        matches!(reader.window().page_address(), PageAddress::OwnEditor(_)),
        "ENTER opens the editor"
    );
    reader
}

/// The Accompaniment's settings as the set holds them.
fn settings(reader: &UiDescriptionReader) -> GeneratorSettings {
    let entry = GeneratorEntry::of_kind(generators::ACCOMPANIMENT);
    let section = entry.expect("the Accompaniment's kind").section;
    let address = GeneratorAddress::Named { section, name: accompaniment_name() };
    address.settings(reader.window().session.document.scope()).expect("it is there")
}

/// The strokes of the Accompaniment's bar and whether each is accented, as it plays them.
fn played(reader: &UiDescriptionReader) -> Vec<(GuitarStroke, bool)> {
    let settings = settings(reader);
    accompaniment::bar(&settings).into_iter().zip(accompaniment::accents(&settings)).collect()
}

/// How long each cell of the Accompaniment's bar lasts.
fn cell(reader: &UiDescriptionReader) -> Time {
    settings(reader).get(&CELL)
}

/// The folk strum's strokes and accents, which the bar plays where it writes none.
fn folk_strum() -> Vec<(GuitarStroke, bool)> {
    let strokes = DEFAULT_READY_BAR.strokes.iter().filter_map(|word| GuitarStroke::from_word(word));
    strokes.zip(DEFAULT_READY_BAR.accents.iter().copied()).collect()
}

/// A line of the editor's drawing.
fn line(reader: &UiDescriptionReader, line: usize) -> String {
    let grid = reader.details().and_then(|page| page.grid.clone()).expect("the editor's drawing");
    grid.drawing.lines[line].clone()
}

/// A click of the main button on the first cell's stroke.
fn click_first_cell(reader: &mut UiDescriptionReader) {
    let numbers = line(reader, NUMBERS_LINE);
    let at = numbers.find(FIRST_CELL_NUMBER).expect("the first cell's number");
    let column = u32::try_from(numbers[..=at].chars().count()).expect("a column");
    let target = reader.details().and_then(|page| page.grid.as_ref()?.target).expect("a target");
    let line = u32::try_from(STROKES_LINE).expect("a line");
    let cell = Some(UiGridCell::new(line, column));
    let (button, clicks) = (UiPointerButton::Main, UiClickCount::Single);
    reader.send(UiUserInput::Pointer(UiPointerPress { target, button, clicks, cell }));
}

#[test]
fn enter_on_bar_opens_its_editor_on_the_folk_strum_naming_its_cell_and_the_first_cells_stroke() {
    let reader = on_bar();
    let (first, _) = folk_strum()[0];
    let shown = FOLK_STRUM_CELL.shown();
    assert!(line(&reader, REMARK_LINE).contains(&shown), "{}", line(&reader, REMARK_LINE));
    assert!(line(&reader, NOTE_LINE).contains(first.shown_name()), "{}", line(&reader, NOTE_LINE));
    assert!(line(&reader, STROKES_LINE).contains(&first.mark()), "{}", line(&reader, STROKES_LINE));
    assert_eq!(played(&reader), folk_strum(), "opening it writes nothing");
}

#[test]
fn brackets_step_a_cells_stroke_round_the_strokes_its_accents_written_with_it() {
    let mut reader = on_bar();
    let mut expected = folk_strum();
    reader.press(STEP_UP_KEY);
    expected[0].0 = expected[0].0.cycle(1);
    assert_eq!(played(&reader), expected);
    let steps_down = 2;
    for _ in 0..steps_down {
        reader.press(STEP_DOWN_KEY);
    }
    expected[0].0 = expected[0].0.cycle(-steps_down);
    assert_eq!(played(&reader), expected);
    let shown = line(&reader, NOTE_LINE);
    assert!(shown.contains(expected[0].0.shown_name()), "the note follows the stroke: {shown}");
}

#[test]
fn space_accents_a_cell_as_one_undo_step_and_a_click_on_the_cursors_cell_does_the_same() {
    let mut reader = on_bar();
    let mut expected = folk_strum();
    reader.press(Key::Space);
    expected[0].1 = !expected[0].1;
    assert_eq!(played(&reader), expected);
    reader.press(UNDO_KEY);
    assert_eq!(played(&reader), folk_strum(), "the accent is one undo step");
    click_first_cell(&mut reader);
    assert_eq!(played(&reader), expected, "a click on the cursor's cell accents it");
}

#[test]
fn cell_length_makes_the_bars_cells_the_next_length_after_the_last_the_first() {
    let mut reader = on_bar();
    let at = CELL_LENGTHS
        .iter()
        .position(|length| *length == FOLK_STRUM_CELL)
        .expect("the folk strum's cell is one of the lengths");
    for step in 1..=CELL_LENGTHS.len() {
        reader.press(CELL_LENGTH_KEY);
        let expected = CELL_LENGTHS[(at + step) % CELL_LENGTHS.len()];
        assert_eq!(cell(&reader), expected);
        let shown = expected.shown();
        assert!(line(&reader, REMARK_LINE).contains(&shown), "{}", line(&reader, REMARK_LINE));
    }
    assert_eq!(played(&reader), folk_strum(), "the strokes stay as they are");
}

#[test]
fn ready_made_bar_offers_every_ready_made_bar_and_writes_the_one_chosen_as_one_undo_step() {
    let mut reader = on_bar();
    reader.press(READY_MADE_KEY);
    let mut shown: Vec<&str> = READY_BARS.iter().map(|ready| ready.shown).collect();
    shown.retain(|name| !SHARING_A_BAR.contains(name));
    shown.sort_by_key(|name| name.to_lowercase());
    assert_eq!(reader.subwindow_rows(), shown);
    let chosen = READY_BARS.last().expect("ready-made bars");
    assert!(reader.click_subwindow_row(chosen.shown), "the bar is chosen");
    let strokes = chosen.strokes.iter().filter_map(|word| GuitarStroke::from_word(word));
    let expected: Vec<_> = strokes.zip(chosen.accents.iter().copied()).collect();
    assert_eq!(played(&reader), expected);
    assert_eq!(cell(&reader), chosen.cell);
    reader.press(UNDO_KEY);
    assert_eq!(played(&reader), folk_strum(), "one undo step puts the bar back");
    assert_eq!(cell(&reader), FOLK_STRUM_CELL);
}

#[test]
fn insert_step_puts_in_a_cell_playing_nothing() {
    let mut reader = on_bar();
    reader.press(INSERT_STEP_KEY);
    let mut expected = folk_strum();
    expected.insert(0, (GuitarStroke::Nothing, false));
    assert_eq!(played(&reader), expected);
}
