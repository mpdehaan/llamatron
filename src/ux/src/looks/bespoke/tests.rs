// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use super::*;
use crate::captured_pages::constants::CAPTURE_SET;
use crate::captured_pages::page_capture::UiPageFile;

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

/// Every bespoke page of every row the text UI's page was captured for draws, character by character, what the text
/// UI's page draws under its settings, with the same stripe, a draw's page its color; and above the drawing, each of its
/// fields stands on a line of the text UI's page, in order, its label and its value.
#[test]
fn every_bespoke_page_draws_what_the_text_uis_page_draws() {
    let document = Document::open(Path::new(CAPTURE_SET)).expect("the captures' set opens");
    let mut walked = Vec::new();
    for file in UiPageFile::all() {
        let UiPageAddress::Item { mode, .. } = &file.address else {
            continue;
        };
        let Some(live) = describe_bespoke(&document, &file.address) else {
            continue;
        };
        let captured = file.tabs.first().expect("a drawn page has one capture");
        let live_lines = &live.grid.as_ref().expect("a drawing").lines;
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
