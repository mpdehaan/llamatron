// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of the screen the tracker reports as it draws: the header, the body, the status line and the legend,
//! top to bottom, and the dialog on top where one is open.

use crate::keybindings::Page as PageKeys;
use crate::page_core::app::SMALL_HEIGHT;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::press;

/// A page's parts stand one under another from the screen's top, a rule alone between the status line and the legend,
/// and reach the screen's last line; no dialog is reported until one opens, and an open one is reported inside the
/// screen.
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
