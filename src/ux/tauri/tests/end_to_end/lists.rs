// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's lists on the headless page: a click on each mode's icon shows its heading and its own list, the Song
//! mode's led by the row of the set's page; every row opens its page on ENTER, which names it, but a song's, which
//! loads it; the filter box stands still from mode to mode, the pattern group beside it in the Patterns mode alone,
//! and the sidebar keeps the layout rules in every mode; the pattern group's name opens a picker of the groups; the
//! list keeps its cursor in view as it moves down.

use llamatron_ux::description::sidebar::ModeId;
use llamatron_ux::sample_pages::sample_file::SampleFile;
use llamatron_ux::sample_pages::sample_start::SampleStart;
use llamatron_ux::sample_pages::sidebar_sample::SidebarSample;
use serde::Deserialize;

use crate::{DoorStep, PageBox, PageDoor, SubwindowShown};

/// The sidebar's heading, its rows' words, and the boxes of its filter box and of the pattern group's dropdown.
#[derive(Deserialize, Debug)]
struct SidebarShown {
    heading: String,
    rows: Vec<String>,
    filter: Option<PageBox>,
    group: Option<PageBox>,
}

/// Every word on the glass.
#[derive(Deserialize)]
struct GlassWords {
    text: String,
}

/// The Song mode's first row and the name of the set's own page it opens; what the pattern group says under the
/// pointer, and the title of the picker it opens.
const SET_GLOBAL: &str = "SET/GLOBAL";
const SET_PAGE: &str = "File/Global";
/// The word every page's caption begins with, which Arrange never shows.
const EDITING: &str = "Editing";
const PATTERN_GROUP: &str = "Pattern group";
/// The mode whose list has groups, and two places this close are one place.
const PATTERNS: &str = "Patterns";
const SAME_PLACE: f64 = 0.5;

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
        if shown.rows.is_empty() != (title == "Generators") {
            problems.push(format!("{hint} shows {} rows", shown.rows.len()));
        }
        let is_songs = title == "Song";
        if is_songs && shown.rows.first().map(String::as_str) != Some(SET_GLOBAL) {
            problems.push(format!("the Song mode's first row is not {SET_GLOBAL}: {shown:?}"));
        }
        for row in shown.rows {
            let _: serde_json::Value = door.ask(&DoorStep::Click { text: row.clone() });
            door.press(&["Enter"]);
            let opened: GlassWords = door.ask(&DoorStep::Shown);
            let (is_set, is_song) = (row == SET_GLOBAL, is_songs && row != SET_GLOBAL);
            if is_set && !opened.text.contains(SET_PAGE) {
                problems.push(format!("{SET_GLOBAL} opens no page naming {SET_PAGE}"));
            } else if is_song && opened.text.contains(EDITING) {
                problems
                    .push(format!("Song's row {row} opens its page instead of showing Arrange"));
            } else if !is_set && !is_song && !opened.text.contains(&row) {
                problems.push(format!("{title}'s row {row} opens a page that does not name it"));
            }
            let _: serde_json::Value = door.ask(&DoorStep::Back);
            click_mode(&mut door, &hint);
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn the_filter_box_stands_still_in_every_mode_filling_its_row_but_where_the_pattern_group_stands_beside_it(
) {
    let mut door = PageDoor::headless();
    let mut problems = Vec::new();
    let mut first_box = None;
    for (hint, title) in modes() {
        let shown = click_mode(&mut door, &hint);
        let broken: Vec<String> = door.ask(&DoorStep::Layout);
        problems.extend(broken.into_iter().map(|problem| format!("{title}: {problem}")));
        let is_beside = match (shown.filter, shown.group) {
            (Some(filter), Some(group)) => {
                (group.top - filter.top).abs() < SAME_PLACE && group.left > filter.left
            }
            _ => false,
        };
        if is_beside != (title == PATTERNS) {
            problems
                .push(format!("{title}: the pattern group beside the filter box is {is_beside}"));
        }
        let filter = shown.filter.expect("the sidebar has its filter box");
        let row_end = shown.group.unwrap_or(filter);
        let standing = (filter.left, filter.top, filter.height, row_end.left + row_end.width);
        if *first_box.get_or_insert(standing) != standing {
            problems.push(format!(
                "{title}: the filter box's left, top, height and its row's end are {standing:?}, not \
                 {first_box:?}"
            ));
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
