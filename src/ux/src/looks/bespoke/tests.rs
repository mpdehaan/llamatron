// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use super::*;
use crate::captured_pages::constants::CAPTURE_SET;
use crate::captured_pages::page_capture::UiPageFile;

/// The lines of the text UI's page a live page's drawing leaves to fields until the window draws a page's fields above
/// its drawing: a scale's name, root and kind with the blanks around them.
const SCALE_SETTINGS_LINES: usize = 5;

/// Every bespoke page of every row the text UI's page was captured for draws, character by character, what the text
/// UI's page draws, with the same stripe; a scale's settings above its keyboard are left to its fields.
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
        let captured_lines = &captured.grid.as_ref().expect("a drawing").lines;
        let above = if *mode == UiModeId::Scales { SCALE_SETTINGS_LINES } else { 0 };
        assert_eq!(&captured_lines[above..], live_lines.as_slice(), "{:?}", file.address);
        assert_eq!(live.stripe, captured.stripe, "{:?}", file.address);
        walked.push(*mode);
    }
    for page in &BESPOKE_PAGES {
        assert!(walked.contains(&page.mode), "no {:?} page was walked", page.mode);
    }
}
