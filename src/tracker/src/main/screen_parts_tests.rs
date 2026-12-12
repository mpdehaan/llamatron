// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests where the parts of the screen are reported to be.

use llamatron_screen_reader::reader::{press, Screen};

use crate::keybindings::Page as PageKeys;
use crate::keys::constants::keys;
use crate::main::tracker::Tracker;
use crate::page_core::app::SMALL_HEIGHT;
use crate::testing::scenarios::Scenario;
use crate::testing::test_names::{LEAD, ONE};

#[test]
fn a_pages_parts_fill_the_screen_and_a_dialog_is_reported_over_them() {
    let mut tracker = Scenario::ONE_CLIP.on_arrange();
    let regions = tracker.screen_drawn().map.regions;
    let header = regions.header.expect("the header is reported");
    let body = regions.body.expect("the body is reported");
    let status = regions.status.expect("the status line is reported");
    let legend = regions.legend.expect("the legend is reported");
    let rule_lines = 1;
    assert_eq!(header.top, 0);
    assert_eq!(body.top, header.size.height);
    assert_eq!(status.top, body.top + body.size.height);
    assert_eq!(legend.top, status.top + status.size.height + rule_lines);
    assert_eq!(legend.top + legend.size.height, SMALL_HEIGHT);
    assert_eq!(regions.dialog, None);

    press(&mut tracker, &PageKeys::HELP);
    let regions = tracker.screen_drawn().map.regions;
    let dialog = regions.dialog.expect("the open dialog is reported");
    assert!(dialog.top + dialog.size.height <= SMALL_HEIGHT);
    assert_eq!(regions.body, Some(body));
}

/// The body's height wherever the cursor goes by each moving key, from where the page opens.
fn body_heights(open: &dyn Fn() -> Tracker) -> Vec<usize> {
    let mut heights = Vec::new();
    for key in [keys::DOWN, keys::RIGHT, keys::PAGEDOWN, keys::TAB] {
        let mut tracker = open();
        for _ in 0..MOVES_A_KEY {
            tracker.press(key);
            let body = tracker.screen_drawn().map.regions.body.expect("the body is reported");
            heights.push(body.size.height);
        }
    }
    heights
}

/// How often each moving key is pressed, enough to reach every row and tab of the pages walked.
const MOVES_A_KEY: usize = 20;

#[test]
fn the_legend_keeps_its_lines_so_nothing_above_it_moves_as_the_cursor_moves() {
    let clip = || Scenario::ONE_CLIP.on_clip(ONE, LEAD);
    let patterns = || Scenario::GROUPED_PATTERNS.on_patterns();
    let pages: Vec<&dyn Fn() -> Tracker> = vec![&clip, &patterns];
    for open in pages {
        let heights = body_heights(open);
        let page = Screen::of(&open()).header();
        let first = heights.first();
        assert!(heights.iter().all(|height| Some(height) == first), "{page}: {heights:?}");
    }
}
