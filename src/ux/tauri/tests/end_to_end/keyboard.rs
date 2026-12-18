// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's map of keys, walked in the page as a person uses it: after each kind of mouse action (a click on a
//! field of each kind, a picker closed by ESC and by a click on the glass, a mode chosen, a tab chosen, a gauge
//! dragged, a scene's header clicked), the arrows are pressed once each from places the layout names, and each lands
//! where the layout's rules say: Up from the glass's top on the top bar, and Down back on the glass; Left from the
//! glass's left edge in the sidebar where the keys last left it, never its mode keys; Up from the list's first row
//! through the group headings above it, the filter box and the group's name, where the mode has one, to the mode keys; Down from the list's last row
//! on the foot's buttons, where the mode has any; Right from the foot's last button on the glass. Every click and key
//! checks that only a text box typed into holds the web engine's focus (`tour.rs`).

use llamatron_model::commands::bars::SIDEBAR_FOOT;
use llamatron_ux::description::button_bar::bar_buttons;
use llamatron_ux::description::details::UiFieldControl;
use serde_json::Value;

use crate::constants::{DOWN, LEFT, RIGHT, UP};
use crate::lists::{cursor_after, modes, UiCursorWords, UiSidebarShown};
use crate::tour::UiTour;
use crate::UiDoorStep;

const ESC: &str = "Escape";
/// Where along a gauge a drag ends, as a share of its width, and the moves it takes.
const DRAGGED_TO: f64 = 0.3;
const DRAG_MOVES: u32 = 3;
/// Fewer kinds of field than a track's page shows (a choice, a gauge, a switch, a number among them).
const FEWEST_FIELD_KINDS: usize = 2;

/// The places of the window the moves start from, read from what it shows: the glass's top and left places, the
/// sidebar's first and last rows, how many group headings stand above its first row, how many controls stand above the
/// list (the filter box, and the group's name where the
/// mode has one), and how many buttons stand in the foot.
struct UiLayoutPlaces {
    top: String,
    left: String,
    first_row: Option<String>,
    last_row: Option<String>,
    headings_above: usize,
    above_list: usize,
    foot: usize,
}

/// The layout's places as the window shows them now: on a page its first side, else its first tab; on Arrange its first
/// track's and first scene's headers.
fn layout_places(tour: &mut UiTour) -> UiLayoutPlaces {
    let shown = tour.stop();
    let arrange = crate::test_arrange();
    let track = arrange.tracks().next().map(|track| track.name.clone()).unwrap_or_default();
    let scene = arrange.scenes.first().map(|row| row.header.name.clone()).unwrap_or_default();
    let (top, left) = match (shown.sides.first(), shown.tabs.first()) {
        (Some(side), _) => (side.clone(), side.clone()),
        (None, Some(tab)) => (tab.clone(), tab.clone()),
        (None, None) => (track, scene),
    };
    let sidebar: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
    let foot = tour.door_window(|window| bar_buttons(&window.dispatcher(), &[SIDEBAR_FOOT]).len());
    UiLayoutPlaces {
        top,
        left,
        first_row: sidebar.rows.first().cloned(),
        last_row: sidebar.rows.last().cloned(),
        headings_above: sidebar.headings_above,
        above_list: 1 + usize::from(sidebar.group.is_some()),
        foot,
    }
}

/// Each move from its place lands where the layout says, after a mouse action named so; the page shown left as it was
/// by Back to Arrange where a row of the sidebar opened another.
fn the_keys_land_where_the_layout_says(tour: &mut UiTour, after: &str) {
    let places = layout_places(tour);
    tour.click(&places.top);
    let on_top_bar = cursor_after(tour, &[UP]);
    tour.expect(
        on_top_bar.top_bar.is_some(),
        format!("after {after}, Up from the glass's top: {on_top_bar:?}"),
    );
    let back = cursor_after(tour, &[DOWN]);
    tour.expect(back.top_bar.is_none(), format!("after {after}, Down from the top bar: {back:?}"));
    tour.click(&places.left);
    let in_sidebar = cursor_after(tour, &[LEFT]);
    let is_in_sidebar = in_sidebar.sidebar.is_some()
        || in_sidebar.foot.is_some()
        || in_sidebar.is_on_group
        || in_sidebar.is_in_box;
    tour.expect(
        in_sidebar.mode.is_none() && is_in_sidebar,
        format!("after {after}, Left from the glass's left edge: {in_sidebar:?}"),
    );
    let (Some(first), Some(last)) = (places.first_row, places.last_row) else {
        return the_keys_pass_a_list_of_no_rows(tour, &in_sidebar, places.foot, after);
    };
    tour.click_row(&first);
    let headings = places.headings_above;
    for above in 1..=headings + places.above_list + 1 {
        let up = cursor_after(tour, &[UP]);
        let is_right = if above <= headings {
            up.sidebar.is_some()
        } else if above > headings + places.above_list {
            up.mode.is_some()
        } else {
            up.is_in_box || up.is_on_group
        };
        tour.expect(
            is_right,
            format!("after {after}, Up {above} from the list's first row: {up:?}"),
        );
    }
    the_keys_leave_the_lists_last_row_through_the_foot(tour, &last, places.foot, after);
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
        up.is_in_box || up.is_on_group,
        format!("after {after}, Up from the foot past a list of no rows: {up:?}"),
    );
}

/// Down from the list's last row lands on the foot's buttons, where the mode has any, else stays in the list; Right
/// from the foot's last button lands on the glass.
fn the_keys_leave_the_lists_last_row_through_the_foot(
    tour: &mut UiTour,
    last: &str,
    foot: usize,
    after: &str,
) {
    tour.click_row(last);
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
    let is_on_glass =
        on_glass.foot.is_none() && on_glass.mode.is_none() && on_glass.top_bar.is_none();
    tour.expect(
        is_on_glass,
        format!("after {after}, Right from the foot's last button: {on_glass:?}"),
    );
}

/// A field of each kind of control a track's page shows, by its side, its tab and its label: the first met of each.
fn a_field_of_each_kind() -> Vec<(Option<String>, String, String, UiFieldControl)> {
    let (_, pages) = crate::first_track_tabs();
    let mut met: Vec<(Option<String>, String, String, UiFieldControl)> = Vec::new();
    for page in &pages {
        let side =
            page.sides.labels.iter().find(|side| side.is_chosen).map(|side| side.title.clone());
        let tab = page.chosen_tab().map(|tab| tab.title.clone()).unwrap_or_default();
        let columns = page.groups.iter().flat_map(|group| &group.columns);
        for field in columns.flat_map(|column| &column.fields) {
            let is_new = !met.iter().any(|(.., control)| {
                std::mem::discriminant(control) == std::mem::discriminant(&field.control)
            });
            if is_new {
                met.push((side.clone(), tab.clone(), field.label.clone(), field.control.clone()));
            }
        }
    }
    met
}

/// The first track's page opened from Arrange, on a side and a tab.
fn open_track_on(tour: &mut UiTour, side: Option<&str>, tab: &str) {
    let track = crate::first_track_tabs().0;
    let _: Value = tour.ask(&UiDoorStep::Open { text: track });
    if let Some(side) = side {
        tour.click(side);
    }
    tour.click(tab);
}

pub(crate) fn after_every_kind_of_mouse_action_the_arrows_land_where_the_layout_says(
    tour: &mut UiTour,
) {
    let scene = crate::test_arrange().scenes[0].header.name.clone();
    tour.click(&scene);
    the_keys_land_where_the_layout_says(tour, "a click on a scene's header");
    let fields = a_field_of_each_kind();
    for (side, tab, label, control) in &fields {
        open_track_on(tour, side.as_deref(), tab);
        the_keys_land_where_the_layout_says(tour, &format!("a click on the tab {tab}"));
        open_track_on(tour, side.as_deref(), tab);
        tour.click(label);
        if tour.ask::<Option<Value>>(&UiDoorStep::Subwindow).is_some() {
            tour.press(&[ESC]);
        }
        the_keys_land_where_the_layout_says(tour, &format!("a click on {label}"));
        match control {
            UiFieldControl::Choice { .. } => {
                for (way, closer) in [
                    ("ESC", UiDoorStep::Keys { keys: vec![ESC.into()] }),
                    ("a click outside it", UiDoorStep::ClickBlank { in_sidebar: false }),
                ] {
                    open_track_on(tour, side.as_deref(), tab);
                    tour.click(label);
                    let _: Value = tour.ask(&closer);
                    the_keys_land_where_the_layout_says(
                        tour,
                        &format!("{label}'s picker closed by {way}"),
                    );
                }
            }
            UiFieldControl::Gauge { .. } => {
                open_track_on(tour, side.as_deref(), tab);
                let drag =
                    UiDoorStep::Drag { label: label.clone(), to: DRAGGED_TO, moves: DRAG_MOVES };
                let _: Value = tour.ask(&drag);
                the_keys_land_where_the_layout_says(tour, &format!("a drag along {label}"));
            }
            _ => {}
        }
    }
    let kinds = fields.len();
    tour.expect(kinds > FEWEST_FIELD_KINDS, format!("a track's page shows {kinds} kinds of field"));
    for (hint, title) in modes() {
        let _: Value = tour.ask(&UiDoorStep::Button { hint });
        the_keys_land_where_the_layout_says(tour, &format!("the {title} mode chosen"));
    }
}
