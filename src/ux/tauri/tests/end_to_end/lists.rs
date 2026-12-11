// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's lists on the headless page: a click on each mode's icon shows its heading and its own list; every
//! row opens its page, which names it; the list keeps its cursor in view as it moves down.

use llamatron_ux::sample_pages::sample_file::SampleFile;
use llamatron_ux::sample_pages::sample_start::SampleStart;
use llamatron_ux::sample_pages::sidebar_sample::SidebarSample;
use serde::Deserialize;

use crate::{DoorStep, PageDoor};

/// The sidebar's heading and its rows' words.
#[derive(Deserialize, Debug)]
struct SidebarShown {
    heading: String,
    rows: Vec<String>,
}

/// Every word on the glass.
#[derive(Deserialize)]
struct GlassWords {
    text: String,
}

/// The words of the sidebar's cursor, and whether its row is in view inside the list's area.
#[derive(Deserialize)]
struct CursorWords {
    sidebar: Option<String>,
    is_sidebar_in_view: bool,
}

/// The sidebar's modes with what each says under the pointer, as the page draws it (`Sidebar.tsx`).
fn modes() -> Vec<(String, String)> {
    let sample: SidebarSample = SampleFile::Sidebar.read();
    sample
        .modes
        .into_iter()
        .map(|mode| (format!("{} ({})", mode.title, mode.letter), mode.title))
        .collect()
}

/// A mode's icon clicked, by what it says under the pointer: the sidebar it then shows.
fn click_mode(door: &mut PageDoor, hint: &str) -> SidebarShown {
    let _: serde_json::Value = door.ask(&DoorStep::Button { hint: hint.to_string() });
    door.ask(&DoorStep::Sidebar)
}

#[test]
fn a_click_on_each_modes_icon_shows_its_heading_and_its_list_and_each_row_opens_its_page() {
    let mut door = PageDoor::headless();
    let mut problems = Vec::new();
    for (hint, title) in modes() {
        let shown = click_mode(&mut door, &hint);
        if shown.heading != title {
            problems.push(format!("{hint} shows the heading {}", shown.heading));
        }
        let has_none_in_the_set = title == "Generators";
        if shown.rows.is_empty() != has_none_in_the_set {
            problems.push(format!("{hint} shows {} rows", shown.rows.len()));
        }
        for row in shown.rows {
            let opened: GlassWords = door.ask(&DoorStep::Open { text: row.clone() });
            if !opened.text.contains(&row) {
                problems.push(format!("{title}'s row {row} opens a page that does not name it"));
            }
            let _: serde_json::Value = door.ask(&DoorStep::Back);
            click_mode(&mut door, &hint);
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn the_sidebars_list_keeps_its_cursor_in_view_as_it_moves_down() {
    let mut door = PageDoor::headless_on(Some(SampleStart::File(SampleFile::Sidebar)));
    let grooves =
        modes().into_iter().find(|(_, title)| title == "Grooves").expect("the sidebar has Grooves");
    let shown = click_mode(&mut door, &grooves.0);
    let last = shown.rows.last().cloned();
    door.press(&vec!["ArrowDown"; shown.rows.len()]);
    let cursor: CursorWords = door.ask(&DoorStep::Cursor);
    assert_eq!(cursor.sidebar, last);
    assert!(cursor.is_sidebar_in_view);
    let broken: Vec<String> = door.ask(&DoorStep::Layout);
    assert!(broken.is_empty(), "{broken:#?}");
}
