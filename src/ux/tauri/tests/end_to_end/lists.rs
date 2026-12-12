// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's lists on the headless page: a click on each mode's icon shows its heading and its own list, the Set
//! mode's the set's page; every row opens its page on ENTER, which names it; the pattern group's name opens a picker
//! of the groups; the list keeps its cursor in view as it moves down.

use llamatron_ux::description::sidebar::ModeId;
use llamatron_ux::sample_pages::sample_file::SampleFile;
use llamatron_ux::sample_pages::sample_start::SampleStart;
use llamatron_ux::sample_pages::sidebar_sample::SidebarSample;
use serde::Deserialize;

use crate::{DoorStep, PageDoor, SubwindowShown};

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

/// The name of the set's own page, which the Set mode shows; what the pattern group says under the pointer, and the
/// title of the picker it opens.
const SET_PAGE: &str = "File/Global";
/// The word every page's caption begins with, which Arrange never shows.
const EDITING: &str = "Editing";
const PATTERN_GROUP: &str = "Pattern group";

/// The words of the sidebar's cursor, and whether its row is in view inside the list's area.
#[derive(Deserialize)]
struct CursorWords {
    sidebar: Option<String>,
    is_sidebar_in_view: bool,
}

/// The sidebar's modes with what each says under the pointer.
fn modes() -> Vec<(String, String)> {
    let sample: SidebarSample = SampleFile::Sidebar.read();
    sample.modes.into_iter().map(|mode| (mode.hint, mode.title)).collect()
}

/// A mode's icon clicked, by what it says under the pointer: the sidebar it then shows.
fn click_mode(door: &mut PageDoor, hint: &str) -> SidebarShown {
    let _: serde_json::Value = door.ask(&DoorStep::Button { hint: hint.to_string() });
    door.ask(&DoorStep::Sidebar)
}

#[test]
fn a_click_on_each_modes_icon_shows_its_heading_and_its_list_and_each_row_opens_its_page_on_enter()
{
    let mut door = PageDoor::headless();
    let mut problems = Vec::new();
    for (hint, title) in modes() {
        let shown = click_mode(&mut door, &hint);
        if shown.heading != title {
            problems.push(format!("{hint} shows the heading {}", shown.heading));
        }
        if title == "Set" {
            let page: GlassWords = door.ask(&DoorStep::Shown);
            if !page.text.contains(SET_PAGE) {
                problems.push(format!("Set shows no page naming {SET_PAGE}"));
            }
            let _: serde_json::Value = door.ask(&DoorStep::Back);
        }
        let lists_nothing = ["Set", "Generators"].contains(&title.as_str());
        if shown.rows.is_empty() != lists_nothing {
            problems.push(format!("{hint} shows {} rows", shown.rows.len()));
        }
        for row in shown.rows {
            let _: serde_json::Value = door.ask(&DoorStep::Click { text: row.clone() });
            door.press(&["Enter"]);
            let opened: GlassWords = door.ask(&DoorStep::Shown);
            let is_song = title == "Song";
            if is_song && opened.text.contains(EDITING) {
                problems
                    .push(format!("Song's row {row} opens its page instead of showing Arrange"));
            } else if !is_song && !opened.text.contains(&row) {
                problems.push(format!("{title}'s row {row} opens a page that does not name it"));
            }
            let _: serde_json::Value = door.ask(&DoorStep::Back);
            click_mode(&mut door, &hint);
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn the_pattern_groups_name_opens_a_picker_whose_click_shows_that_groups_patterns_and_closes_it() {
    let sample: SidebarSample = SampleFile::Sidebar.read();
    let patterns = sample.lists.iter().find(|list| list.mode == ModeId::Patterns);
    let groups = patterns.map(|list| list.groups.clone()).unwrap_or_default();
    let second = groups.get(1).expect("the set has two pattern groups");
    let (Some(first_name), Some(second_name)) = (&groups[0].group, &second.group) else {
        panic!("the pattern groups are named");
    };
    let mut door = PageDoor::headless();
    let _: serde_json::Value = door.ask(&DoorStep::Button { hint: PATTERN_GROUP.into() });
    let picker: Option<SubwindowShown> = door.ask(&DoorStep::Subwindow);
    let picker = picker.expect("the picker is open");
    assert_eq!(picker.title, PATTERN_GROUP);
    assert!(picker.rows.iter().any(|row| row.trim() == first_name), "{picker:?}");
    let _: serde_json::Value = door.ask(&DoorStep::Click { text: second_name.clone() });
    assert!(door.ask::<Option<SubwindowShown>>(&DoorStep::Subwindow).is_none());
    let shown: SidebarShown = door.ask(&DoorStep::Sidebar);
    assert_eq!(shown.rows, second.names);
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
