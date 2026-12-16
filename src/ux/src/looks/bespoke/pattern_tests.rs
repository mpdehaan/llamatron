// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page on the wizard's song: its tabs by its kind, Details's fields, Tab going round the tabs, and the
//! steps' sections opened and closed, each heading standing in the box.

use llamatron_document::testing::fixtures;
use llamatron_document::Document;
use llamatron_drawing::boxes::Weight;
use llamatron_drawing::frame::Frame;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_session::input::key::Key;
use llamatron_session::set_session::SetSession;
use llamatron_strings::text::labels::{
    PageName, MSG_DIRECTION_LABEL, MSG_ENTRY_SIZE_LABEL, MSG_NAME_LABEL, MSG_STEP_SIZE_LABEL,
    MSG_TIME_SIGNATURE_LABEL,
};
use llamatron_strings::text::window::MSG_WINDOW_GRID_TAB;

use super::*;
use crate::description::grid::UiGridMark;
use crate::description::subwindow::UiSubwindowDescription;
use crate::testing::constants::WIZARD_SEED;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::UiWindow;

fn wizard_song() -> Document {
    fixtures::wizard_song(fixtures::arena_rock(), WIZARD_SEED)
}

/// The window on a song, the sidebar on its Patterns mode.
fn on_patterns(document: Document) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::of(UiWindow::new(SetSession::new(document)));
    assert!(reader.click_mode(PageName::PATTERNS));
    reader
}

/// A pattern's page opened from the sidebar's Patterns list by a double click on its name.
fn open_pattern(reader: &mut UiDescriptionReader, name: &str) {
    assert!(reader.click(name, UiClickCount::Double), "the sidebar lists {name}");
}

/// The window on the wizard's song, a pattern's page open from the sidebar's Patterns mode.
fn on_pattern(name: &str) -> UiDescriptionReader {
    let mut reader = on_patterns(wizard_song());
    open_pattern(&mut reader, name);
    reader
}

/// A pattern's page opens on Details, its name and its size first, then its settings.
#[test]
fn a_patterns_details_show_its_name_and_size_first_then_its_settings() {
    let document = wizard_song();
    let name = document.setlist().names_of(SetSectionWords::PATTERNS).swap_remove(0);
    let reader = on_pattern(&name);
    let pattern = document.setlist().pattern(&name).expect("the set's pattern");
    let labels: Vec<String> =
        reader.details().expect("a page").fields().map(|field| field.label.clone()).collect();
    let first = [MSG_NAME_LABEL, ActionTitle::SIZE, MSG_STEP_SIZE_LABEL, MSG_TIME_SIGNATURE_LABEL];
    assert_eq!(labels[..first.len()], first);
    assert!(labels.iter().any(|label| label == MSG_ENTRY_SIZE_LABEL));
    assert!(labels.iter().any(|label| label == MSG_DIRECTION_LABEL));
    assert_eq!(reader.value(ActionTitle::SIZE), Some(pattern.step_count().to_string().as_str()));
}

/// A setting on Details changes the pattern as one undo step; Size's `[` adds a step; ENTER on Name renames it.
#[test]
fn details_fields_change_the_pattern_its_size_and_its_name() {
    let document = wizard_song();
    let name = document.setlist().names_of(SetSectionWords::PATTERNS).swap_remove(0);
    let mut reader = on_pattern(&name);
    let steps = reader.value(ActionTitle::SIZE).and_then(|text| text.parse::<usize>().ok());
    assert!(reader.move_to(ActionTitle::SIZE));
    reader.press(Key::Character(']'));
    let grown = reader.value(ActionTitle::SIZE).and_then(|text| text.parse::<usize>().ok());
    assert_eq!(grown, steps.map(|steps| steps + 1));
    assert!(reader.move_to(MSG_DIRECTION_LABEL));
    let before = reader.value(MSG_DIRECTION_LABEL).map(str::to_string);
    reader.press(Key::Character(']'));
    assert_ne!(reader.value(MSG_DIRECTION_LABEL).map(str::to_string), before);
    assert!(reader.move_to(MSG_NAME_LABEL));
    reader.press(Key::Enter);
    let is_asked = matches!(reader.subwindow(), Some(UiSubwindowDescription::Open { .. }));
    assert!(is_asked, "ENTER asks the new name");
    reader.press(Key::Escape);
}

/// A pattern's steps open with the sections the text UI opens at the start; a click on a closed one's heading opens it,
/// ENTER closes it and opens it again, and a second click closes it, the page keeping what is open while it stays open.
#[test]
fn a_click_or_enter_on_a_section_of_a_patterns_steps_opens_and_closes_it() {
    let document = wizard_song();
    let setlist = document.setlist();
    let is_melodic =
        |name: &String| setlist.pattern(name).is_some_and(|pattern| !pattern.is_drum());
    let names = document.setlist().names_of(SetSectionWords::PATTERNS);
    let name = names.into_iter().find(is_melodic).expect("a melodic pattern");
    let mut reader = on_pattern(&name);
    assert!(reader.click(MSG_WINDOW_GRID_TAB, UiClickCount::Single));
    let is_open = |reader: &UiDescriptionReader, title: &str| {
        let sections = reader.details().map(|page| page.sections.clone()).unwrap_or_default();
        sections.iter().find(|section| section.title == title).map(|section| section.is_open)
    };
    let (opened, closed) = ("Basics", "Chord");
    assert_eq!(is_open(&reader, opened), Some(true));
    assert_eq!(is_open(&reader, closed), Some(false));
    assert!(reader.click(closed, UiClickCount::Single));
    assert_eq!(is_open(&reader, closed), Some(true), "a click opens {closed}");
    reader.press(Key::Enter);
    assert_eq!(is_open(&reader, closed), Some(false), "ENTER closes {closed}");
    reader.press(Key::Enter);
    assert_eq!(is_open(&reader, closed), Some(true), "ENTER opens {closed}");
    assert!(reader.click(closed, UiClickCount::Single));
    assert_eq!(is_open(&reader, closed), Some(false), "a second click closes {closed}");
}

/// Every heading of every pattern's steps stands in the box: its line carries the box's side at its left and at its
/// right end, closed and open alike (the user, 2026-12-14): as the page opens, then flipped by a click on the heading,
/// which ENTER flips back.
#[test]
fn every_section_heading_of_the_steps_carries_the_boxs_sides_closed_and_open() {
    let document = wizard_song();
    let names = document.setlist().names_of(SetSectionWords::PATTERNS);
    let mut reader = on_patterns(document);
    let side = Frame::new(Weight::Light).bar();
    let sections = |reader: &UiDescriptionReader| {
        reader.details().map(|page| page.sections.clone()).unwrap_or_default()
    };
    for name in names {
        open_pattern(&mut reader, &name);
        if !reader.click(MSG_WINDOW_GRID_TAB, UiClickCount::Single) {
            continue;
        }
        for section in sections(&reader) {
            let check_heading = |reader: &UiDescriptionReader| {
                let shown = sections(reader).into_iter().find(|each| each.title == section.title);
                let shown = shown.expect("the section stays");
                let at = format!("{name}: {} ({})", shown.title, shown.is_open);
                assert!(shown.line.starts_with(side), "{at} has no left side: {:?}", shown.line);
                assert!(shown.line.ends_with(side), "{at} has no right side: {:?}", shown.line);
            };
            check_heading(&reader);
            assert!(reader.click(&section.title, UiClickCount::Single));
            check_heading(&reader);
            reader.press(Key::Enter);
        }
    }
}

/// On every pattern's Grid, a cell that can hold no value there, such as a rest's octave, is filled as blocked with no
/// mark drawn in it, the tracker's mark left out; and the wizard's songs have such cells.
#[test]
fn a_cell_that_holds_no_value_is_filled_with_no_mark() {
    let document = wizard_song();
    let names = document.setlist().names_of(SetSectionWords::PATTERNS);
    let mut reader = on_patterns(document);
    let mut blocked = 0;
    for name in names {
        open_pattern(&mut reader, &name);
        if !reader.click(MSG_WINDOW_GRID_TAB, UiClickCount::Single) {
            continue;
        }
        let page = reader.details().cloned().expect("the pattern's page");
        let grids = page.grid.iter().chain(page.sections.iter().map(|section| &section.grid));
        for grid in grids {
            for span in grid.marked(UiGridMark::Blocked) {
                let line =
                    grid.lines.get(span.line as usize).map(String::as_str).unwrap_or_default();
                let cell: String =
                    line.chars().skip(span.column as usize).take(span.width as usize).collect();
                assert!(cell.trim().is_empty(), "{name} draws {cell:?} in a blocked cell");
            }
            blocked += grid.marked(UiGridMark::Blocked).count();
        }
    }
    assert!(blocked > 0, "no pattern's Grid has a blocked cell");
}
