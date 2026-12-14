// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's lists on the tour: a click on each mode's icon shows its heading and its own list; every row of every
//! group opens its page on ENTER, which names it; the filter box stands still from mode to mode, the pattern group beside it in the Patterns mode
//! alone; the pattern group's name opens a picker of the groups; the list keeps its cursor in view as it moves down.

use llamatron_ux::captured_pages::capture_file::UiCaptureFile;
use llamatron_ux::captured_pages::sidebar_capture::UiSidebarCapture;
use llamatron_ux::description::sidebar::{UiModeId, MODES_A_ROW};
use serde::Deserialize;

use crate::details::JUMP;
use crate::tour::UiTour;
use crate::{UiDoorStep, UiPageBox, UiSubwindowShown};

/// The sidebar's heading, its rows' words, and the boxes of its filter box and of the pattern group's dropdown.
#[derive(Deserialize, Debug)]
struct UiSidebarShown {
    heading: String,
    rows: Vec<String>,
    filter: Option<UiPageBox>,
    group: Option<UiPageBox>,
}

/// What the pattern group says under the pointer, and the title of the picker it opens.
const PATTERN_GROUP: &str = "Pattern group";
/// The mode whose list has groups, the mode with no items, the mode whose rows open the draws' page, and two places
/// this close are one place.
const PATTERNS: &str = "Patterns";
const GENERATORS: &str = "Generators";
pub(crate) const DRAWS: &str = "Draws";
const SAME_PLACE: f64 = 0.5;

/// The words of the glass's cursor and of the sidebar's, whether the sidebar's row is in view inside the list's area,
/// and what the mode icon under the icons' cursor says under the pointer, where the keys are on the icons.
#[derive(Deserialize, Debug, PartialEq, Clone)]
struct UiCursorWords {
    text: Option<String>,
    sidebar: Option<String>,
    is_sidebar_in_view: bool,
    mode: Option<String>,
    is_on_group: bool,
    is_in_box: bool,
    top_bar: Option<String>,
}

/// The sidebar's modes with what each says under the pointer.
fn modes() -> Vec<(String, String)> {
    crate::first_sidebar().modes.into_iter().map(|mode| (mode.hint, mode.title)).collect()
}

/// The names of the Patterns mode's groups.
fn pattern_groups() -> Vec<String> {
    let capture: UiSidebarCapture = UiCaptureFile::Sidebar.read();
    let patterns = capture.lists.into_iter().find(|list| list.mode == UiModeId::Patterns);
    patterns
        .map(|list| list.groups.into_iter().filter_map(|group| group.group).collect())
        .unwrap_or_default()
}

/// The rows of items the sidebar shows, its last row, which adds an item, left out.
fn items(shown: &UiSidebarShown) -> Vec<String> {
    let sidebar = crate::first_sidebar();
    let new_row =
        sidebar.list.rows.iter().find(|row| row.is_new_item).map(|row| row.name().to_string());
    shown.rows.iter().filter(|row| Some(*row) != new_row.as_ref()).cloned().collect()
}

/// A mode's icon clicked, by what it says under the pointer: the sidebar it then shows.
fn click_mode(tour: &mut UiTour, hint: &str) -> UiSidebarShown {
    let _: serde_json::Value = tour.ask(&UiDoorStep::Button { hint: hint.to_string() });
    tour.ask(&UiDoorStep::Sidebar)
}

/// The mode with this title chosen by its icon: the sidebar it then shows.
pub(crate) fn choose_mode(tour: &mut UiTour, title: &str) -> Vec<String> {
    let hint = modes().into_iter().find(|(_, other)| other == title).map(|(hint, _)| hint);
    click_mode(tour, &hint.unwrap_or_default()).rows
}

/// A group of the Patterns mode chosen by its picker.
fn choose_group(tour: &mut UiTour, group: &str) {
    let _: serde_json::Value = tour.ask(&UiDoorStep::Button { hint: PATTERN_GROUP.into() });
    tour.click(group);
}

pub(crate) fn a_click_on_each_modes_icon_shows_its_heading_and_its_list_and_each_row_opens_its_page_on_enter(
    tour: &mut UiTour,
) {
    let mut first_box = None;
    for (hint, title) in modes() {
        let shown = click_mode(tour, &hint);
        tour.stop();
        tour.expect(shown.heading == title, format!("{hint} shows the heading {}", shown.heading));
        let has_rows = !items(&shown).is_empty();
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
        let groups = if title == PATTERNS { pattern_groups() } else { vec![String::new()] };
        for group in groups {
            if !group.is_empty() {
                choose_group(tour, &group);
            }
            let rows: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
            for row in items(&rows) {
                every_row_opens_its_page_on_enter(tour, &title, &row);
                click_mode(tour, &hint);
            }
        }
    }
}

/// A row clicked and ENTER pressed: the row's own page, walked, which names it.
fn every_row_opens_its_page_on_enter(tour: &mut UiTour, mode: &str, row: &str) {
    tour.click_row(row);
    tour.press(&["Enter"]);
    let text = tour.walk_page(&format!("{mode} {row}")).shown.text;
    tour.expect(text.contains(row), format!("the row {row} opens a page that does not name it"));
}

/// The filter box in the same place in every mode, its row's end too, the pattern group beside it in the Patterns
/// mode alone.
fn the_filter_box_stands_still_filling_its_row_but_where_the_pattern_group_stands_beside_it(
    tour: &mut UiTour,
    shown: &UiSidebarShown,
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
    tour: &mut UiTour,
) {
    let capture: UiSidebarCapture = UiCaptureFile::Sidebar.read();
    let patterns = capture.lists.iter().find(|list| list.mode == UiModeId::Patterns);
    let groups = patterns.map(|list| list.groups.clone()).unwrap_or_default();
    let second = groups.get(1).expect("the set has two pattern groups");
    let (Some(first_name), Some(second_name)) = (&groups[0].group, &second.group) else {
        panic!("the pattern groups are named");
    };
    choose_mode(tour, PATTERNS);
    let glass = tour.stop().shown.text;
    let _: serde_json::Value = tour.ask(&UiDoorStep::Button { hint: PATTERN_GROUP.into() });
    let picker: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    let is_groups = picker.as_ref().is_some_and(|picker| {
        picker.is_in_place && picker.rows.iter().any(|row| row.trim() == first_name)
    });
    tour.expect(is_groups, format!("the pattern group opens {picker:?}"));
    tour.click(second_name);
    let closed: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    tour.expect(closed.is_none(), "a click on a group leaves its picker open");
    let shown: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
    tour.expect(items(&shown) == second.names, format!("{second_name} shows {:?}", shown.rows));
    let after = tour.stop().shown.text;
    tour.expect(after == glass, "choosing a pattern group changes the glass");
}

/// Where the cursor stands after keys pressed in turn.
fn cursor_after(tour: &mut UiTour, keys: &[&str]) -> UiCursorWords {
    tour.press(keys);
    tour.ask(&UiDoorStep::Cursor)
}

/// A click on a mode's icon, at the top bar's left, gives the icons the keys, whose arrows move among them; Right past
/// the icons' row goes on to the top bar, Down from it to the glass, and Left past the glass's left edge comes back to
/// the icons, each keeping its cursor (1454 A); Down from the icons goes to the sidebar's list, and Up from the list's
/// top to the filter box, which has the caret, to the group's name, whose ENTER opens its picker, and to the icons.
pub(crate) fn the_arrows_move_the_keys_between_the_glass_and_the_sidebar_whose_arrows_reach_its_icons_group_and_filter_box(
    tour: &mut UiTour,
) {
    choose_mode(tour, PATTERNS);
    let clicked: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(
        clicked.mode.is_some(),
        "a click on a mode's icon leaves the icons without the keys",
    );
    let on_icons = cursor_after(tour, &["ArrowRight"]);
    let is_moved = on_icons.mode.is_some() && on_icons.mode != clicked.mode;
    tour.expect(is_moved, format!("Right on the mode icons moves to {:?}", on_icons.mode));
    let mut row_end = on_icons;
    let mut on_glass = cursor_after(tour, &["ArrowRight"]);
    for _ in 0..MODES_A_ROW.unsigned_abs() {
        if on_glass.mode.is_none() {
            break;
        }
        row_end = on_glass;
        on_glass = cursor_after(tour, &["ArrowRight"]);
    }
    tour.expect(on_glass.top_bar.is_some(), "Right past the icons' row reaches the top bar");
    let on_glass = cursor_after(tour, &["ArrowDown"]);
    let back = cursor_after(tour, &["ArrowLeft"]);
    tour.expect(
        back.mode == row_end.mode,
        format!("Left past the glass came back to {:?}", back.mode),
    );
    let glass_again = cursor_after(tour, &["ArrowRight"]);
    tour.expect(glass_again.text == on_glass.text, "the glass's cursor moved while away");
    tour.press(&["ArrowLeft"]);
    choose_mode(tour, PATTERNS);
    let in_list = cursor_after(tour, &["ArrowDown"]);
    tour.expect(
        in_list.mode.is_none() && in_list.sidebar.is_some(),
        format!("Down from the icons: {in_list:?}"),
    );
    let in_box = cursor_after(tour, &["ArrowUp"]);
    tour.expect(in_box.is_in_box, format!("Up from the list's top: {in_box:?}"));
    let on_group = cursor_after(tour, &["ArrowUp"]);
    tour.expect(on_group.is_on_group, format!("Up from the filter box: {on_group:?}"));
    tour.press(&["Enter"]);
    let picker: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    tour.expect(picker.is_some(), "ENTER on the group's name opens no picker");
    let up = cursor_after(tour, &["Escape", "ArrowUp"]);
    tour.expect(up.mode.is_some(), format!("Up from the group's name to the icons: {up:?}"));
    tour.stop();
}

/// A digit chooses the mode of its icon (1 at the left of the row of six) from the icons and from the list alike, the
/// keys then in the list; `[` and `]` show the mode before and after.
pub(crate) fn a_digit_chooses_its_icons_mode_and_the_brackets_step_a_mode(tour: &mut UiTour) {
    let titles: Vec<String> = modes().into_iter().map(|(_, title)| title).collect();
    choose_mode(tour, PATTERNS);
    for (key, at) in [("2", 1), ("1", 0), ("]", 1), ("[", 0)] {
        tour.press(&[key]);
        let shown: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
        tour.expect(shown.heading == titles[at], format!("{key} shows {}", shown.heading));
    }
    tour.stop();
}

/// In every mode, the mode chosen by a click on its icon, then one click on its first row, each pressed as a person's
/// mouse presses it, shows that row's page at once; ESC goes back.
pub(crate) fn one_click_on_a_row_just_after_a_mode_changes_shows_its_page(tour: &mut UiTour) {
    for (hint, mode) in modes() {
        let _: serde_json::Value = tour.ask(&UiDoorStep::PressInSidebar { text: hint });
        let shown: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
        let Some(row) = items(&shown).into_iter().next() else {
            continue;
        };
        let _: serde_json::Value = tour.ask(&UiDoorStep::PressInSidebar { text: row.clone() });
        let opened = tour.stop().shown.text;
        tour.expect(
            opened.contains(row.as_str()),
            format!("one click on {mode}'s {row} just after the mode changed shows {opened}"),
        );
        tour.press(&["Escape"]);
    }
}

/// J on a row of the sidebar's list opens the row's page; ESC goes back.
pub(crate) fn j_on_a_sidebar_row_opens_its_page(tour: &mut UiTour) {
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

/// A click on a list's row gives the list the keys, whose Down moves to the next row, showing its page, which ESC
/// closes; a click on the glass gives the glass the keys, whose arrow moves from what was clicked.
pub(crate) fn a_click_gives_the_keys_to_where_it_lands_the_arrows_moving_on_from_there(
    tour: &mut UiTour,
) {
    let rows = choose_mode(tour, PATTERNS);
    if let [first, second, ..] = rows.as_slice() {
        tour.click_row(first);
        let moved = cursor_after(tour, &["ArrowDown"]);
        tour.expect(
            moved.sidebar.as_ref() == Some(second),
            format!("Down after a click on {first} is on {:?}", moved.sidebar),
        );
        tour.press(&["Escape"]);
    }
    // The keys still in the list, the glass shows no cursor until a click on Arrange's first track gives it the keys.
    let on_glass: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(on_glass.text.is_none(), format!("the glass shows {:?} too", on_glass.text));
    let clicked = crate::capture_arrange().tracks().next().map(|track| track.name.clone());
    let clicked = clicked.unwrap_or_default();
    tour.click(&clicked);
    let moved = cursor_after(tour, &["ArrowRight"]);
    tour.expect(
        moved.text.is_some() && moved.text.as_ref() != Some(&clicked),
        format!("Right after a click on {clicked} is on {:?}", moved.text),
    );
    tour.stop();
}

pub(crate) fn the_sidebars_list_keeps_its_cursor_in_view_as_it_moves_down(tour: &mut UiTour) {
    let rows = choose_mode(tour, "Grooves");
    let _: serde_json::Value = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: true });
    tour.press(&vec!["ArrowDown"; rows.len()]);
    let cursor: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(
        cursor.sidebar.as_ref() == rows.last(),
        format!("the sidebar's cursor is on {:?}", cursor.sidebar),
    );
    tour.expect(cursor.is_sidebar_in_view, "the sidebar's cursor is out of view");
    tour.stop();
}
