// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's lists on the tour: a click on each mode's icon shows its heading and its own list, the Song mode's
//! led by the row of the set's page; every row of every group opens its page on ENTER, which names it, but a song's,
//! which loads it; the filter box stands still from mode to mode, the pattern group beside it in the Patterns mode
//! alone; the pattern group's name opens a picker of the groups; the list keeps its cursor in view as it moves down.

use llamatron_ux::description::sidebar::ModeId;
use llamatron_ux::sample_pages::sample_file::SampleFile;
use llamatron_ux::sample_pages::sidebar_sample::SidebarSample;
use serde::Deserialize;

use crate::details::JUMP;
use crate::tour::Tour;
use crate::{DoorStep, PageBox, SubwindowShown};

/// The sidebar's heading, its rows' words, and the boxes of its filter box and of the pattern group's dropdown.
#[derive(Deserialize, Debug)]
struct SidebarShown {
    heading: String,
    rows: Vec<String>,
    filter: Option<PageBox>,
    group: Option<PageBox>,
}

/// The Song mode's first row and the name of the set's own page it opens; what the pattern group says under the
/// pointer, and the title of the picker it opens.
const SET_GLOBAL: &str = "SET/GLOBAL";
const SET_PAGE: &str = "File/Global";
/// The word every page's caption begins with, which Arrange never shows.
const EDITING: &str = "Editing";
const PATTERN_GROUP: &str = "Pattern group";
/// The mode whose list has groups, the mode with no rows, the song's mode, the mode whose rows open the draws' page,
/// and two places this close are one place.
const PATTERNS: &str = "Patterns";
const GENERATORS: &str = "Generators";
const SONG: &str = "Song";
pub(crate) const DRAWS: &str = "Draws";
const SAME_PLACE: f64 = 0.5;

/// The words of the glass's cursor and of the sidebar's, whether the sidebar's row is in view inside the list's area,
/// and what the mode icon under the icons' cursor says under the pointer, where the keys are on the icons.
#[derive(Deserialize, Debug, PartialEq, Clone)]
struct CursorWords {
    text: Option<String>,
    sidebar: Option<String>,
    is_sidebar_in_view: bool,
    mode: Option<String>,
    is_on_group: bool,
    is_in_box: bool,
}

/// The key that moves the keys to the next region, as the web engine names it.
const NEXT_REGION: &str = "Shift+Tab";

/// The sidebar's modes with what each says under the pointer.
fn modes() -> Vec<(String, String)> {
    let sample: SidebarSample = SampleFile::Sidebar.read();
    sample.modes.into_iter().map(|mode| (mode.hint, mode.title)).collect()
}

/// The names of the Patterns mode's groups.
fn pattern_groups() -> Vec<String> {
    let sample: SidebarSample = SampleFile::Sidebar.read();
    let patterns = sample.lists.into_iter().find(|list| list.mode == ModeId::Patterns);
    patterns
        .map(|list| list.groups.into_iter().filter_map(|group| group.group).collect())
        .unwrap_or_default()
}

/// A mode's icon clicked, by what it says under the pointer: the sidebar it then shows.
fn click_mode(tour: &mut Tour, hint: &str) -> SidebarShown {
    let _: serde_json::Value = tour.ask(&DoorStep::Button { hint: hint.to_string() });
    tour.ask(&DoorStep::Sidebar)
}

/// The mode with this title chosen by its icon: the sidebar it then shows.
pub(crate) fn choose_mode(tour: &mut Tour, title: &str) -> Vec<String> {
    let hint = modes().into_iter().find(|(_, other)| other == title).map(|(hint, _)| hint);
    click_mode(tour, &hint.unwrap_or_default()).rows
}

/// A group of the Patterns mode chosen by its picker.
fn choose_group(tour: &mut Tour, group: &str) {
    let _: serde_json::Value = tour.ask(&DoorStep::Button { hint: PATTERN_GROUP.into() });
    tour.click(group);
}

pub(crate) fn a_click_on_each_modes_icon_shows_its_heading_and_its_list_and_each_row_opens_its_page_on_enter(
    tour: &mut Tour,
) {
    let mut first_box = None;
    for (hint, title) in modes() {
        let shown = click_mode(tour, &hint);
        tour.stop();
        tour.expect(shown.heading == title, format!("{hint} shows the heading {}", shown.heading));
        let has_rows = !shown.rows.is_empty();
        tour.expect(
            has_rows != (title == GENERATORS),
            format!("{hint} shows {} rows", shown.rows.len()),
        );
        the_filter_box_stands_still_filling_its_row_but_where_the_pattern_group_stands_beside_it(
            tour,
            &shown,
            &title,
            &mut first_box,
        );
        let first_row = shown.rows.first().map(String::as_str);
        tour.expect(
            title != SONG || first_row == Some(SET_GLOBAL),
            format!("the Song mode's first row: {shown:?}"),
        );
        let groups = if title == PATTERNS { pattern_groups() } else { vec![String::new()] };
        for group in groups {
            if !group.is_empty() {
                choose_group(tour, &group);
            }
            let rows: SidebarShown = tour.ask(&DoorStep::Sidebar);
            for row in rows.rows {
                every_row_opens_its_page_on_enter(tour, &title, &row);
                click_mode(tour, &hint);
            }
        }
    }
}

/// A row clicked and ENTER pressed: the set's page from its row, Arrange from a song's, which loads it, and the row's
/// own page, walked, from any other.
fn every_row_opens_its_page_on_enter(tour: &mut Tour, mode: &str, row: &str) {
    tour.click_row(row);
    tour.press(&["Enter"]);
    if mode == SONG && row != SET_GLOBAL {
        let text = tour.stop().shown.text;
        tour.expect(
            !text.contains(EDITING),
            format!("the song's row {row} opens its page instead of showing Arrange"),
        );
        return;
    }
    let text = tour.walk_page(&format!("{mode} {row}")).shown.text;
    let name = if row == SET_GLOBAL { SET_PAGE } else { row };
    tour.expect(
        text.contains(name),
        format!("the row {row} opens a page that does not name {name}"),
    );
}

/// The filter box in the same place in every mode, its row's end too, the pattern group beside it in the Patterns
/// mode alone.
fn the_filter_box_stands_still_filling_its_row_but_where_the_pattern_group_stands_beside_it(
    tour: &mut Tour,
    shown: &SidebarShown,
    title: &str,
    first_box: &mut Option<(f64, f64, f64, f64)>,
) {
    let is_beside = match (shown.filter, shown.group) {
        (Some(filter), Some(group)) => {
            (group.top - filter.top).abs() < SAME_PLACE && group.left > filter.left
        }
        _ => false,
    };
    tour.expect(
        is_beside == (title == PATTERNS),
        format!("the pattern group beside the filter box is {is_beside}"),
    );
    let Some(filter) = shown.filter else {
        return tour.fault("the sidebar has no filter box");
    };
    let row_end = shown.group.unwrap_or(filter);
    let standing = (filter.left, filter.top, filter.height, row_end.left + row_end.width);
    let first = *first_box.get_or_insert(standing);
    tour.expect(
        first == standing,
        format!(
            "the filter box's left, top, height and its row's end are {standing:?}, not {first:?}"
        ),
    );
}

pub(crate) fn the_pattern_groups_name_opens_a_picker_whose_click_shows_that_groups_patterns_and_closes_it(
    tour: &mut Tour,
) {
    let sample: SidebarSample = SampleFile::Sidebar.read();
    let patterns = sample.lists.iter().find(|list| list.mode == ModeId::Patterns);
    let groups = patterns.map(|list| list.groups.clone()).unwrap_or_default();
    let second = groups.get(1).expect("the set has two pattern groups");
    let (Some(first_name), Some(second_name)) = (&groups[0].group, &second.group) else {
        panic!("the pattern groups are named");
    };
    choose_mode(tour, PATTERNS);
    let glass = tour.stop().shown.text;
    let _: serde_json::Value = tour.ask(&DoorStep::Button { hint: PATTERN_GROUP.into() });
    let picker: Option<SubwindowShown> = tour.ask(&DoorStep::Subwindow);
    let is_groups = picker.as_ref().is_some_and(|picker| {
        picker.is_in_place && picker.rows.iter().any(|row| row.trim() == first_name)
    });
    tour.expect(is_groups, format!("the pattern group opens {picker:?}"));
    tour.click(second_name);
    let closed: Option<SubwindowShown> = tour.ask(&DoorStep::Subwindow);
    tour.expect(closed.is_none(), "a click on a group leaves its picker open");
    let shown: SidebarShown = tour.ask(&DoorStep::Sidebar);
    tour.expect(shown.rows == second.names, format!("{second_name} shows {:?}", shown.rows));
    let after = tour.stop().shown.text;
    tour.expect(after == glass, "choosing a pattern group changes the glass");
}

/// Where the cursor stands after keys pressed in turn.
fn cursor_after(tour: &mut Tour, keys: &[&str]) -> CursorWords {
    tour.press(keys);
    tour.ask(&DoorStep::Cursor)
}

/// A click on a mode's icon gives the icons the keys, whose arrows move among them; Shift+Tab moves the keys between
/// the glass and the sidebar, each keeping its cursor, the icons' included; in the sidebar Down goes from the icons'
/// last row to the group's name, whose ENTER opens its picker, to the filter box, which has the caret, and to the
/// list, Up leading back the same way.
pub(crate) fn shift_tab_moves_the_keys_between_the_glass_and_the_sidebar_whose_arrows_reach_its_icons_group_and_filter_box(
    tour: &mut Tour,
) {
    choose_mode(tour, PATTERNS);
    let clicked: CursorWords = tour.ask(&DoorStep::Cursor);
    tour.expect(
        clicked.mode.is_some(),
        "a click on a mode's icon leaves the icons without the keys",
    );
    let on_icons = cursor_after(tour, &["ArrowRight"]);
    let is_moved = on_icons.mode.is_some() && on_icons.mode != clicked.mode;
    tour.expect(is_moved, format!("Right on the mode icons moves to {:?}", on_icons.mode));
    let on_glass = cursor_after(tour, &[NEXT_REGION, "ArrowDown"]);
    tour.expect(on_glass.mode.is_none(), "the icons' cursor shows while the keys are on the glass");
    let back = cursor_after(tour, &[NEXT_REGION]);
    tour.expect(back.mode == on_icons.mode, format!("Shift+Tab came back to {:?}", back.mode));
    let glass_again = cursor_after(tour, &[NEXT_REGION]);
    tour.expect(glass_again.text == on_glass.text, "the glass's cursor moved while away");
    tour.press(&[NEXT_REGION]);
    choose_mode(tour, PATTERNS);
    let on_group = cursor_after(tour, &["ArrowDown", "ArrowDown"]);
    tour.expect(on_group.is_on_group, format!("Down from the icons' last row: {on_group:?}"));
    tour.press(&["Enter"]);
    let picker: Option<SubwindowShown> = tour.ask(&DoorStep::Subwindow);
    tour.expect(picker.is_some(), "ENTER on the group's name opens no picker");
    let in_box = cursor_after(tour, &["Escape", "ArrowDown"]);
    tour.expect(in_box.is_in_box, format!("Down from the group's name: {in_box:?}"));
    let in_list = cursor_after(tour, &["ArrowDown"]);
    tour.expect(
        !in_list.is_in_box && in_list.sidebar.is_some(),
        format!("Down from the filter box: {in_list:?}"),
    );
    let up = cursor_after(tour, &["ArrowUp", "ArrowUp", "ArrowUp"]);
    tour.expect(up.mode.is_some(), format!("Up from the list's top to the icons: {up:?}"));
    tour.stop();
}

/// A digit chooses the mode of its icon (1 top left, two rows of four) from the icons and from the list alike, the
/// keys then in the list; `[` and `]` show the mode before and after.
pub(crate) fn a_digit_chooses_its_icons_mode_and_the_brackets_step_a_mode(tour: &mut Tour) {
    let titles: Vec<String> = modes().into_iter().map(|(_, title)| title).collect();
    choose_mode(tour, PATTERNS);
    for (key, at) in [("2", 1), ("1", 0), ("]", 1), ("[", 0)] {
        tour.press(&[key]);
        let shown: SidebarShown = tour.ask(&DoorStep::Sidebar);
        tour.expect(shown.heading == titles[at], format!("{key} shows {}", shown.heading));
    }
    tour.stop();
}

/// J on a row of the sidebar's list opens the row's page; ESC goes back.
pub(crate) fn j_on_a_sidebar_row_opens_its_page(tour: &mut Tour) {
    let rows = choose_mode(tour, PATTERNS);
    let Some(row) = rows.first() else {
        return tour.fault("the Patterns mode lists no pattern");
    };
    tour.click_row(row);
    tour.press(&[JUMP]);
    let opened = tour.stop().shown.text;
    tour.expect(opened.contains(row.as_str()), format!("J on {row} opens a page without it"));
    tour.press(&["Escape"]);
    let caption = tour.stop().covering.caption;
    tour.expect(caption.is_empty(), format!("ESC from {row}'s page leaves {caption}"));
}

/// A click on a list's row gives the list the keys, whose Down moves to the next row; a click on the glass gives the
/// glass the keys, whose arrow moves from what was clicked.
pub(crate) fn a_click_gives_the_keys_to_where_it_lands_the_arrows_moving_on_from_there(
    tour: &mut Tour,
) {
    let rows = choose_mode(tour, PATTERNS);
    if let [first, second, ..] = rows.as_slice() {
        tour.click_row(first);
        let moved = cursor_after(tour, &["ArrowDown"]);
        tour.expect(
            moved.sidebar.as_ref() == Some(second),
            format!("Down after a click on {first} is on {:?}", moved.sidebar),
        );
    }
    let on_glass: CursorWords = tour.ask(&DoorStep::Cursor);
    let Some(clicked) = on_glass.text.clone() else {
        return tour.fault("the glass shows no cursor");
    };
    tour.click(&clicked);
    let moved = cursor_after(tour, &["ArrowRight"]);
    tour.expect(
        moved.text.is_some() && moved.text != on_glass.text,
        format!("Right after a click on {clicked} is on {:?}", moved.text),
    );
    tour.stop();
}

pub(crate) fn the_sidebars_list_keeps_its_cursor_in_view_as_it_moves_down(tour: &mut Tour) {
    let rows = choose_mode(tour, "Grooves");
    let _: serde_json::Value = tour.ask(&DoorStep::ClickBlank { in_sidebar: true });
    tour.press(&vec!["ArrowDown"; rows.len()]);
    let cursor: CursorWords = tour.ask(&DoorStep::Cursor);
    tour.expect(
        cursor.sidebar.as_ref() == rows.last(),
        format!("the sidebar's cursor is on {:?}", cursor.sidebar),
    );
    tour.expect(cursor.is_sidebar_in_view, "the sidebar's cursor is out of view");
    tour.stop();
}
