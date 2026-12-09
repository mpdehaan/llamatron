// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests where the parts of the screen are reported to be.

use llamatron_screen_reader::reader::press;

use crate::keybindings::Page as PageKeys;
use crate::page_core::app::SMALL_HEIGHT;
use crate::testing::scenarios::Scenario;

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
