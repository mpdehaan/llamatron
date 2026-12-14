// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use llamatron_model::objects::song::Draw;
use llamatron_strings::labels::{PageName, MSG_SETTINGS_TAB};
use llamatron_strings::text::window::MSG_WINDOW_DRAW_VALUES_TAB;

use super::*;
use crate::captured_pages::constants::CAPTURE_SET;
use crate::captured_pages::page_capture::UiPageFile;
use crate::description::grid::UiCharacterGrid;
use crate::keys::constants::{ESCAPE, RIGHT};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// The cursor's mark, which a capture of a page's first view leaves out and of its others keeps; the window draws its
/// own cursor.
const CURSOR_MARK: char = '❯';
/// The text UI's status line, under a page's drawing in its capture, which says what a kit's cursor is on; the window's
/// info bar is its place.
const STATUS_LINES: usize = 1;

/// The lines a captured page draws: its drawing, or, on the Draws page, the lines of the section open on its draw.
fn captured_lines(captured: &UiDetailsDescription) -> &[String] {
    let open =
        captured.sections.iter().find(|section| section.is_open).map(|section| &section.grid);
    open.or(captured.grid.as_ref()).map_or(&[], |grid| grid.lines.as_slice())
}

/// The label of the first of a page's fields that does not stand on a line of its own among some lines, after the line
/// the field before stands on, by its label and its value; none where every field does.
fn field_not_standing(page: &UiDetailsDescription, lines: &[String]) -> Option<String> {
    let mut next = 0;
    for field in page.fields() {
        let stands =
            |line: &String| line.contains(&field.label) && line.contains(field.value_text.as_str());
        let Some(at) = lines[next..].iter().position(stands) else {
            return Some(field.label.clone());
        };
        next += at + 1;
    }
    None
}

/// A drawing as the walk compares it: the cursor's mark a blank and the blank lines at either end left out, since a
/// capture of a pattern's second view is read from a screen taller than its drawing, with a blank line above it.
fn compared(grid: &UiCharacterGrid) -> Vec<String> {
    let lines: Vec<String> = grid
        .lines
        .iter()
        .map(|line| line.replace(CURSOR_MARK, " ").trim_end().to_string())
        .collect();
    let first = lines.iter().position(|line| !line.is_empty()).unwrap_or(lines.len());
    let last = lines.iter().rposition(|line| !line.is_empty()).map_or(first, |last| last + 1);
    lines[first..last].to_vec()
}

/// A page's drawing as the walk compares it, and each of its sections: its title, whether it is open, and its lines.
#[derive(Debug, PartialEq)]
struct UiComparedDrawing {
    grid: Vec<String>,
    sections: Vec<(String, bool, Vec<String>)>,
}

fn drawing(page: &UiDetailsDescription) -> UiComparedDrawing {
    let grid = page.grid.as_ref().map(compared).unwrap_or_default();
    let sections = page
        .sections
        .iter()
        .map(|section| (section.title.clone(), section.is_open, compared(&section.grid)))
        .collect();
    UiComparedDrawing { grid, sections }
}

/// A page of several views draws, character by character, what the text UI's page draws in each, with the same stripe:
/// a pattern's first as it opens and its second after Tab, its piano roll and its steps with every section, or a kit's
/// grid with the cursor on its voices and on its lanes.
fn assert_each_view_drawn(document: &Document, file: &UiPageFile, name: &str) {
    let mut visit = UiPageVisit::of(file.address.clone());
    for view in &file.views {
        let at = format!("{:?} in {:?}", file.address, view.name);
        let live =
            describe_bespoke(document, &visit).unwrap_or_else(|| panic!("{at} is not drawn"));
        let mut captured = drawing(&view.page);
        let live_drawing = drawing(&live);
        let status = captured.grid.split_off(live_drawing.grid.len().min(captured.grid.len()));
        let status_lines = status.iter().filter(|line| !line.trim().is_empty()).count();
        assert!(status_lines <= STATUS_LINES, "{at} draws less than the text UI: {status:?}");
        assert_eq!(live_drawing, captured, "{at}");
        assert_eq!(live.stripe, view.page.stripe, "{at}");
        visit.pattern.show_next(document, name);
    }
}

/// Every draw's page, opened from the Draws mode's row, has two tabs: Settings, its first, of the draw's settings as
/// fields and no drawing; and Values, which Right on the tabs shows, of its slots' strip and no fields.
#[test]
fn every_draws_page_shows_its_settings_and_its_values_on_two_tabs() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode(PageName::DRAWS));
    let rows = reader.sidebar().map(|sidebar| sidebar.list.rows.clone()).unwrap_or_default();
    assert!(!rows.is_empty(), "the Draws mode lists the draws");
    for row in rows {
        reader.click(row.name(), UiClickCount::Double);
        let details = reader.details().expect("a draw's page").clone();
        let titles: Vec<&str> = details.tabs.iter().map(|tab| tab.title.as_str()).collect();
        assert_eq!(titles, [MSG_SETTINGS_TAB, MSG_WINDOW_DRAW_VALUES_TAB], "{}", row.name());
        assert_eq!(reader.chosen_tab(), Some(MSG_SETTINGS_TAB));
        assert_eq!(details.fields().count(), Draw::shown_settings().len(), "{}", row.name());
        assert!(details.grid.is_none(), "Settings draws nothing beside its fields");
        reader.press(RIGHT);
        assert_eq!(reader.chosen_tab(), Some(MSG_WINDOW_DRAW_VALUES_TAB));
        let values = reader.details().expect("a draw's page");
        assert!(values.grid.is_some() && values.fields().next().is_none(), "{}", row.name());
        reader.press(ESCAPE);
    }
}

/// Every bespoke page of every row the text UI's page was captured for draws, character by character, what the text
/// UI's page draws under its settings, with the same stripe, a draw's page its color; and above the drawing, each of its
/// fields stands on a line of the text UI's page, in order, its label and its value. A page of several views, a
/// pattern's, draws each.
#[test]
fn every_bespoke_page_draws_what_the_text_uis_page_draws() {
    let document = Document::open(Path::new(CAPTURE_SET)).expect("the captures' set opens");
    let mut walked = Vec::new();
    for file in UiPageFile::all() {
        let UiPageAddress::Item { mode, name } = &file.address else {
            continue;
        };
        if !file.views.is_empty() {
            assert_each_view_drawn(&document, file, name);
            walked.push(*mode);
            continue;
        }
        let Some(live) = describe_bespoke(&document, &UiPageVisit::of(file.address.clone())) else {
            continue;
        };
        let captured = file.tabs.first().expect("a drawn page has one capture");
        // A draw's page shows its settings on one tab and its slots on another, where the text UI shows both at once.
        let on_values = UiPageVisit {
            tab: Some(MSG_WINDOW_DRAW_VALUES_TAB.to_string()),
            ..UiPageVisit::of(file.address.clone())
        };
        let drawn = match mode {
            UiModeId::Draws => describe_bespoke(&document, &on_values).expect("a draw's Values"),
            _ => live.clone(),
        };
        let live_lines = &drawn.grid.as_ref().expect("a drawing").lines;
        let captured_lines = captured_lines(captured);
        let above = captured_lines.len().saturating_sub(live_lines.len());
        assert_eq!(&captured_lines[above..], live_lines.as_slice(), "{:?}", file.address);
        let missing = field_not_standing(&live, &captured_lines[..above]);
        assert_eq!(missing, None, "{:?}", file.address);
        // A draw has a page of its own, captioned by its name, where the text UI shows every draw on one page.
        if *mode == UiModeId::Draws {
            assert_eq!(live.stripe.color, captured.stripe.color, "{:?}", file.address);
        } else {
            assert_eq!(live.stripe, captured.stripe, "{:?}", file.address);
        }
        walked.push(*mode);
    }
    for page in &BESPOKE_PAGES {
        assert!(walked.contains(&page.mode), "no {:?} page was walked", page.mode);
    }
}
