// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's lists on the tour: a click on each mode's icon shows its heading and its own list; the first row of
//! each kind of page a list opens opens it on ENTER, which names it; the search box stands still from mode to mode, alone in its row;
//! a click on a group's heading folds it; the list keeps its cursor in view as it moves down; a pattern dragged over
//! another group's heading outlines the heading.

use std::collections::BTreeSet;

use llamatron_model::objects::generators::accompaniment;
use llamatron_model::objects::generators::ready_bars::READY_BARS;
use llamatron_model::pages::lists::ListGroupKind;
use llamatron_ux::description::sidebar::MODES_A_ROW;
use llamatron_ux::testing::UiDescriptionReader;
use llamatron_ux::window::input::UiClickCount;
use serde::Deserialize;

use crate::arrange::UiDragShown;
use crate::constants::{
    ADD, DOWN, ENTER, ESCAPE, LEFT, MIDDLE_WINDOW, READY_MADE_KEY, RIGHT, SINGLE_CLICK, UNDO, UP,
};
use crate::dialog_tabs::{hold_the_cursors_row_whole, problems_of_rule};
use crate::menus::longest_name;
use crate::tour::{kind_of, UiTour};
use crate::{UiDoorStep, UiPageBox, UiSubwindowShown};

/// The sidebar's heading, its rows' words, how many group headings stand above its first row, the boxes of its
/// filter box, of the filter box's row, and of its scroll mark's track and block where the mark shows, how far right
/// its rows' pictures reach, and how far the page's glass ends below the sidebar's.
#[derive(Deserialize, Debug)]
pub(crate) struct UiSidebarShown {
    heading: String,
    pub(crate) rows: Vec<String>,
    pub(crate) headings_above: usize,
    filter: Option<UiPageBox>,
    filter_row: Option<UiPageBox>,
    track: Option<UiPageBox>,
    block: Option<UiPageBox>,
    icons_right: Option<f64>,
    glass_gap: Option<f64>,
}

/// The layout rule that the sidebar's list ends on a whole row.
const WHOLE_FOOT_RULE: &str = "43:";
/// The mode whose list has groups, the mode with no items, and two places this close are one place.
pub(crate) const PATTERNS: &str = "Patterns";
/// The keys that choose the Scales mode and the Patterns mode.
const SCALES_KEY: &str = "Control+l";
pub(crate) const PATTERNS_KEY: &str = "Control+p";
const GENERATORS: &str = "Generators";
const SAME_PLACE: f64 = 0.5;
/// The most a scroll mark's block stands from where it belongs, its place and height rounded to whole pixels.
const WHOLE_PIXEL: f64 = 1.0;
/// The mode whose list the scroll mark is walked on, and the items added to a list, more than the list's glass shows in
/// the window's least size.
const GROOVES: &str = "Grooves";
const ADDED_ITEMS: usize = 24;
/// Presses of Down from a groove's page's tab that pass its last row, more than its rows.
const DOWNS_PAST_A_GROOVE: usize = 40;
/// A factory groove whose every second cell is late.
const SWINGING_GROOVE: &str = "8th swing 58";

/// The words of the glass's cursor and of the sidebar's, whether the glass's is in view inside the area it scrolls in,
/// whether the sidebar's row is in view inside the list's area, what the mode icon under the icons' cursor says under the pointer, where the keys are on the icons, whether they
/// are in the filter box, and the action of the top bar's, the foot's or the page's button they are on.
#[derive(Deserialize, Debug, PartialEq, Clone)]
pub(crate) struct UiCursorWords {
    pub(crate) text: Option<String>,
    pub(crate) is_in_view: bool,
    pub(crate) sidebar: Option<String>,
    is_sidebar_in_view: bool,
    pub(crate) mode: Option<String>,
    pub(crate) is_in_box: bool,
    pub(crate) top_bar: Option<String>,
    pub(crate) foot: Option<String>,
    page_button: Option<String>,
}

/// The sidebar's modes with what each says under the pointer.
pub(crate) fn modes() -> Vec<(String, String)> {
    crate::first_sidebar().modes.into_iter().map(|mode| (mode.hint, mode.title)).collect()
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

pub(crate) fn a_click_on_each_modes_icon_shows_its_heading_and_its_list_whose_rows_open_their_pages(
    tour: &mut UiTour,
) {
    let mut first_box = None;
    for (hint, title) in modes() {
        let shown = click_mode(tour, &hint);
        tour.stop_named(&title);
        tour.expect(shown.heading == title, format!("{hint} shows the heading {}", shown.heading));
        let is_level = shown.glass_gap.is_some_and(|gap| gap.abs() < SAME_PLACE);
        tour.expect(
            is_level,
            format!("{title}: the page's glass ends {:?} px below the sidebar's", shown.glass_gap),
        );
        let has_rows = !shown.rows.is_empty();
        tour.expect(
            has_rows != (title == GENERATORS),
            format!("{hint} shows {} rows", shown.rows.len()),
        );
        the_filter_box_stands_still_alone_in_its_row(tour, &shown, &mut first_box);
        for row in first_row_of_each_kind_of_page(&title) {
            a_row_opens_its_page_on_enter(tour, &title, &row);
            click_mode(tour, &hint);
        }
    }
}

/// The first row of each kind of page a mode's rows open: a melodic pattern's and a kit pattern's, which show other
/// tabs. Each by the words the list shows.
fn first_row_of_each_kind_of_page(mode: &str) -> Vec<String> {
    let mut reader = UiDescriptionReader::new();
    reader.click_mode(mode);
    let mut rows = reader.sidebar().map(|sidebar| sidebar.list.rows.clone()).unwrap_or_default();
    let mut kinds = BTreeSet::new();
    rows.retain(|row| {
        row.is_item() && {
            reader.click(row.name(), UiClickCount::Single);
            let caption = reader.caption().unwrap_or_default();
            kinds.insert((kind_of(&caption), crate::tab_titles(&reader)))
        }
    });
    rows.into_iter().filter_map(|row| row.cells.into_iter().next()).collect()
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
    let on_page = cursor_after(tour, &[DOWN; DOWNS_PAST_A_GROOVE]);
    tour.expect(on_page.page_button.is_some(), format!("Down past the page's rows: {on_page:?}"));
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
    let (Some(filter), Some(row)) = (shown.filter, shown.filter_row) else {
        return tour.fault("the sidebar has no filter box");
    };
    let is_alone = (filter.left - row.left).abs() < SAME_PLACE
        && (filter.left + filter.width - (row.left + row.width)).abs() < SAME_PLACE;
    tour.expect(is_alone, format!("the filter box {filter:?} fills its row {row:?}"));
    let standing = (filter.left, filter.top, filter.height, filter.left + filter.width);
    let first = *first_box.get_or_insert(standing);
    tour.expect(
        first == standing,
        format!(
            "the filter box's left, top, height and its row's end are {standing:?}, not {first:?}"
        ),
    );
}

/// The Patterns mode's list heading every group of the set's: a click on the mark of the first group's heading folds
/// its patterns under it (LCD.8, 3438 A), the glass left as it is.
pub(crate) fn a_click_on_a_groups_heading_folds_it_leaving_the_glass_as_it_is(tour: &mut UiTour) {
    let groups = crate::pattern_groups(PATTERNS);
    let [(_, first_names), ..] = groups.as_slice() else { panic!("the set has a pattern group") };
    choose_mode(tour, PATTERNS);
    let glass = tour.stop().shown.text;
    let sidebar = crate::first_sidebar();
    let heading = sidebar.list.rows.iter().find(|row| row.group.is_some());
    let mark = heading.and_then(|row| row.mark.as_ref()).map(|mark| mark.target);
    tour.click_place(mark.expect("a group's heading has its mark"), SINGLE_CLICK);
    let folded = tour.stop_named("a folded pattern group");
    tour.expect(folded.shown.text == glass, "folding a pattern group changes the glass");
    let shown: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
    let is_folded = !first_names.iter().any(|name| shown.rows.contains(name));
    tour.expect(is_folded, format!("the folded group still shows {:?}", shown.rows));
}

/// The Patterns mode's list as the window opens, every pattern under its group's heading: the second group's first
/// pattern dragged over the first group's heading and not let go is drawn as joining that group, the heading outlined
/// heavy; ESC puts it back.
pub(crate) fn a_pattern_dragged_over_another_groups_heading_is_drawn_outlining_the_heading(
    tour: &mut UiTour,
) {
    let groups = crate::pattern_groups(PATTERNS);
    let [(first_name, _), (_, second_names), ..] = groups.as_slice() else {
        panic!("the set has two pattern groups")
    };
    let moved = second_names.first().expect("the second group holds a pattern").clone();
    let joined = ListGroupKind::Named(first_name.clone());
    let sidebar = crate::first_sidebar();
    let heading = sidebar.list.rows.iter().find(|row| row.group.as_ref() == Some(&joined));
    let heading =
        heading.expect("every pattern shows under its group's heading").name().to_string();
    choose_mode(tour, PATTERNS);
    let dragged = UiDoorStep::DragRowOver { from: moved.clone(), onto: heading };
    let shown: UiDragShown = tour.ask(&dragged);
    tour.expect(
        shown.is_outline_drawn(&moved),
        format!("the drag of {moved} over the heading of {first_name} is drawn: {shown:?}"),
    );
    tour.press(&[ESCAPE]);
}

/// Where the cursor stands after keys pressed in turn.
pub(crate) fn cursor_after(tour: &mut UiTour, keys: &[&str]) -> UiCursorWords {
    tour.press(keys);
    tour.ask(&UiDoorStep::Cursor)
}

/// A click on a mode's icon, at the top bar's left, gives the icons the keys, whose arrows move among them; Right past
/// the icons' row goes on to the top bar, Down from it to the glass, and Left past the glass's left edge goes to the
/// sidebar's list, never the icons, the glass keeping its cursor (1454 A, the user's rule of 2026-12-14); Down from the icons goes to the sidebar's list, and Up from the list's
/// top to the filter box, which has the caret, and from it to the icons.
pub(crate) fn the_arrows_move_the_keys_between_the_glass_and_the_sidebar_whose_arrows_reach_its_icons_and_search_box(
    tour: &mut UiTour,
) {
    choose_mode(tour, PATTERNS);
    let clicked: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(
        clicked.mode.is_some(),
        "a click on a mode's icon leaves the icons without the keys",
    );
    let on_icons = cursor_after(tour, &[RIGHT]);
    let is_moved = on_icons.mode.is_some() && on_icons.mode != clicked.mode;
    tour.expect(is_moved, format!("Right on the mode icons moves to {:?}", on_icons.mode));
    let mut on_glass = cursor_after(tour, &[RIGHT]);
    for _ in 0..MODES_A_ROW.unsigned_abs() {
        if on_glass.mode.is_none() {
            break;
        }
        on_glass = cursor_after(tour, &[RIGHT]);
    }
    tour.expect(on_glass.top_bar.is_some(), "Right past the icons' row reaches the top bar");
    let on_glass = cursor_after(tour, &[DOWN]);
    let back = cursor_after(tour, &[LEFT]);
    tour.expect(
        back.mode.is_none() && back.sidebar.is_some(),
        format!("Left past the glass goes to the sidebar's list, not the mode keys: {back:?}"),
    );
    let glass_again = cursor_after(tour, &[RIGHT]);
    tour.expect(glass_again.text == on_glass.text, "the glass's cursor moved while away");
    tour.press(&[LEFT]);
    choose_mode(tour, PATTERNS);
    let in_list = cursor_after(tour, &[DOWN]);
    tour.expect(
        in_list.mode.is_none() && in_list.sidebar.is_some(),
        format!("Down from the icons: {in_list:?}"),
    );
    let in_box = cursor_after(tour, &[UP]);
    tour.expect(in_box.is_in_box, format!("Up from the list's top: {in_box:?}"));
    let up = cursor_after(tour, &[UP]);
    tour.expect(up.mode.is_some(), format!("Up from the filter box to the icons: {up:?}"));
    tour.stop();
}

/// Ctrl+L and Ctrl+P choose the modes of their icons (Scales second, Patterns first in the row of six) from the icons
/// and from the list alike, the keys then in the list; `[` and `]` show the mode before and after.
pub(crate) fn a_control_key_chooses_its_icons_mode_and_the_brackets_step_a_mode(tour: &mut UiTour) {
    let titles: Vec<String> = modes().into_iter().map(|(_, title)| title).collect();
    choose_mode(tour, PATTERNS);
    for (key, at) in [(SCALES_KEY, 1), (PATTERNS_KEY, 0), ("]", 1), ("[", 0)] {
        tour.press(&[key]);
        let shown: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
        tour.expect(shown.heading == titles[at], format!("{key} shows {}", shown.heading));
    }
    tour.stop();
}

/// In every mode, the mode chosen by a press on its icon, which shows that mode's heading, then one press on its
/// first row, each pressed as a person's mouse presses it, shows that row's page at once; ESC goes back.
pub(crate) fn one_click_on_a_row_just_after_a_mode_changes_shows_its_page(tour: &mut UiTour) {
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
    let rows = choose_mode(tour, PATTERNS);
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
    tour.press(&vec![DOWN; rows.len()]);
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
/// at its bottom while it shows its last; a list with no rows shows none (LCD.8). A long list of patterns shows its
/// mark right of its rows' pictures, never over them. What is added is undone after.
pub(crate) fn the_sidebars_scroll_mark_shows_where_a_long_list_stands_and_none_beside_a_short_one(
    tour: &mut UiTour,
) {
    tour.at_least_size(the_scroll_mark_follows_a_long_list_and_stands_beside_no_short_one);
}

/// In the window's least size, the ready-made bars an Accompaniment's Bar offers, a dialog's list longer than its
/// glass, gone down row by row to the last: the cursor's row shows whole at each. The Accompaniment is added first, and
/// taken out after.
pub(crate) fn a_dialogs_list_shows_the_cursors_row_whole_down_to_its_last(tour: &mut UiTour) {
    choose_mode(tour, GENERATORS);
    let _: serde_json::Value = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: true });
    tour.press(&[ADD]);
    tour.click(accompaniment::MSG_LABEL);
    tour.click(accompaniment::MSG_BAR_LABEL);
    tour.press(&[ENTER, READY_MADE_KEY]);
    let bars: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    let is_offered = bars.as_ref().is_some_and(|bars| bars.rows.len() == READY_BARS.len());
    tour.expect(is_offered, format!("every ready-made bar is offered: {bars:?}"));
    tour.at_least_size(|tour| {
        for ready in READY_BARS {
            hold_the_cursors_row_whole(tour, ready.shown);
            tour.press(&[DOWN]);
        }
    });
    tour.press(&[ESCAPE, UNDO]);
}

/// The patterns' list, the one whose rows stand in groups, longer than its glass, in the window's least size and in a
/// middle one: as it opens and at every row down it to its last, its foot cuts no row (layout rule 43).
pub(crate) fn a_list_of_groups_ends_on_a_whole_row_wherever_its_cursor_stands(tour: &mut UiTour) {
    add_items(tour, PATTERNS, &[ADD, ENTER]);
    for size in [crate::least_window(), MIDDLE_WINDOW] {
        tour.at_size(size, |tour| {
            choose_mode(tour, GROOVES);
            let rows = choose_mode(tour, PATTERNS).len();
            let shown: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
            let is_long = shown.track.is_some() && shown.headings_above > 0;
            tour.expect(is_long, format!("{size:?} shows no long list of groups: {shown:?}"));
            hold_the_foot_whole(tour, &format!("{size:?}, as the list opens"));
            for at in 1..=rows {
                tour.press(&[DOWN]);
                hold_the_foot_whole(tour, &format!("{size:?}, {at} down"));
            }
        });
    }
    tour.press(&[UNDO; ADDED_ITEMS]);
}

/// The sidebar's foot cuts no row of its list (layout rule 43).
fn hold_the_foot_whole(tour: &mut UiTour, place: &str) {
    let cut = problems_of_rule(tour, WHOLE_FOOT_RULE);
    tour.expect(cut.is_empty(), format!("{place}: {cut:?}"));
}

/// Items added to a mode's list as a person adds them, a click on the sidebar's blank then the keys that add one, each
/// time.
fn add_items(tour: &mut UiTour, mode: &str, keys: &[&str]) {
    choose_mode(tour, mode);
    for _ in 0..ADDED_ITEMS {
        let _: serde_json::Value = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: true });
        tour.press(keys);
    }
}

/// A list of patterns longer than its glass, one named as long as a name may be: its scroll mark stands right of every
/// row's picture.
fn the_scroll_mark_stands_right_of_the_patterns_pictures(tour: &mut UiTour) {
    choose_mode(tour, PATTERNS);
    let _: serde_json::Value = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: true });
    tour.press(&[ADD]);
    let _: serde_json::Value = tour.ask(&UiDoorStep::TypeBox { text: longest_name() });
    tour.press(&[ENTER]);
    // A pattern's name is asked in a box, ENTER taking the name it offers.
    add_items(tour, PATTERNS, &[ADD, ENTER]);
    choose_mode(tour, PATTERNS);
    let shown: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
    let track_left = shown.track.map(|track| track.left);
    let is_clear = track_left.zip(shown.icons_right).is_some_and(|(left, right)| right <= left);
    tour.expect(
        is_clear,
        format!(
            "the pictures reach {:?}, the scroll mark starts at {track_left:?}",
            shown.icons_right
        ),
    );
    tour.picture_named("the scroll mark beside the patterns' pictures");
    tour.press(&[UNDO; ADDED_ITEMS + 1]);
}

fn the_scroll_mark_follows_a_long_list_and_stands_beside_no_short_one(tour: &mut UiTour) {
    add_items(tour, GROOVES, &[ADD]);
    let rows = choose_mode(tour, GROOVES);
    let _: serde_json::Value = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: true });
    // Down through every row reaches the list's last row, wherever the cursor starts, the cursor stopping there.
    tour.press(&vec![DOWN; rows.len()]);
    expect_block_at_an_end(tour, rows.last(), UiListEnd::Last);
    tour.picture_named("the sidebar's scroll mark");
    // Up from the last row through every row above it reaches the list's first row.
    tour.press(&vec![UP; rows.len() - 1]);
    expect_block_at_an_end(tour, rows.first(), UiListEnd::First);
    tour.press(&[UNDO; ADDED_ITEMS]);
    the_scroll_mark_stands_right_of_the_patterns_pictures(tour);
    choose_mode(tour, GENERATORS);
    let short: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
    tour.expect(
        short.track.is_none(),
        format!("a list of no rows shows a scroll mark {:?}", short.track),
    );
}
