// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A groove's page as a person uses it, its cells' own editor: a new groove's page says how long a cell is over its
//! cells' amounts; `[` and `]` step the cursor's amount and digits type it; Cell length makes the cells the next length,
//! after the longest the shortest, and `Bksp` puts the length back; Insert step and Remove step put in and take out a
//! cell; a factory groove's page says it cannot be changed and takes no edit; and cells too many for the glass's width
//! show those around the cursor.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::groove::{CELLS, CELL_LENGTH, MAX_GROOVE_AMOUNT};
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::text::messages::MSG_FACTORY_GROOVE_NOTE;
use llamatron_strings::text::window::ActionTitle;

use crate::testing::constants::{ADD_KEY, GROOVES_MODE_KEY};
use crate::testing::roll::glass_of;
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::input::{UiGlassRoom, UiUserInput};

/// The keys `[`, `]`, Cell length, Insert step, Remove step, Undo and End.
const STEP_DOWN_KEY: Key = Key::Character('[');
const STEP_UP_KEY: Key = Key::Character(']');
const CELL_LENGTH_KEY: Key = Key::Character('s');
const INSERT_STEP_KEY: Key = Key::Character('i');
const REMOVE_STEP_KEY: Key = Key::Character('d');
const UNDO_KEY: Key = Key::Control('z');
/// How many cells a new groove has, and how long each is.
const NEW_CELLS: usize = 16;
const NEW_CELL_LENGTH: &str = "1/16";
/// The lengths Cell length steps a new groove's cells through, after its own: longer, the longest, then the shortest.
const NEXT_LENGTHS: [&str; 3] = ["1/8", "1/4", "1/32"];
/// A factory groove, which cannot be changed.
const FACTORY_GROOVE: &str = "swing 54";
/// How its page says how long its cells are.
const FACTORY_CELL_REMARK: &str = "Each cell is 1/16 of a whole note.";
/// How many of the factory groove's note's first words are looked for, and the gap between words.
const NOTE_WORDS: usize = 3;
const WORD_GAP: &str = " ";
/// The first cell's number.
const FIRST_CELL: usize = 1;
/// A glass too narrow for a new groove's every cell.
const NARROW: UiGlassRoom = glass_of(40, 60);

/// A cell's number as the line of the cells' numbers shows it, between spaces.
fn shown_number(number: usize) -> String {
    format!("{WORD_GAP}{number}{WORD_GAP}")
}

/// A reader on a new groove's page, added from the Grooves mode's list, which gives the keys to the page.
pub(super) fn on_new_groove() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.press(GROOVES_MODE_KEY);
    reader.press(ADD_KEY);
    assert!(
        matches!(
            reader.window().page_address(),
            PageAddress::Item { mode: SidebarMode::Grooves, .. }
        ),
        "Add opens the new groove's page"
    );
    assert_eq!(
        reader.window().session.navigation.region(),
        KeyRegion::Page,
        "the keys on the page"
    );
    reader
}

/// The name of the groove whose page is open.
fn groove_name(reader: &UiDescriptionReader) -> String {
    match reader.window().page_address() {
        PageAddress::Item { name, .. } => name.clone(),
        address => panic!("a groove's page, not {address:?}"),
    }
}

/// The groove's cells' amounts and their length as the set holds them.
fn held(reader: &UiDescriptionReader) -> (Vec<i64>, String) {
    let name = groove_name(reader);
    let setlist = reader.window().session.document.setlist();
    let groove = setlist.groove(&name).expect("the set's own groove");
    (groove.get(&CELLS), groove.get(&CELL_LENGTH).to_string())
}

/// The editor's drawing, a line each.
fn drawing(reader: &UiDescriptionReader) -> Vec<String> {
    reader.details().and_then(|page| page.grid.clone()).expect("the groove's drawing").drawing.lines
}

#[test]
fn a_new_grooves_page_says_how_long_a_cell_is_over_its_cells_amounts() {
    let reader = on_new_groove();
    let lines = drawing(&reader);
    assert!(lines.iter().any(|line| line.contains(NEW_CELL_LENGTH)), "{lines:?}");
    assert!(
        lines.iter().any(|line| line.contains(&NEW_CELLS.to_string())),
        "every cell: {lines:?}"
    );
    assert_eq!(reader.window().availability(Command::CellLength), Availability::Enabled);
}

#[test]
fn brackets_step_the_cursors_amount_and_digits_type_it_within_its_limits() {
    let mut reader = on_new_groove();
    reader.press(STEP_UP_KEY);
    assert_eq!(held(&reader).0[0], 1);
    reader.press(STEP_DOWN_KEY);
    reader.press(STEP_DOWN_KEY);
    assert_eq!(held(&reader).0[0], -1, "below zero");
    reader.press(STEP_UP_KEY);
    let typed = MAX_GROOVE_AMOUNT.to_string();
    for digit in typed.chars() {
        reader.press(Key::Character(digit));
    }
    assert_eq!(held(&reader).0[0], MAX_GROOVE_AMOUNT, "two digits make one amount");
    reader.press(UNDO_KEY);
    assert_eq!(held(&reader).0[0], 0, "undone as one step, back to the amount before");
}

#[test]
fn cell_length_makes_the_cells_the_next_length_after_the_longest_the_shortest_and_bksp_puts_it_back(
) {
    let mut reader = on_new_groove();
    for length in NEXT_LENGTHS {
        reader.press(CELL_LENGTH_KEY);
        assert_eq!(held(&reader).1, length);
        assert!(drawing(&reader).iter().any(|line| line.contains(length)), "the remark says it");
    }
    reader.press(Key::Backspace);
    assert_eq!(held(&reader).1, NEW_CELL_LENGTH, "Bksp puts the length a groove leaves out back");
}

#[test]
fn insert_step_puts_in_a_cell_of_no_amount_and_remove_step_takes_one_out() {
    let mut reader = on_new_groove();
    reader.press(STEP_UP_KEY);
    reader.press(INSERT_STEP_KEY);
    let (first, second) = (held(&reader).0[0], held(&reader).0[1]);
    assert_eq!((first, second), (0, 1), "the new cell before the cursor's");
    assert_eq!(held(&reader).0.len(), NEW_CELLS + 1);
    reader.press(REMOVE_STEP_KEY);
    assert_eq!(held(&reader).0.len(), NEW_CELLS);
}

#[test]
fn a_factory_grooves_page_says_it_cannot_be_changed_and_takes_no_edit() {
    let mut window = test_window();
    let address =
        PageAddress::Item { mode: SidebarMode::Grooves, name: FACTORY_GROOVE.to_string() };
    assert!(window.open(address), "the factory groove's page opens");
    let mut reader = UiDescriptionReader::of(window);
    let before = drawing(&reader);
    let words: Vec<&str> = MSG_FACTORY_GROOVE_NOTE.split_whitespace().take(NOTE_WORDS).collect();
    for note in [words.join(WORD_GAP).as_str(), FACTORY_CELL_REMARK] {
        assert!(before.iter().any(|line| line.contains(note)), "{note}: {before:?}");
    }
    for key in [STEP_UP_KEY, CELL_LENGTH_KEY, Key::Backspace, INSERT_STEP_KEY] {
        reader.press(key);
    }
    assert_eq!(drawing(&reader), before, "nothing changed");
}

/// A factory groove's page offers none of a groove's edits in its legend, since none of them works there.
#[test]
fn a_factory_grooves_legend_offers_no_edit() {
    let mut window = test_window();
    let address =
        PageAddress::Item { mode: SidebarMode::Grooves, name: FACTORY_GROOVE.to_string() };
    assert!(window.open(address), "the factory groove's page opens");
    let reader = UiDescriptionReader::of(window);
    for title in [ActionTitle::INSERT_STEP, ActionTitle::REMOVE_STEP, ActionTitle::CELL_LENGTH] {
        assert!(!reader.is_shown(title), "the legend offers no {title}");
    }
}

#[test]
fn cells_too_many_for_the_width_show_those_around_the_cursor() {
    let mut reader = on_new_groove();
    reader.send(UiUserInput::Room(NARROW));
    let (first_cell, last_cell) = (shown_number(FIRST_CELL), shown_number(NEW_CELLS));
    let numbers = |reader: &UiDescriptionReader| {
        let lines = drawing(reader);
        lines.into_iter().find(|line| line.contains(&first_cell) || line.contains(&last_cell))
    };
    let first = numbers(&reader).expect("the cells' numbers");
    assert!(first.contains(&first_cell) && !first.contains(&last_cell), "{first}");
    reader.press(Key::End);
    let last = numbers(&reader).expect("the cells' numbers");
    assert!(last.contains(&last_cell) && !last.contains(&first_cell), "{last}");
    let narrow = NARROW;
    assert!(drawing(&reader)
        .iter()
        .all(|line| line.chars().count() <= usize::from(narrow.columns)));
}
