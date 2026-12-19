// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Chords generator's progression editor as a person uses it: ENTER on Chords opens it on the first degree, a line
//! for each part of the chords; `[` and `]` step the cursor's part and digits type a degree or an inversion, each one
//! undo step; Down
//! moves to the next part; `Bksp` clears a part; a click on an accidental or an inversion opens its choices in the list
//! under the cell; Insert step puts in a chord; ENTER on a quality opens the Chord dialog
//! on the chord, which the chord follows and ESC puts back; Pick progression offers the named progressions in a tab for
//! each group and writes the one chosen.

use std::path::Path;

use llamatron_core::data::Data;
use llamatron_document::Document;
use llamatron_model::addresses::generator_address::GeneratorAddress;
use llamatron_model::file::constants::file_format::Accidental;
use llamatron_model::objects::generators::chords::{self, MSG_MODE_LABEL};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::progression::{
    qualities, ChordPart, ProgressionChord, NEW_CHORD,
};
use llamatron_model::objects::generators::ready_progressions::{
    ProgressionGroup, MSG_GOSPEL_PROGRESSION,
};
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::pages::pattern_rows::PatternRows;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::set_session::SetSession;

use crate::description::subwindow::UiSubwindowDescription;
use crate::testing::constants::{ADDED_GENERATOR, TEST_SET};
use crate::testing::live_pages::with_every_generator;
use crate::testing::{cell_dropdown, subwindow_tabs, UiDescriptionReader};
use crate::window::input::{
    UiClickCount, UiGridCell, UiPointerButton, UiPointerPress, UiUserInput,
};
use crate::window::UiWindow;

/// The keys of Undo, `[`, `]`, Insert step and Pick progression.
const UNDO_KEY: Key = Key::Control('z');
const STEP_UP_KEY: Key = Key::Character(']');
const STEP_DOWN_KEY: Key = Key::Character('[');
const INSERT_STEP_KEY: Key = Key::Character('i');
const PICK_PROGRESSION_KEY: Key = Key::Character('h');

/// The degrees the tests' chords stand on, the digit typed for the fifth, and the first chord's numeral as its cell
/// shows it, between spaces.
const SECOND: i64 = 2;
const FOURTH: i64 = 4;
const FIFTH: i64 = 5;
const FIFTH_KEY: Key = Key::Character('5');
const FIRST_NUMERAL: &str = " I ";
/// An inversion the tests type, with its digit, and the digit that types none.
const SECOND_INVERSION: i64 = 2;
const SECOND_INVERSION_KEY: Key = Key::Character('2');
const NO_INVERSION_KEY: Key = Key::Character('0');

/// The name of the Chords the tests edit.
fn chords_name() -> String {
    format!("{} {ADDED_GENERATOR}", generators::CHORDS)
}

/// A reader on the editor of a Chords' progression, its Mode made Progression and ENTER pressed on its Chords.
fn on_progression() -> UiDescriptionReader {
    let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let mut window = UiWindow::new(SetSession::new(with_every_generator(document)));
    let address = PageAddress::Item { mode: SidebarMode::Generators, name: chords_name() };
    assert!(window.open(address), "the Chords' page opens");
    let mut reader = UiDescriptionReader::of(window);
    reader.read();
    assert!(reader.move_to(MSG_MODE_LABEL), "the cursor reaches Mode");
    reader.press(STEP_DOWN_KEY);
    assert!(reader.move_to(chords::MSG_LABEL), "Progression shows Chords");
    reader.press(Key::Enter);
    let address = reader.window().page_address();
    assert!(matches!(address, PageAddress::OwnEditor(_)), "ENTER opens the editor");
    reader
}

/// The Chords' progression as it plays.
fn progression(reader: &UiDescriptionReader) -> Vec<ProgressionChord> {
    let entry = GENERATOR_REGISTRY.iter().find(|entry| entry.name == generators::CHORDS);
    let section = entry.expect("the Chords' kind").section;
    let address = GeneratorAddress::Named { section, name: chords_name() };
    let settings = address.settings(reader.window().session.document.scope()).expect("it is there");
    chords::progression(&settings)
}

/// The line of the editor's drawing under a label.
fn line(reader: &UiDescriptionReader, label: &str) -> String {
    let grid = reader.details().and_then(|page| page.grid.clone()).expect("the editor's drawing");
    let is_label = |character: &char| character.is_alphanumeric() || label.starts_with(*character);
    let labeled = |line: &&String| {
        let from_label: String =
            line.chars().skip_while(|character| !is_label(character)).collect();
        from_label.starts_with(label)
    };
    let found = grid.drawing.lines.iter().find(labeled);
    found.cloned().unwrap_or_else(|| panic!("no line labeled {label}: {:?}", grid.drawing.lines))
}

/// The progression's first chord on a degree, naming nothing else.
fn first_on(degree: i64) -> ProgressionChord {
    ProgressionChord { degree, ..NEW_CHORD }
}

#[test]
fn enter_on_chords_opens_its_editor_on_the_first_degree_with_a_line_for_each_part() {
    let reader = on_progression();
    assert_eq!(progression(&reader), vec![first_on(1)], "opening it writes nothing");
    for part in ChordPart::ALL {
        let _ = line(&reader, part.label());
    }
    assert!(
        line(&reader, ChordPart::Degree.label()).contains(FIRST_NUMERAL),
        "the first chord's numeral"
    );
}

#[test]
fn brackets_step_a_degree_and_a_digit_types_one_each_one_undo_step() {
    let mut reader = on_progression();
    reader.press(STEP_UP_KEY);
    assert_eq!(progression(&reader), vec![first_on(SECOND)]);
    reader.press(FIFTH_KEY);
    assert_eq!(progression(&reader), vec![first_on(FIFTH)]);
    reader.press(UNDO_KEY);
    assert_eq!(progression(&reader), vec![first_on(SECOND)], "the digit is one undo step");
}

#[test]
fn down_moves_to_the_accidental_whose_brackets_step_it_round_and_bksp_clears_it() {
    let mut reader = on_progression();
    reader.press(Key::Down);
    reader.press(STEP_DOWN_KEY);
    let flat = ProgressionChord { accidental: Some(Accidental::FLAT.to_string()), ..first_on(1) };
    assert_eq!(progression(&reader), vec![flat], "round from none to the last");
    reader.press(Key::Backspace);
    assert_eq!(progression(&reader), vec![first_on(1)]);
}

/// The part of the chords the editor's cursor stands on.
fn cursor_part(reader: &UiDescriptionReader) -> Option<ChordPart> {
    ChordPart::on_line(reader.window().session.navigation.trail().top().editor_place.line)
}

#[test]
fn a_digit_typed_on_the_inversion_chooses_it_and_0_chooses_none_each_one_undo_step() {
    let mut reader = on_progression();
    for _ in ChordPart::ALL {
        if cursor_part(&reader) == Some(ChordPart::Inversion) {
            break;
        }
        reader.press(Key::Down);
    }
    assert_eq!(cursor_part(&reader), Some(ChordPart::Inversion), "Down reaches the inversion");
    reader.press(SECOND_INVERSION_KEY);
    let inverted = ProgressionChord { inversion: Some(SECOND_INVERSION), ..first_on(1) };
    assert_eq!(progression(&reader), vec![inverted.clone()]);
    reader.press(NO_INVERSION_KEY);
    assert_eq!(progression(&reader), vec![first_on(1)], "0 is no inversion");
    reader.press(UNDO_KEY);
    assert_eq!(progression(&reader), vec![inverted], "the digit is one undo step");
}

/// A press of the main button on the first chord's cell of a part's line, once or twice.
fn click_first_chords_part(
    reader: &mut UiDescriptionReader,
    part: ChordPart,
    clicks: UiClickCount,
) {
    let grid = reader.details().and_then(|page| page.grid.clone()).expect("the editor's drawing");
    let part_line = line(reader, part.label());
    let at_line = grid.drawing.lines.iter().position(|each| *each == part_line);
    let at_line = at_line.expect("the part's line is drawn") as u32;
    let degrees = line(reader, ChordPart::Degree.label());
    let numeral = degrees.find(FIRST_NUMERAL).expect("the first chord's numeral");
    let column = degrees[..numeral].chars().count() as u32 + 1;
    let target = grid.target.expect("the drawing is a target");
    let cell = Some(UiGridCell::new(at_line, column));
    let button = UiPointerButton::Main;
    reader.send(UiUserInput::Pointer(UiPointerPress { target, button, clicks, cell }));
}

/// A choice of a part as its row in the list under the cell shows it, as a pattern's row of the part shows it.
fn shown_choice(part: ChordPart, choice: &Data) -> String {
    PatternRows::value_shown(part.pattern_row(), Some(choice))
}

/// One click on a chord's accidental moves the cursor there and opens its choices in the list under the cell, none
/// first, changing nothing (6109 A); the choice clicked is written, one undo step.
#[test]
fn a_click_on_the_accidental_opens_its_choices_under_the_cell_and_writes_the_one_clicked() {
    let mut reader = on_progression();
    click_first_chords_part(&mut reader, ChordPart::Accidental, UiClickCount::Single);
    assert_eq!(cursor_part(&reader), Some(ChordPart::Accidental), "the cursor moves there");
    assert_eq!(progression(&reader), vec![first_on(1)], "nothing changes until a choice is made");
    let rows = cell_dropdown(reader.window()).expect("the list stands under the cell");
    assert_eq!(rows.len(), ChordPart::Accidental.choices().len() + 1, "none, then each choice");
    let flat = shown_choice(ChordPart::Accidental, &Data::text(Accidental::FLAT));
    assert!(reader.click_subwindow_row(&flat), "flat is offered");
    let flat_chord =
        ProgressionChord { accidental: Some(Accidental::FLAT.to_string()), ..first_on(1) };
    assert_eq!(progression(&reader), vec![flat_chord]);
    assert!(cell_dropdown(reader.window()).is_none(), "the list closes once chosen");
    reader.press(UNDO_KEY);
    assert_eq!(progression(&reader), vec![first_on(1)], "one undo step");
}

/// Two clicks on a chord's inversion leave its choices open in the list under the cell, the second click let be, and
/// the inversion clicked is written.
#[test]
fn a_double_click_on_the_inversion_leaves_its_choices_open_and_writes_the_one_clicked() {
    let mut reader = on_progression();
    click_first_chords_part(&mut reader, ChordPart::Inversion, UiClickCount::Single);
    click_first_chords_part(&mut reader, ChordPart::Inversion, UiClickCount::Double);
    let rows = cell_dropdown(reader.window()).expect("the list stands open under the cell");
    assert_eq!(rows.len(), ChordPart::Inversion.choices().len() + 1, "none, then each choice");
    let second = shown_choice(ChordPart::Inversion, &Data::whole(SECOND_INVERSION));
    assert!(reader.click_subwindow_row(&second), "the second inversion is offered");
    let inverted = ProgressionChord { inversion: Some(SECOND_INVERSION), ..first_on(1) };
    assert_eq!(progression(&reader), vec![inverted]);
}

#[test]
fn insert_step_puts_in_a_chord_on_the_first_degree() {
    let mut reader = on_progression();
    reader.press(STEP_UP_KEY);
    reader.press(INSERT_STEP_KEY);
    assert_eq!(progression(&reader), vec![first_on(1), first_on(SECOND)]);
}

#[test]
fn enter_on_a_quality_opens_the_chord_dialog_the_chord_follows_and_esc_puts_it_back() {
    let mut reader = on_progression();
    reader.press(Key::Down);
    reader.press(Key::Down);
    reader.press(Key::Enter);
    let is_open = matches!(reader.window().subwindow(), UiSubwindowDescription::Open { .. });
    assert!(is_open, "ENTER opens the Chord dialog");
    reader.press(Key::Down);
    let first = qualities()[0].to_string();
    let chosen = ProgressionChord { quality: Some(first), ..first_on(1) };
    assert_eq!(progression(&reader), vec![chosen], "the chord follows the choice");
    reader.press(Key::Escape);
    assert_eq!(progression(&reader), vec![first_on(1)], "ESC puts it back");
}

#[test]
fn pick_progression_offers_every_named_progression_in_its_groups_tab_and_writes_the_one_chosen() {
    let mut reader = on_progression();
    reader.press(PICK_PROGRESSION_KEY);
    let titles: Vec<String> =
        ProgressionGroup::ALL.iter().map(|group| group.label().to_string()).collect();
    for group in ProgressionGroup::ALL {
        assert!(reader.click_subwindow_tab(group.label()), "a tab for {}", group.label());
        let tabs = reader.subwindow().map(subwindow_tabs).unwrap_or_default();
        assert_eq!(tabs, (titles.clone(), Some(group.label().to_string())));
        let shown: Vec<String> =
            group.progressions().iter().map(|ready| ready.shown.to_string()).collect();
        assert_eq!(reader.subwindow_rows(), shown, "{}", group.label());
    }
    assert!(reader.click_subwindow_row(MSG_GOSPEL_PROGRESSION), "the progression is chosen");
    let degrees: Vec<i64> = progression(&reader).iter().map(|chord| chord.degree).collect();
    assert_eq!(degrees, vec![1, FOURTH, 1, FIFTH], "I IV I V");
    reader.press(UNDO_KEY);
    assert_eq!(progression(&reader), vec![first_on(1)], "one undo step puts it back");
}
