// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lists on the glass: a clip's boxed list of patterns scrolls inside its box and nowhere else, its arrows moving
//! it; the sidebar's long list keeps its cursor in view.

use llamatron_ux::sample_pages::sample_file::SampleFile;
use llamatron_ux::sample_pages::sample_start::SampleStart;
use serde::Deserialize;

use crate::{DoorStep, PageBox, PageDoor};

/// The clicks given to each arrow, more than the rows the box can scroll, so that it is scrolled to its end.
const CLICKS: u32 = 5;

/// What a run of clicks on a scroll arrow did: the box's place before and after, the rows its area is scrolled by,
/// and how far the glass itself scrolled.
#[derive(Deserialize, Debug)]
struct ArrowScroll {
    before: Option<PageBox>,
    after: Option<PageBox>,
    rows: u32,
    glass: f64,
}

/// The presses of Down that take the sidebar's cursor from its first pattern to its last.
const DOWNS_TO_THE_LAST: usize = 18;

/// The words of the sidebar's cursor, and whether its row is in view inside the list's area.
#[derive(Deserialize)]
struct CursorWords {
    sidebar: Option<String>,
    is_sidebar_in_view: bool,
}

#[test]
fn the_clips_boxed_list_scrolls_only_inside_its_box_and_its_arrows_move_it() {
    let mut door = PageDoor::headless_on(Some(SampleStart::File(SampleFile::ClipSettings)));
    let down: ArrowScroll = door.ask(&DoorStep::ScrollArrow { down: true, count: CLICKS });
    assert!(down.before.is_some(), "{down:?}");
    assert_eq!(down.before, down.after, "the box stays where it is");
    assert!(down.rows > 0, "the down arrow scrolls the box: {down:?}");
    assert!(down.glass.abs() < f64::EPSILON, "the glass never scrolls: {down:?}");
    let up: ArrowScroll = door.ask(&DoorStep::ScrollArrow { down: false, count: CLICKS });
    assert_eq!(up.rows, 0, "the up arrow scrolls it back to its first row: {up:?}");
}

#[test]
fn the_sidebars_long_list_keeps_its_cursor_in_view_as_it_moves_down() {
    let mut door = PageDoor::headless_on(Some(SampleStart::File(SampleFile::SidebarPatterns)));
    let last_pattern = "bass 19";
    door.press(&["ArrowDown"; DOWNS_TO_THE_LAST]);
    let cursor: CursorWords = door.ask(&DoorStep::Cursor);
    assert_eq!(cursor.sidebar.as_deref(), Some(last_pattern));
    assert!(cursor.is_sidebar_in_view);
    let broken: Vec<String> = door.ask(&DoorStep::Layout);
    assert!(broken.is_empty(), "{broken:#?}");
}
