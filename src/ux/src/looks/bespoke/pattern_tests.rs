// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page on the wizard's song: its tabs by its kind, Details's fields, Tab going round the tabs, and the
//! steps' sections opened and closed, each heading standing in the box.

use std::collections::HashMap;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures;
use llamatron_document::Document;
use llamatron_drawing::drawn::{Drawing, Primitive, Role, DOTS_ACROSS};
use llamatron_drawing::SPACE;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::pattern;
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_session::input::key::Key;
use llamatron_session::set_session::SetSession;
use llamatron_strings::text::labels::{
    PageName, MSG_DIRECTION_LABEL, MSG_ENTRY_SIZE_LABEL, MSG_NAME_LABEL, MSG_STEP_HEADING,
    MSG_STEP_SIZE_LABEL, MSG_TIME_SIGNATURE_LABEL,
};
use llamatron_strings::text::window::{
    MSG_WINDOW_GRID_TAB, MSG_WINDOW_KIT_TAB, MSG_WINDOW_ROLL_TAB,
};

use super::*;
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
    let sections = |reader: &UiDescriptionReader| {
        reader.details().map(|page| page.sections.clone()).unwrap_or_default()
    };
    // The columns the frame's sides stand on in the drawing over the sections, which the style sheet draws on down
    // each heading's first and last characters.
    let side_columns = |reader: &UiDescriptionReader| {
        let page = reader.details().cloned().expect("the pattern's page");
        let drawing = page.grid.expect("the drawing over the sections").drawing;
        let columns = step_line_columns(&drawing);
        (columns.keys().min().copied(), columns.keys().max().copied())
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
                let ends = (Some(0), shown.line.chars().count().checked_sub(1));
                assert_eq!(
                    side_columns(reader),
                    ends,
                    "{at}'s ends meet the sides: {:?}",
                    shown.line
                );
                assert!(shown.line.starts_with(SPACE) && shown.line.ends_with(SPACE), "{at}");
            };
            check_heading(&reader);
            assert!(reader.click(&section.title, UiClickCount::Single));
            check_heading(&reader);
            reader.press(Key::Enter);
        }
    }
}

/// Whether a drawing ends on a rule of its frame: a line of the frame across it, as low as any line of the frame.
fn ends_on_frame_rule(drawing: &Drawing) -> bool {
    let frame: Vec<(u32, u32)> = drawing
        .primitives
        .iter()
        .filter_map(|primitive| match primitive {
            Primitive::Line { from, to, role: Role::GridFrame } => Some((from.y, to.y)),
            _ => None,
        })
        .collect();
    let lowest = frame.iter().map(|(_, to)| *to).max();
    frame.iter().any(|(from, to)| from == to && Some(*to) == lowest)
}

/// Where the line of the moment playing stands in a drawing: its first step's dot and a step's width.
fn play_head_place(drawing: &Drawing) -> Option<(u32, u32)> {
    drawing.play_head.map(|span| (span.left, span.step_width))
}

/// The line of the moment playing stands at one place across the drawing over the sections and each section's, so
/// that it runs through every open section; and the steps' box closes under the last section, open or closed: in the
/// section's own drawing where it is open, and in a drawing apart where it is closed.
#[test]
fn the_play_head_runs_through_every_section_and_the_steps_box_closes_under_the_last() {
    let document = wizard_song();
    let names = document.setlist().names_of(SetSectionWords::PATTERNS);
    let mut reader = on_patterns(document);
    let name = names.iter().find(|name| {
        open_pattern(&mut reader, name);
        reader.click(MSG_WINDOW_GRID_TAB, UiClickCount::Single)
    });
    let name = name.expect("a pattern with steps");
    let open_and_closed = 2;
    for _ in 0..open_and_closed {
        let page = reader.details().cloned().expect("the pattern's page");
        let above = play_head_place(&page.grid.expect("the drawing over the sections").drawing);
        assert!(above.is_some(), "{name}: the play head stands over the sections");
        for section in &page.sections {
            assert_eq!(play_head_place(&section.grid.drawing), above, "{name}: {}", section.title);
        }
        let last = page.sections.last().expect("a section");
        let closing = page.closing.as_ref().map(|closing| &closing.drawing);
        let closes = if last.is_open { Some(&last.grid.drawing) } else { closing };
        assert!(
            closes.is_some_and(ends_on_frame_rule),
            "{name}: {} ({})",
            last.title,
            last.is_open
        );
        assert_eq!(closing.is_some(), !last.is_open, "{name}: one rule closes the box");
        assert!(reader.click(&last.title, UiClickCount::Single));
        reader.press(Key::Enter);
    }
}

/// On every pattern's Grid, a cell that can hold no value there, such as a rest's octave, is filled as blocked with no
/// mark drawn in it, the drawing's mark left out; and the wizard's songs have such cells.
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
            for span in grid.drawing.runs_of(Role::Blocked) {
                let line = grid
                    .drawing
                    .lines
                    .get(span.line as usize)
                    .map(String::as_str)
                    .unwrap_or_default();
                let cell: String =
                    line.chars().skip(span.column as usize).take(span.width as usize).collect();
                assert!(cell.trim().is_empty(), "{name} draws {cell:?} in a blocked cell");
            }
            blocked += grid.drawing.runs_of(Role::Blocked).count();
        }
    }
    assert!(blocked > 0, "no pattern's Grid has a blocked cell");
}

/// The wizard's song with every pattern in a time signature at a step size, the window on its Patterns mode, and the
/// patterns' names.
fn on_patterns_in(signature: &str, step_size: &str) -> (UiDescriptionReader, Vec<String>) {
    let mut setlist = wizard_song().setlist().clone();
    let signature = TimeSignature::from_text(signature).expect("a time signature");
    let step_size = pattern::STEP_SIZE.taken(&Data::text(step_size)).expect("a step size");
    let names = setlist.names_of(SetSectionWords::PATTERNS);
    for name in &names {
        let pattern = setlist.pattern_mut(name).expect("the set's pattern");
        pattern.set(&pattern::TIME_SIGNATURE, Some(signature)).expect("a time signature it takes");
        pattern.set(&pattern::STEP_SIZE, Some(step_size)).expect("a step size it takes");
    }
    (on_patterns(Document::new(setlist, None)), names)
}

/// Whether a line of a drawing is its line of step numbers: the heading after the frame's first column.
fn is_step_numbers_line(line: &&String) -> bool {
    line.chars().skip(1).collect::<String>().starts_with(MSG_STEP_HEADING)
}

/// The columns of a drawing where its frame's sides or a line between steps is drawn as a shape, each with whether it
/// is a bar line.
fn step_line_columns(drawing: &Drawing) -> HashMap<usize, bool> {
    let roles = [Role::StepLine, Role::BeatLine, Role::BarLine];
    let column = |x: u32| (x / DOTS_ACROSS) as usize;
    let lines = drawing.primitives.iter().flat_map(|primitive| match primitive {
        Primitive::Line { from, role, .. } if roles.contains(role) => {
            vec![(column(from.x), *role == Role::BarLine)]
        }
        Primitive::Line { from, to, role: Role::GridFrame } if from.x == to.x => {
            vec![(column(from.x), false)]
        }
        _ => Vec::new(),
    });
    lines.collect()
}

/// The step numbers a tab of the open pattern shows, each with whether the line at its left, drawn as a shape, is a
/// bar line.
fn step_numbers_and_bar_lines(reader: &UiDescriptionReader) -> Vec<(usize, bool)> {
    let page = reader.details().cloned().expect("the pattern's page");
    let drawing = page
        .grid
        .iter()
        .map(|grid| &grid.drawing)
        .find(|drawing| drawing.lines.iter().any(|line| is_step_numbers_line(&line)));
    let drawing = drawing.expect("a drawing of steps");
    let line = drawing.lines.iter().find(is_step_numbers_line).expect("the line of step numbers");
    let shapes = step_line_columns(drawing);
    let mut edges = Vec::new();
    let mut texts = Vec::new();
    let mut text = String::new();
    for (column, character) in line.chars().map(String::from).enumerate() {
        if let Some(is_bar) = shapes.get(&column).copied() {
            edges.push(is_bar);
            texts.push(std::mem::take(&mut text));
        } else {
            text.push_str(&character);
        }
    }
    let numbered = edges.iter().zip(texts.iter().skip(1)).skip(1);
    numbered.filter_map(|(is_bar, text)| Some((text.trim().parse().ok()?, *is_bar))).collect()
}

/// A time signature, a step size, and how many steps a bar of the one lasts at the other.
const BAR_CASES: [(&str, &str, usize); 3] =
    [("4/4", "1/8", 8), ("3/4", "1/16", 12), ("3/4", "1/8", 6)];

/// The bar lines of a pattern's views it shows, each held to start every so many steps: how many of them stand after
/// the first step.
fn later_bar_lines(reader: &mut UiDescriptionReader, name: &str, steps_a_bar: usize) -> usize {
    open_pattern(reader, name);
    let mut later = 0;
    for tab in [MSG_WINDOW_ROLL_TAB, MSG_WINDOW_GRID_TAB, MSG_WINDOW_KIT_TAB] {
        if !reader.click(tab, UiClickCount::Single) {
            continue;
        }
        let shown = step_numbers_and_bar_lines(reader);
        assert!(!shown.is_empty(), "{name}'s {tab} shows its steps");
        let wrong =
            shown.iter().find(|(number, is_bar)| *is_bar != ((number - 1) % steps_a_bar == 0));
        assert_eq!(wrong, None, "{name}'s {tab}: a step whose line is not as its bar says");
        later += shown.iter().filter(|(number, is_bar)| *is_bar && *number > 1).count();
    }
    later
}

/// The Roll, the Grid and the Kit draw a bar line at the left of each step that starts a bar of the pattern's time
/// signature at its step size, and at no other step: every 8 steps at 4/4 in eighths, every 12 at 3/4 in sixteenths,
/// every 6 at 3/4 in eighths.
#[test]
fn every_view_of_a_pattern_draws_a_bar_line_where_each_bar_of_its_time_signature_starts() {
    for (signature, step_size, steps_a_bar) in BAR_CASES {
        let (mut reader, names) = on_patterns_in(signature, step_size);
        let later_bars: usize =
            names.iter().map(|name| later_bar_lines(&mut reader, name, steps_a_bar)).sum();
        assert!(later_bars > 0, "no pattern at {signature} in {step_size} shows a second bar");
    }
}
