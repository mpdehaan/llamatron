// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's lists on the tour: a click on each mode's button shows its heading and its own list; the first row of
//! each kind of page a list opens opens it on ENTER, which names it; the search box is at the same place in every mode,
//! alone in its row; the list scrolls with its cursor in view as it moves down.

use std::collections::BTreeSet;

use llamatron_model::objects::generators::accompaniment;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_ux::actions::hint;
use llamatron_ux::testing::{item_names, UiDescriptionReader};
use llamatron_ux::window::input::UiClickCount;
use serde::Deserialize;

use crate::constants::{ADD, DOWN, ENTER, ESCAPE, LEFT, READY_MADE_KEY, RIGHT, UNDO, UP};
use crate::dialog_tabs::hold_the_cursors_row_whole;
use crate::keyboard::open_track_on;
use crate::tour::UiTour;
use crate::{UiClickedEdge, UiDoorStep, UiPageBox, UiSubwindowShown};

/// The sidebar's heading, its rows' words, and the boxes of its filter box, of its list, and of its scroll mark's track
/// and block where the mark shows.
#[derive(Deserialize, Debug)]
pub(crate) struct UiSidebarShown {
    heading: String,
    pub(crate) rows: Vec<String>,
    filter: Option<UiPageBox>,
    list: Option<UiPageBox>,
    track: Option<UiPageBox>,
    block: Option<UiPageBox>,
}

/// A mode of few items, and two places this close are one place.
pub(crate) const SCALES: &str = "Scales";
const SAME_PLACE: f64 = 0.5;
/// The most a scroll mark's block stands from where it belongs, its place and height rounded to whole pixels.
const WHOLE_PIXEL: f64 = 1.0;
/// A mode of many items, its key, and the items added to its list, more than the list's glass shows in the window's
/// least size.
pub(crate) const GROOVES: &str = "Grooves";
pub(crate) const GROOVES_KEY: &str = "Control+r";
const ADDED_ITEMS: usize = 24;
/// Presses of Down from a groove's page's tab that pass its last row, more than its rows.
const DOWNS_PAST_A_GROOVE: usize = 40;
/// A factory groove whose every second cell is late.
const SWINGING_GROOVE: &str = "8th swing 58";

/// The words of the glass's cursor and of the sidebar's, whether the glass's is in view inside the area it scrolls in,
/// whether the sidebar's row is in view inside the list's area, whether the keys are in the filter box, the action of
/// the top bar's, the foot's or the page's button they are on, and the words of the button of the context bar they
/// are on.
#[derive(Deserialize, Debug, PartialEq, Clone)]
pub(crate) struct UiCursorWords {
    pub(crate) text: Option<String>,
    pub(crate) is_in_view: bool,
    pub(crate) sidebar: Option<String>,
    is_sidebar_in_view: bool,
    pub(crate) is_in_box: bool,
    pub(crate) top_bar: Option<String>,
    pub(crate) context_bar: Option<String>,
    pub(crate) foot: Option<String>,
    page_button: Option<String>,
}

/// The sidebar's modes with what the button of each says under the pointer.
pub(crate) fn modes() -> Vec<(String, String)> {
    let with_hint = |mode: SidebarMode| (hint(mode.command()), mode.title().to_string());
    SidebarMode::ALL.into_iter().map(with_hint).collect()
}

/// The button of a mode's list clicked, by what it says under the pointer: the sidebar it then shows.
fn click_mode(tour: &mut UiTour, hint: &str) -> UiSidebarShown {
    let _: serde_json::Value = tour.ask(&UiDoorStep::Button { hint: hint.to_string() });
    tour.ask(&UiDoorStep::Sidebar)
}

/// The list of the mode with this title open, by a click on its button where it is not: the list's rows.
pub(crate) fn choose_mode(tour: &mut UiTour, title: &str) -> Vec<String> {
    let shown: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
    if shown.heading == title {
        return shown.rows;
    }
    let hint = modes().into_iter().find(|(_, other)| other == title).map(|(hint, _)| hint);
    click_mode(tour, &hint.unwrap_or_default()).rows
}

/// The list open, whichever mode's it is, closed by a second click on its button.
pub(crate) fn close_list(tour: &mut UiTour) {
    let shown: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
    if let Some((hint, _)) = modes().into_iter().find(|(_, title)| *title == shown.heading) {
        let closed = click_mode(tour, &hint);
        tour.expect(closed.heading.is_empty(), format!("{hint} again shows {}", closed.heading));
    }
}

pub(crate) fn a_click_on_each_modes_icon_shows_its_heading_and_its_list_whose_rows_open_their_pages(
    tour: &mut UiTour,
) {
    let mut first_box = None;
    close_list(tour);
    for (hint, title) in modes() {
        let shown = click_mode(tour, &hint);
        tour.stop_named(&title);
        tour.expect(shown.heading == title, format!("{hint} shows the heading {}", shown.heading));
        tour.expect(!shown.rows.is_empty(), format!("{hint} shows no rows"));
        the_filter_box_stands_still_alone_in_its_row(tour, &shown, &mut first_box);
        for row in first_row_of_each_kind_of_page(&title) {
            a_row_opens_its_page_on_enter(tour, &title, &row);
            choose_mode(tour, &title);
        }
    }
    close_list(tour);
}

/// The first row of each kind of page a mode's rows open, by the words the list shows.
fn first_row_of_each_kind_of_page(mode: &str) -> Vec<String> {
    let mut reader = UiDescriptionReader::new();
    reader.click_mode(mode);
    let mut rows = reader.sidebar().map(|sidebar| item_names(&sidebar.list)).unwrap_or_default();
    let mut kinds = BTreeSet::new();
    rows.retain(|row| {
        reader.click(row, UiClickCount::Single);
        let kind = reader.shown_place().map(|(kind, _)| kind.to_string());
        kinds.insert((kind, crate::tab_titles(&reader)))
    });
    rows
}

/// A groove that swings, its cells' amounts shown on its page, where the list's first row is no groove, all of whose
/// amounts are 0.
pub(crate) fn a_swinging_grooves_page_shows_its_amounts(tour: &mut UiTour) {
    choose_mode(tour, GROOVES);
    tour.click_row(SWINGING_GROOVE);
    let shown = tour.stop_named("a groove's amounts");
    tour.expect(shown.names(SWINGING_GROOVE), "the groove opens a page that does not name it");
    the_keys_stand_on_a_button_of_the_page_and_of_the_foot(tour);
    let _: serde_json::Value = tour.ask(&UiDoorStep::Back);
}

/// On a page opened from the sidebar's list, whose page and list both have buttons: Down past the list's last row
/// lands on the foot's first button; Right past the foot's last goes to the page, whose own first button Down past its
/// last row lands on; each a look of its own.
fn the_keys_stand_on_a_button_of_the_page_and_of_the_foot(tour: &mut UiTour) {
    let list: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
    let on_foot = cursor_after(tour, &vec![DOWN; list.rows.len()]);
    tour.expect(on_foot.foot.is_some(), format!("Down past the list's last row: {on_foot:?}"));
    tour.stop_named("the keys on a button of the foot");
    let buttons = tour.door_window(|window| window.foot_buttons().len());
    tour.press(&vec![RIGHT; buttons]);
    let downs = (0..DOWNS_PAST_A_GROOVE).map(|_| cursor_after(tour, &[DOWN]));
    let on_button = downs.into_iter().find(|on| on.page_button.is_some());
    tour.expect(on_button.is_some(), "Down past the page's rows reaches no button of the page");
    tour.stop_named("the keys on a button of the page");
}

/// A list's row clicked and ENTER pressed: the row's own page, walked, which names it; every other row opens a page of
/// the same kind, which the window's tests hold.
fn a_row_opens_its_page_on_enter(tour: &mut UiTour, mode: &str, row: &str) {
    tour.click_row(row);
    tour.press(&["Enter"]);
    let opened = tour.walk_page(&format!("{mode} {row}"));
    tour.expect(opened.names(row), format!("the row {row} opens a page that does not name it"));
}

/// The filter box in the same place in every mode, alone in its row, which it fills from end to end.
fn the_filter_box_stands_still_alone_in_its_row(
    tour: &mut UiTour,
    shown: &UiSidebarShown,
    first_box: &mut Option<(f64, f64, f64, f64)>,
) {
    let (Some(filter), Some(list)) = (shown.filter, shown.list) else {
        return tour.fault("the sidebar has no filter box");
    };
    let is_alone = (filter.left - list.left).abs() < SAME_PLACE
        && (filter.left + filter.width - (list.left + list.width)).abs() < SAME_PLACE;
    tour.expect(is_alone, format!("the filter box {filter:?} is as wide as the list {list:?}"));
    let standing = (filter.left, filter.top, filter.height, filter.left + filter.width);
    let first = *first_box.get_or_insert(standing);
    tour.expect(
        first == standing,
        format!(
            "the filter box's left, top, height and its row's end are {standing:?}, not {first:?}"
        ),
    );
}

/// Where the cursor stands after keys pressed in turn.
pub(crate) fn cursor_after(tour: &mut UiTour, keys: &[&str]) -> UiCursorWords {
    tour.press(keys);
    tour.ask(&UiDoorStep::Cursor)
}

/// Left past the page's left edge goes to the open list, the page's cursor staying where it is (1454 A, the user's rule
/// of 2026-12-14), and Right back to the page; and Up from the list's top goes to the filter box, which has the caret.
pub(crate) fn the_arrows_move_the_keys_between_the_page_the_sidebars_list_and_its_search_box(
    tour: &mut UiTour,
) {
    choose_mode(tour, GROOVES);
    let _: serde_json::Value = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: false });
    let on_page: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
    let in_list = cursor_after(tour, &[LEFT]);
    tour.expect(
        in_list.sidebar.is_some(),
        format!("Left past the page goes to the sidebar's list: {in_list:?}"),
    );
    let page_again = cursor_after(tour, &[RIGHT]);
    tour.expect(page_again.text == on_page.text, "the page's cursor moved while away");
    let in_box = cursor_after(tour, &[LEFT, UP]);
    tour.expect(in_box.is_in_box, format!("Up from the list's top: {in_box:?}"));
    tour.press(&[DOWN]);
    tour.stop();
}

/// In every mode, the mode chosen by a press on its button, which shows that mode's heading, then one press on its
/// first row, each pressed as a person's mouse presses it, shows that row's page at once; ESC goes back.
pub(crate) fn one_click_on_a_row_just_after_a_mode_changes_shows_its_page(tour: &mut UiTour) {
    close_list(tour);
    for (hint, mode) in modes() {
        tour.press_in_sidebar(&hint);
        let shown: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
        tour.expect(shown.heading == mode, format!("a press on {hint} shows {}", shown.heading));
        let Some(row) = shown.rows.into_iter().next() else {
            continue;
        };
        tour.press_in_sidebar(&row);
        let opened = tour.stop();
        tour.expect(
            opened.names(&row),
            format!(
                "one click on {mode}'s {row} just after the mode changed shows {}",
                opened.covering.caption
            ),
        );
        tour.press(&["Escape"]);
    }
}

/// A click on a list's row gives the list the keys, whose Down moves to the next row, showing its page, which ESC
/// closes; a click on the glass gives the glass the keys, whose arrow moves from what was clicked.
pub(crate) fn a_click_gives_the_keys_to_where_it_lands_the_arrows_moving_on_from_there(
    tour: &mut UiTour,
) {
    let rows = choose_mode(tour, GROOVES);
    if let [first, second, ..] = rows.as_slice() {
        tour.click_row(first);
        let moved = cursor_after(tour, &[DOWN]);
        tour.expect(
            moved.sidebar.as_ref() == Some(second),
            format!("Down after a click on {first} is on {:?}", moved.sidebar),
        );
        tour.press(&["Escape"]);
    }
    // The keys still in the list, the glass shows no cursor until a click on Arrange's first track gives it the keys.
    let on_glass: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(on_glass.text.is_none(), format!("the glass shows {:?} too", on_glass.text));
    let clicked = crate::test_arrange().tracks().next().map(|track| track.name.clone());
    let clicked = clicked.unwrap_or_default();
    tour.click(&clicked);
    let moved = cursor_after(tour, &[RIGHT]);
    tour.expect(
        moved.text.is_some() && moved.text.as_ref() != Some(&clicked),
        format!("Right after a click on {clicked} is on {:?}", moved.text),
    );
    tour.stop();
}

pub(crate) fn the_sidebars_list_keeps_its_cursor_in_view_as_it_moves_down(tour: &mut UiTour) {
    let rows = choose_mode(tour, GROOVES);
    let _: serde_json::Value = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: true });
    // Up past every row reaches the filter box, wherever the cursor starts.
    tour.press(&vec![UP; rows.len()]);
    tour.press(&vec![DOWN; rows.len()]);
    // A click on the case beside a row, where no bar is, does nothing.
    let text = rows.last().cloned().unwrap_or_default();
    let _: serde_json::Value =
        tour.ask(&UiDoorStep::ClickEdge { text, edge: UiClickedEdge::Window });
    let cursor: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(
        cursor.sidebar.as_ref() == rows.last(),
        format!("the sidebar's cursor is on {:?}", cursor.sidebar),
    );
    tour.expect(cursor.is_sidebar_in_view, "the sidebar's cursor is out of view");
    // The cursor's outline on a row whose page it shows, with its dot.
    tour.press(&[UP]);
    tour.stop_named("the sidebar's list's cursor");
}

/// Where the scroll mark's block reaches in its track: its top's and its bottom's distances from the track's top and
/// bottom, in pixels; none where the mark is not shown.
fn block_place(shown: &UiSidebarShown) -> Option<(f64, f64)> {
    let (track, block) = (shown.track?, shown.block?);
    let from_top = block.top - track.top;
    let from_bottom = (track.top + track.height) - (block.top + block.height);
    Some((from_top, from_bottom))
}

/// The list's first row or its last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UiListEnd {
    First,
    Last,
}

/// The sidebar's cursor on the list's row at one end, and the scroll mark's block at the same end of its track, clear
/// of the other.
fn expect_block_at_an_end(tour: &mut UiTour, row: Option<&String>, end: UiListEnd) {
    let cursor: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
    let is_on_row =
        row.zip(cursor.sidebar.as_ref()).is_some_and(|(row, words)| row.contains(words.as_str()));
    tour.expect(
        is_on_row,
        format!("the cursor at the list's {end:?} row {row:?} is on {:?}", cursor.sidebar),
    );
    let shown: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
    let place = block_place(&shown);
    let is_at_end = place.is_some_and(|(from_top, from_bottom)| {
        let (near, far) = match end {
            UiListEnd::First => (from_top, from_bottom),
            UiListEnd::Last => (from_bottom, from_top),
        };
        near <= WHOLE_PIXEL && far > WHOLE_PIXEL
    });
    tour.expect(is_at_end, format!("at the list's {end:?} row the block is at {place:?}"));
}

/// In the window's least size, a list longer than its glass, the Grooves list once grooves are added as a person adds
/// them, shows its scroll mark at its right edge, the block at the track's top while the list shows its first rows and
/// at its bottom while it shows its last; a list of few rows shows none (LCD.8). What is added is undone after.
pub(crate) fn the_sidebars_scroll_mark_shows_where_a_long_list_stands_and_none_beside_a_short_one(
    tour: &mut UiTour,
) {
    tour.at_least_size(the_scroll_mark_follows_a_long_list_and_stands_beside_no_short_one);
}

/// In the window's least size, the ready-made bars that the Bar of the first track's Accompaniment offers, a dialog's
/// list longer than its glass, gone down row by row to the last: the cursor's row shows whole at each.
pub(crate) fn a_dialogs_list_shows_the_cursors_row_whole_down_to_its_last(tour: &mut UiTour) {
    open_track_on(tour, accompaniment::MSG_TAB_LABEL);
    tour.turn_on_switches();
    tour.click(accompaniment::MSG_BAR_LABEL);
    tour.press(&[ENTER, READY_MADE_KEY]);
    let bars: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    let offered = bars.map(|bars| bars.rows).unwrap_or_default();
    tour.expect(!offered.is_empty(), "no ready-made bar is offered");
    tour.at_least_size(|tour| {
        for name in &offered {
            hold_the_cursors_row_whole(tour, name);
            tour.press(&[DOWN]);
        }
    });
    tour.press(&[ESCAPE]);
}

fn the_scroll_mark_follows_a_long_list_and_stands_beside_no_short_one(tour: &mut UiTour) {
    choose_mode(tour, GROOVES);
    for _ in 0..ADDED_ITEMS {
        let _: serde_json::Value = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: true });
        tour.press(&[ADD]);
    }
    let rows = choose_mode(tour, GROOVES);
    let _: serde_json::Value = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: true });
    // Up past every row reaches the filter box, wherever the cursor starts, and Down through every row the list's last.
    tour.press(&vec![UP; rows.len()]);
    tour.press(&vec![DOWN; rows.len()]);
    expect_block_at_an_end(tour, rows.last(), UiListEnd::Last);
    tour.name_look("the sidebar's scroll mark");
    // Up from the last row through every row above it reaches the list's first row.
    tour.press(&vec![UP; rows.len() - 1]);
    expect_block_at_an_end(tour, rows.first(), UiListEnd::First);
    tour.press(&[UNDO; ADDED_ITEMS]);
    choose_mode(tour, SCALES);
    let short: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
    tour.expect(
        short.track.is_none(),
        format!("a list of few rows shows a scroll mark {:?}", short.track),
    );
}
