// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's map of keys, walked in the page as a person uses it: on Arrange, on a page and beside a list of no rows,
//! the arrows are pressed from places the layout names, and each lands where the layout's rules say: Up from the page's
//! top on the context bar, and Down from there back on the page; Left from the page's left edge in the sidebar's open list
//! where the keys last left it; Up from the list's first row through the group headings above it to the filter box; Down
//! from the list's last row on the foot's buttons, where the mode has any; Right from the foot's last button on the
//! page. After a mouse action of each kind on a field, Up moves on from the field. Every click and key checks that only
//! a text box typed into has the web engine's focus (`tour.rs`).

use llamatron_ux::description::details::{UiFieldControl, UiFieldDescription};
use llamatron_ux::testing::live_pages::details;
use serde_json::Value;

use crate::constants::{DOWN, LEFT, RIGHT, UP};
use crate::edits::close_what_opens_at;
use crate::lists::{choose_mode, cursor_after, UiCursorWords, UiSidebarShown, PATTERNS, SCALES};
use crate::tour::UiTour;
use crate::UiDoorStep;

const ESC: &str = "Escape";
/// Where along a gauge a drag ends, as a share of its width, and the moves it takes.
const DRAGGED_TO: f64 = 0.3;
const DRAG_MOVES: u32 = 3;
/// Fewer kinds of field than a track's page shows (a choice, a gauge, a switch, a number among them).
const FEWEST_FIELD_KINDS: usize = 2;

/// The places of the window the moves start from, read from what it shows: the glass's top and left places, the
/// sidebar's first and last rows, how many group headings stand above its first row, and how many buttons stand in the
/// foot.
struct UiLayoutPlaces {
    top: String,
    left: String,
    first_row: Option<String>,
    last_row: Option<String>,
    headings_above: usize,
    foot: usize,
}

/// The layout's places as the window shows them now: on a page the first field of its header that is no switch, which a
/// click would flip, and the first field above its tabs, or its first tab where it has neither; on Arrange its first
/// track's and first scene's headers.
fn layout_places(tour: &mut UiTour) -> UiLayoutPlaces {
    let shown = tour.stop();
    let (header, above_tabs) = tour.door_window(|window| {
        let page = details(window);
        let page = page.as_ref();
        let is_switch =
            |field: &&UiFieldDescription| matches!(field.control, UiFieldControl::Toggle { .. });
        let in_header = page.and_then(|page| page.header_fields().find(|each| !is_switch(each)));
        let above_tabs = page.and_then(|page| page.fields_above_tabs().next());
        let label = |field: Option<&UiFieldDescription>| field.map(|field| field.label.clone());
        (label(in_header), label(above_tabs))
    });
    let arrange = crate::test_arrange();
    let track = arrange.tracks().next().map(|track| track.name.clone()).unwrap_or_default();
    let scene = arrange.scenes.first().map(|row| row.header.name.clone()).unwrap_or_default();
    let (top, left) = match above_tabs.as_ref().or(shown.tabs.first()) {
        Some(first) => (header.unwrap_or_else(|| first.clone()), first.clone()),
        None => (track, scene),
    };
    let sidebar: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
    let foot = tour.door_window(|window| window.foot_buttons().len());
    UiLayoutPlaces {
        top,
        left,
        first_row: sidebar.rows.first().cloned(),
        last_row: sidebar.rows.last().cloned(),
        headings_above: sidebar.headings_above,
        foot,
    }
}

/// Each move from its place lands where the layout says, after a mouse action named so; the page shown left as it was
/// by Back to Arrange where a row of the sidebar opened another.
fn the_keys_land_where_the_layout_says(tour: &mut UiTour, after: &str) {
    let places = layout_places(tour);
    close_what_opens_at(tour, |tour| tour.click(&places.top));
    let on_context_bar = cursor_after(tour, &[UP]);
    tour.expect(
        on_context_bar.context_bar.is_some(),
        format!("after {after}, Up from the page's top: {on_context_bar:?}"),
    );
    let back = cursor_after(tour, &[DOWN]);
    tour.expect(
        back.context_bar.is_none() && back.top_bar.is_none(),
        format!("after {after}, Down from the context bar: {back:?}"),
    );
    close_what_opens_at(tour, |tour| tour.click(&places.left));
    let in_sidebar = cursor_after(tour, &[LEFT]);
    let is_in_sidebar =
        in_sidebar.sidebar.is_some() || in_sidebar.foot.is_some() || in_sidebar.is_in_box;
    tour.expect(
        is_in_sidebar,
        format!("after {after}, Left from the glass's left edge: {in_sidebar:?}"),
    );
    let (Some(first), Some(last)) = (places.first_row, places.last_row) else {
        return the_keys_pass_a_list_of_no_rows(tour, &in_sidebar, places.foot, after);
    };
    tour.click_row(&first);
    let headings = places.headings_above;
    for above in 1..=headings + 1 {
        let up = cursor_after(tour, &[UP]);
        let is_right = if above <= headings { up.sidebar.is_some() } else { up.is_in_box };
        tour.expect(
            is_right,
            format!("after {after}, Up {above} from the list's first row: {up:?}"),
        );
    }
    the_keys_leave_the_lists_last_row_through_the_foot(tour, &last, after);
    let _: Value = tour.ask(&UiDoorStep::Back);
}

/// Left from the glass passes a list of no rows to the foot, where the mode has buttons, and Up from the foot lands
/// on the controls above the list.
fn the_keys_pass_a_list_of_no_rows(
    tour: &mut UiTour,
    from_glass: &UiCursorWords,
    foot: usize,
    after: &str,
) {
    if foot == 0 {
        return tour.fault(format!("after {after}, the sidebar lists no row and has no foot"));
    }
    tour.expect(
        from_glass.foot.is_some(),
        format!("after {after}, Left from the glass past a list of no rows: {from_glass:?}"),
    );
    let up = cursor_after(tour, &[UP]);
    tour.expect(
        up.is_in_box,
        format!("after {after}, Up from the foot past a list of no rows: {up:?}"),
    );
}

/// Down from the list's last row lands on the foot's buttons, where the mode has any, else stays in the list; Right
/// from the foot's last button lands on the glass. The foot's buttons are counted on that row, whose own they are.
fn the_keys_leave_the_lists_last_row_through_the_foot(tour: &mut UiTour, last: &str, after: &str) {
    tour.click_row(last);
    let foot = tour.door_window(|window| window.foot_buttons().len());
    let below = cursor_after(tour, &[DOWN]);
    if foot == 0 {
        let is_still = below.sidebar.is_some() && below.foot.is_none();
        tour.expect(is_still, format!("after {after}, Down from a list of no foot: {below:?}"));
        return;
    }
    tour.expect(
        below.foot.is_some(),
        format!("after {after}, Down from the list's last row: {below:?}"),
    );
    tour.press(&vec![RIGHT; foot - 1]);
    let on_glass: UiCursorWords = cursor_after(tour, &[RIGHT]);
    let is_on_glass = on_glass.foot.is_none() && on_glass.top_bar.is_none();
    tour.expect(
        is_on_glass,
        format!("after {after}, Right from the foot's last button: {on_glass:?}"),
    );
}

/// A field of each kind of control a track's page shows, by its tab and its label: the first met of each.
fn a_field_of_each_kind() -> Vec<(String, String, UiFieldControl)> {
    let mut met: Vec<(String, String, UiFieldControl)> = Vec::new();
    for page in &crate::first_track_tabs() {
        let tab = page.chosen_tab().map(|tab| tab.title.clone()).unwrap_or_default();
        let columns = page.groups.iter().flat_map(|group| &group.columns);
        for field in columns.flat_map(|column| &column.fields) {
            let is_new = !met.iter().any(|(.., control)| {
                std::mem::discriminant(control) == std::mem::discriminant(&field.control)
            });
            if is_new {
                met.push((tab.clone(), field.label.clone(), field.control.clone()));
            }
        }
    }
    met
}

/// The first track's page opened from Arrange, on a tab or with the window of a button.
pub(crate) fn open_track_on(tour: &mut UiTour, words: &str) {
    tour.open_track_page(&crate::first_track());
    tour.click(words);
}

pub(crate) fn after_every_kind_of_mouse_action_the_arrows_land_where_the_layout_says(
    tour: &mut UiTour,
) {
    let scene = crate::test_arrange().scenes[0].header.name.clone();
    choose_mode(tour, PATTERNS);
    tour.click(&scene);
    the_keys_land_where_the_layout_says(tour, "a click on a scene's header");
    let fields = a_field_of_each_kind();
    if let Some((tab, ..)) = fields.first() {
        open_track_on(tour, tab);
        the_keys_land_where_the_layout_says(tour, &format!("a click on the tab {tab}"));
    }
    for (tab, label, control) in &fields {
        open_track_on(tour, tab);
        after_each_mouse_action_on_a_field_up_moves_from_it(tour, label, control);
    }
    let kinds = fields.len();
    tour.expect(kinds > FEWEST_FIELD_KINDS, format!("a track's page shows {kinds} kinds of field"));
    let _: Value = tour.ask(&UiDoorStep::Back);
    choose_mode(tour, SCALES);
    the_keys_land_where_the_layout_says(tour, &format!("the {SCALES} mode chosen"));
}

/// On the tab that shows a field: a click on the field, the picker it opens closed by ESC and by a click outside it, and
/// a drag along a gauge, each followed by Up, which moves the page's cursor from the field.
fn after_each_mouse_action_on_a_field_up_moves_from_it(
    tour: &mut UiTour,
    label: &str,
    control: &UiFieldControl,
) {
    tour.click(label);
    if tour.ask::<Option<Value>>(&UiDoorStep::Subwindow).is_some() {
        tour.press(&[ESC]);
    }
    up_moves_from_the_field(tour, &format!("a click on {label}"));
    match control {
        UiFieldControl::Choice { .. } => {
            tour.click(label);
            let _: Value = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: false });
            up_moves_from_the_field(tour, &format!("{label}'s picker closed by a click outside"));
        }
        UiFieldControl::Gauge { .. } => {
            let label = label.to_string();
            let after = format!("a drag along {label}");
            let _: Value = tour.ask(&UiDoorStep::Drag { label, to: DRAGGED_TO, moves: DRAG_MOVES });
            up_moves_from_the_field(tour, &after);
        }
        _ => {}
    }
}

/// Up moves the cursor from the field it is on to another place, not the sidebar's.
fn up_moves_from_the_field(tour: &mut UiTour, after: &str) {
    let on_field: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
    let above = cursor_after(tour, &[UP]);
    let is_moved = above != on_field && above.sidebar.is_none();
    tour.expect(is_moved, format!("after {after}, Up from {on_field:?} goes to {above:?}"));
}
