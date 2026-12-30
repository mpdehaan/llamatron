// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A details page on the tour: the first track and clip of each kind and the first scene of Arrange open their own
//! pages naming them, and a clip's pattern opens over it; a pattern dragged over a clip's patterns is drawn landing
//! before the row under the pointer; every tab of both of a track's pages shows its own rows; a tab's columns move in
//! blocks, never cut at the glass's edge; a click on another tab shows it in the same tab box, a drag on a gauge
//! changes its value, a double click on a gauge or a stepped number opens its box, a stepped value moves no field,
//! letters typed into a box are each drawn as themselves, a click where nothing is to be clicked gives the keys to the
//! page or the sidebar clicked, and a tab box taller than the glass shows text arrows that scroll it a line. In the
//! real window alone: a key pressed while the page slides in acts at once.

use std::collections::BTreeMap;

use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::dragging::LandingKind;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::text::labels::{
    MSG_DETAILS_TAB, MSG_SET_DEFAULTS_TAB, MSG_SET_INFO_TAB, MSG_SONG_SETTINGS_TAB,
    MSG_STEP_ORDER_LABEL,
};
use llamatron_ux::description::details::UiDetailsDescription;
use llamatron_ux::testing::constants::{ENGINE_FIELD, TEST_SCENE, TEST_TRACK};
use llamatron_ux::testing::live_pages::every_page_address;
use serde::Deserialize;

use crate::arrange::UiDragShown;
use crate::constants::{
    ARRANGE_KEY, DOUBLE_CLICK, DOWN, ENTER, ESCAPE, INSTRUMENT_PAGE, LARGER_TYPE, LEFT, RIGHT,
    SMALLER_TYPE, STEPS_TO_THE_LARGEST_TYPE, UNDO, UP,
};
use crate::dialog_tabs::problems_of_rule;
use crate::every_page::open;
use crate::lists::{cursor_after, UiSidebarShown};
use crate::tour::{kind_of, UiTour};
use crate::window::UiShown;
use crate::{lists, menus, UiDoorStep, UiMarkScroll, UiPageDoor, UiScrolledPlace};

/// The kind of a pattern's page, as the line over it says it.
const PATTERN_KIND: &str = "Pattern";
/// Where along the gauge a drag ends, as a share of its width, and the moves it takes.
const DRAGGED_TO: f64 = 0.8;
const DRAG_MOVES: u32 = 5;
/// Steps of `]` that take a centered gauge from its middle past its end.
const STEPS_PAST_THE_END: usize = 12;
/// The tab of a track's page whose last column runs past the glass at the window's least size, that column's heading and
/// its first label; and the names of its columns, which the pictures' window shows whole: the box over the others, by its
/// first label, and those beside each other under it, by their headings.
const WIDE_TAB: &str = "Timing";
const LAST_COLUMN: &str = "Glide";
const PAST_THE_EDGE: &str = "Glide step";
const SHOWN_WHOLE: [&str; 5] = ["Enabled", "Rush", "Drag", "Shorten", LAST_COLUMN];
/// The layout rule that a chevron's arrow is in the part of its bar in view, by the start of its problems.
const ARROWS_IN_VIEW_RULE: &str = "56:";
/// Clicks of a row's chevron, more than its columns, so that the row is moved to its end.
const CHEVRON_CLICKS: i32 = 5;
/// The wide tab's columns before its last.
const COLUMNS_BEFORE_THE_LAST: usize = 3;
/// The tab of a track's page with a gauge, and that gauge's label.
const GAUGE_TAB: &str = "Timing";
const GAUGE: &str = "Rush amount";
/// The label of the switch on a generator's tab.
const ENABLED: &str = "Enabled";
/// Numbers of the set's page, each by its tab and label: the song's Tempo, stepped or typed, and the set's Drum
/// octave, only stepped.
const SET_PAGE_NUMBERS: [(&str, &str); 2] =
    [(MSG_SONG_SETTINGS_TAB, "Tempo"), (MSG_SET_DEFAULTS_TAB, "Drum octave")];
/// The set's Description, a box of several lines, and a text typed into it that contains each pair of letters a type
/// joins into one sign: "ff", "fl" and "fi".
const DESCRIPTION: &str = "Description";
const JOINED_LETTERS: &str = "Off, flat fifths";
/// A switch on a track's page's first tab.
const SWITCH: &str = "Mute";
/// The layout rule that every key of the legend shows whole, by the start of its problems.
const LEGEND_WHOLE_RULE: &str = "35:";
/// The layout rule that a table's columns are whole pixels wide.
const WHOLE_COLUMNS_RULE: &str = "41:";

/// A box's size, or a field's place, in the page's pixels.
#[derive(Deserialize, Debug, PartialEq)]
struct UiPixelSize {
    width: f64,
    height: f64,
}

#[derive(Deserialize, Debug, PartialEq)]
pub(crate) struct UiPixelPosition {
    pub(crate) left: f64,
    pub(crate) top: f64,
}

/// The tab box's size, the place of the page's buttons under it, each field's place by its label, and how tall each tile
/// is by its title.
#[derive(Deserialize, Debug, PartialEq)]
pub(crate) struct UiFieldBoxes {
    tab_box: Option<UiPixelSize>,
    pub(crate) buttons: Option<UiPixelPosition>,
    pub(crate) fields: BTreeMap<String, UiPixelPosition>,
    pub(crate) tile_heights: BTreeMap<String, f64>,
}

#[derive(Deserialize)]
struct UiDetailsCursorWords {
    text: Option<String>,
    sidebar: Option<String>,
}

/// A field as the glass shows it: its value's text, and whether a switch's square is on.
#[derive(Deserialize)]
pub(crate) struct UiDraggedValue {
    pub(crate) value: Option<String>,
    is_on: bool,
}

/// Whether a dialog's box has the caret.
#[derive(Deserialize)]
struct UiBoxFocus {
    is_box_focused: bool,
}

/// The size of the glass's type in pixels, and the layout rules broken.
#[derive(Deserialize, Debug)]
pub(crate) struct UiGlassType {
    pub(crate) size: f64,
    pub(crate) layout: Vec<String>,
}

/// A row of columns: whether columns lie past either end, each column, and the texts a chevron stands over.
#[derive(Deserialize, Debug)]
pub(crate) struct UiColumnRow {
    pub(crate) more_before: bool,
    pub(crate) more_after: bool,
    pub(crate) columns: Vec<UiColumnVisibility>,
    pub(crate) under_chevrons: Vec<String>,
}

/// A column by its heading or first label, or a table's part by its first row's first cell, whether it is shown, and
/// whether it lies whole inside the glass and its row.
#[derive(Deserialize, Debug)]
pub(crate) struct UiColumnVisibility {
    pub(crate) name: String,
    pub(crate) is_shown: bool,
    pub(crate) is_whole: bool,
}

/// The first track's page opened from Arrange by a double-click on its name and held to what a track's page does,
/// then closed by ESC under the keys list.
pub(crate) fn a_tracks_page(tour: &mut UiTour) {
    let (track, tabs) = crate::first_track_tabs();
    let _: UiShown = tour.ask(&UiDoorStep::Open { text: track.clone() });
    tour.stop();
    tour.reach();
    tour.check_fields();
    tour.at_least_size(|tour| {
        tour.press(&[LARGER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
        menus::tabs_that_do_not_fit_scroll_sideways_behind_a_chevron_at_each_end_that_has_more(
            tour,
        );
        tour.press(&[SMALLER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
    });
    the_tab_boxs_scroll_mark_shows_only_where_it_is_taller_than_the_glass_and_its_block_drags_it(
        tour, &track, &tabs,
    );
    a_click_on_the_square_of_a_tab_switches_its_generator(tour, &tabs);
    a_click_on_a_switchs_square_flips_it_and_on_its_label_leaves_it(tour);
    every_key_of_the_legend_shows_whole_at_the_least_size_in_every_type_size(tour);
    control_plus_and_minus_make_the_glasss_type_a_size_larger_and_smaller_breaking_no_rule(tour);
    a_click_on_another_tab_shows_it_and_the_tab_box_keeps_its_size(tour);
    a_drag_along_a_gauge_moves_its_value(tour);
    a_double_click_on_a_gauge_opens_its_box_with_the_caret_in_it(tour);
    stepping_a_gauge_through_its_range_moves_no_field(tour);
    a_tabs_columns_move_in_blocks_each_shown_whole_or_hidden_and_the_cursor_reaches_the_last(tour);
    a_click_where_nothing_is_to_be_clicked_gives_the_keys_to_the_page_or_the_sidebar_clicked(tour);
    every_tab_of_both_of_a_tracks_pages_shows_its_own_rows_in_a_tab_box_of_one_height(
        tour, &track, &tabs,
    );
    tour.open_track_page(&track, TrackHalf::Track);
    menus::f1_opens_the_keys_list_over_the_page_and_escape_closes_it_before_the_page_under_it(tour);
}

/// The first track's Instrument page on each other engine its Engine offers, such as the General MIDI player and MIDI,
/// a stop on every tab the engine shows, or on its page where it has no row of tabs, the set put back by Undo after
/// each, so that every engine's settings are pictured.
pub(crate) fn every_engine_shows_each_of_its_instrument_tabs(tour: &mut UiTour) {
    let (track, _) = crate::first_track_tabs();
    tour.open_track_page(&track, TrackHalf::Instrument);
    for (engine, tabs) in crate::first_track_engines() {
        tour.click(ENGINE_FIELD);
        tour.click(&engine);
        if tabs.is_empty() {
            tour.stop_named(&engine);
        }
        for tab in &tabs {
            tour.click(tab);
            tour.stop_named(&format!("{engine} {tab}"));
        }
        tour.press(&[UNDO]);
    }
    let _: serde_json::Value = tour.ask(&UiDoorStep::Back);
}

/// On a track's page and its first tab, left there: at the least size and the largest type, each tab of both its pages
/// opens at its top, the arrows at the ends of its row of boxes in view, and each whose own rows go past the glass shows
/// its scroll mark, whose block dragged down scrolls it, and every other shows none.
fn the_tab_boxs_scroll_mark_shows_only_where_it_is_taller_than_the_glass_and_its_block_drags_it(
    tour: &mut UiTour,
    track: &str,
    tabs: &[(TrackHalf, UiDetailsDescription)],
) {
    let down = UiDoorStep::ScrollMark { place: UiScrolledPlace::TabBox, across: false };
    let fits: UiMarkScroll = tour.ask(&down);
    tour.expect(!fits.overflows && !fits.is_shown, format!("the tab box fits the glass: {fits:?}"));
    tour.at_least_size(|tour| {
        tour.press(&[LARGER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
        let mut overflowing = 0;
        check_each_tab(tour, track, tabs, |tour, _, page| {
            let tab = show_tab(tour, page);
            let hidden = problems_of_rule(tour, ARROWS_IN_VIEW_RULE);
            tour.expect(hidden.is_empty(), format!("{tab}: {hidden:?}"));
            let scrolled: UiMarkScroll = tour.ask(&down);
            tour.expect(scrolled.is_right(), format!("{tab}'s scroll mark: {scrolled:?}"));
            let is_at_top = scrolled.stood_at.abs() < f64::EPSILON;
            tour.expect(is_at_top, format!("{tab} opens at its top: {scrolled:?}"));
            if scrolled.overflows {
                overflowing += 1;
            }
        });
        tour.expect(overflowing > 0, "no tab stands past the glass at the largest type");
        tour.press(&[SMALLER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
    });
    if let Some((half, first)) = tabs.first() {
        tour.open_track_page(track, *half);
        show_tab(tour, first);
    }
}

/// On the Details of the first pattern at the least size and the largest type: the box scrolled to its last row by the
/// cursor stays scrolled there as the cursor goes on to the page's buttons.
pub(crate) fn a_scrolled_box_stays_where_it_is_as_the_cursor_leaves_it(tour: &mut UiTour) {
    let is_pattern =
        |page: &PageAddress| matches!(page, PageAddress::Item { mode: SidebarMode::Patterns, .. });
    let pattern = every_page_address().into_iter().find(is_pattern);
    open(tour, &pattern.expect("the tests' set has a pattern"));
    tour.press(&[LARGER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
    tour.click(MSG_DETAILS_TAB);
    // The click opens the row's picker, which ESC closes.
    tour.click(MSG_STEP_ORDER_LABEL);
    tour.press(&[ESCAPE]);
    let with_cursor = tab_box_scrolled(tour);
    tour.press(&[UP, DOWN, DOWN]);
    let without = tab_box_scrolled(tour);
    tour.expect(with_cursor > 0.0, "the last row of Details is in view without scrolling");
    tour.expect(
        (with_cursor - without).abs() < f64::EPSILON,
        format!("the box is scrolled {with_cursor}, and {without} once the cursor left it"),
    );
    tour.press(&[SMALLER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
}

/// How far down the tab box is scrolled; asking drags its scroll mark's block, which scrolls it elsewhere.
fn tab_box_scrolled(tour: &mut UiTour) -> f64 {
    let down = UiDoorStep::ScrollMark { place: UiScrolledPlace::TabBox, across: false };
    let scrolled: UiMarkScroll = tour.ask(&down);
    scrolled.stood_at
}

/// Each tab of a track's pages checked in turn, given its page's half of the track's header and its description, the
/// page of each half opened from Arrange before the first of its tabs.
fn check_each_tab(
    tour: &mut UiTour,
    track: &str,
    tabs: &[(TrackHalf, UiDetailsDescription)],
    mut check: impl FnMut(&mut UiTour, TrackHalf, &UiDetailsDescription),
) {
    let mut opened = None;
    for (half, page) in tabs {
        if opened.replace(*half) != Some(*half) {
            tour.open_track_page(track, *half);
        }
        check(tour, *half, page);
    }
}

/// The tab a description of the page shown stands on clicked, so that the page shows that tab; the tab's title.
fn show_tab(tour: &mut UiTour, page: &UiDetailsDescription) -> String {
    let tab = page.chosen_tab().map(|tab| tab.title.clone()).unwrap_or_default();
    tour.click(&tab);
    tab
}

fn a_click_on_another_tab_shows_it_and_the_tab_box_keeps_its_size(tour: &mut UiTour) {
    let before: UiFieldBoxes = tour.ask(&UiDoorStep::Boxes);
    let after: UiFieldBoxes = tour.ask(&UiDoorStep::Click { text: GAUGE_TAB.into() });
    tour.expect(after.fields.contains_key(GAUGE), format!("{GAUGE_TAB} shows {after:?}"));
    let is_same = before.tab_box.is_some() && before.tab_box == after.tab_box;
    tour.expect(is_same, format!("the tab box changes from {before:?} to {after:?}"));
}

/// On a track's page's first tab, which has the switch Mute.
fn a_click_on_a_switchs_square_flips_it_and_on_its_label_leaves_it(tour: &mut UiTour) {
    let before: UiDraggedValue = tour.ask(&UiDoorStep::Field { label: SWITCH.into() });
    tour.click(SWITCH);
    let clicked: UiDraggedValue = tour.ask(&UiDoorStep::Field { label: SWITCH.into() });
    tour.expect(clicked.is_on == before.is_on, "a click on the switch's label flips it");
    let flipped: UiDraggedValue = tour.ask(&UiDoorStep::ClickToggle { label: SWITCH.into() });
    tour.expect(flipped.is_on != before.is_on, "a click on the switch's square leaves it");
    let _: UiDraggedValue = tour.ask(&UiDoorStep::ClickToggle { label: SWITCH.into() });
}

/// On a track's page: a click on the square of a tab not shown shows the tab with its Enabled on, and another click
/// switches it off; the page then left on its first tab.
fn a_click_on_the_square_of_a_tab_switches_its_generator(
    tour: &mut UiTour,
    tabs: &[(TrackHalf, UiDetailsDescription)],
) {
    for is_on in [true, false] {
        let _: UiDraggedValue = tour.ask(&UiDoorStep::ClickToggle { label: GAUGE_TAB.into() });
        let enabled: UiDraggedValue = tour.ask(&UiDoorStep::Field { label: ENABLED.into() });
        tour.expect(
            enabled.is_on == is_on,
            format!("a click on {GAUGE_TAB}'s square leaves Enabled {}", enabled.is_on),
        );
    }
    if let Some((_, first)) = tabs.first() {
        show_tab(tour, first);
    }
}

/// On a track's page, its cursor on a field of a page with other tabs, where the legend shows Next tab's
/// Tab/Shift+Tab among its keys: at the window's least size, from the glass's first type size to its largest, every
/// key of the legend shows its keys and its whole title (layout rule 35), the legend going onto further lines rather
/// than cutting one.
fn every_key_of_the_legend_shows_whole_at_the_least_size_in_every_type_size(tour: &mut UiTour) {
    let next_tab = tour.door_window(|window| window.availability(Command::SwitchTab));
    tour.expect(
        next_tab == Availability::Enabled,
        format!("Next tab is {next_tab:?} on a track's page"),
    );
    tour.at_least_size(|tour| {
        for larger in 0..=STEPS_TO_THE_LARGEST_TYPE {
            if larger > 0 {
                tour.press(&[LARGER_TYPE]);
            }
            let cut = problems_of_rule(tour, LEGEND_WHOLE_RULE);
            tour.expect(cut.is_empty(), format!("{larger} sizes larger than the first: {cut:?}"));
        }
        tour.press(&[SMALLER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
    });
}

fn control_plus_and_minus_make_the_glasss_type_a_size_larger_and_smaller_breaking_no_rule(
    tour: &mut UiTour,
) {
    let before: UiGlassType = tour.ask(&UiDoorStep::GlassType);
    tour.press(&[LARGER_TYPE]);
    let larger: UiGlassType = tour.ask(&UiDoorStep::GlassType);
    tour.expect(larger.size > before.size, format!("{LARGER_TYPE} makes {before:?} {larger:?}"));
    tour.expect(larger.layout.is_empty(), format!("the larger type breaks {:?}", larger.layout));
    tour.press(&[SMALLER_TYPE, SMALLER_TYPE]);
    let smaller: UiGlassType = tour.ask(&UiDoorStep::GlassType);
    tour.expect(smaller.size < before.size, format!("{SMALLER_TYPE} makes {before:?} {smaller:?}"));
    tour.expect(smaller.layout.is_empty(), format!("the smaller type breaks {:?}", smaller.layout));
    tour.press(&[LARGER_TYPE]);
}

/// On the tab with the gauge.
fn a_double_click_on_a_gauge_opens_its_box_with_the_caret_in_it(tour: &mut UiTour) {
    double_click_opens_its_box(tour, GAUGE);
}

/// On the set's page: a double click on a number stepped or typed, and on one only stepped, each on its tab, opens its
/// box with the caret in it (2558).
pub(crate) fn a_double_click_on_a_number_opens_its_box_with_the_caret_in_it(tour: &mut UiTour) {
    for (tab, label) in SET_PAGE_NUMBERS {
        tour.click(tab);
        double_click_opens_its_box(tour, label);
    }
}

/// A box's text once typed into, and the kinds of element that join its characters into one sign.
#[derive(Deserialize)]
struct UiTypedBox {
    text: String,
    joined: Vec<String>,
}

/// On the set's page: letters a type joins into one sign, typed into the set's Description, its box of several lines,
/// are each drawn as themselves, and no element of the page joins them; ESC leaves the box with the text, which Undo
/// takes out again.
pub(crate) fn letters_typed_into_a_box_are_each_drawn_alone(tour: &mut UiTour) {
    tour.click(MSG_SET_INFO_TAB);
    tour.click(DESCRIPTION);
    tour.press(&[ENTER]);
    let typed: UiTypedBox = tour.ask(&UiDoorStep::TypeBox { text: JOINED_LETTERS.into() });
    tour.expect(
        typed.text == JOINED_LETTERS,
        format!("the Description's box holds {:?}", typed.text),
    );
    tour.expect(typed.joined.is_empty(), format!("{:?} join {JOINED_LETTERS}", typed.joined));
    tour.press(&[ESCAPE, UNDO]);
}

/// A double click on a field by its label gives its box the caret, and ESC closes the box.
fn double_click_opens_its_box(tour: &mut UiTour, label: &str) {
    let focus: UiBoxFocus = tour.ask(&UiDoorStep::DoubleClick { text: label.into() });
    tour.expect(focus.is_box_focused, format!("a double click on {label} gives its box the caret"));
    tour.press(&[ESCAPE]);
}

/// On the tab with the gauge, which starts in its middle: the drag moves its value by steps from there.
fn a_drag_along_a_gauge_moves_its_value(tour: &mut UiTour) {
    // A click on the gauge brings its column into the glass, its columns moving in blocks.
    tour.click(GAUGE);
    let before: UiDraggedValue = tour.ask(&UiDoorStep::Field { label: GAUGE.into() });
    let step = UiDoorStep::Drag { label: GAUGE.into(), to: DRAGGED_TO, moves: DRAG_MOVES };
    let dragged: UiDraggedValue = tour.ask(&step);
    tour.expect(
        dragged.value.is_some() && dragged.value != before.value,
        format!("the drag from {:?} sets {:?}", before.value, dragged.value),
    );
}

/// On the tab with the gauge.
fn stepping_a_gauge_through_its_range_moves_no_field(tour: &mut UiTour) {
    let before: UiFieldBoxes = tour.ask(&UiDoorStep::Click { text: GAUGE.into() });
    tour.press(&["]"; STEPS_PAST_THE_END]);
    let stepped: UiFieldBoxes = tour.ask(&UiDoorStep::Boxes);
    tour.expect(before == stepped, format!("stepping {GAUGE} moves {before:?} to {stepped:?}"));
}

/// What is wrong with a tab's rows of columns: a column cut at the glass's edge, or one shown out of the glass.
pub(crate) fn cut_columns(rows: &[UiColumnRow]) -> Vec<String> {
    let columns = rows.iter().flat_map(|row| &row.columns);
    columns
        .filter(|column| column.is_shown && !column.is_whole)
        .map(|column| column.name.clone())
        .collect()
}

/// Columns moved to a row's end, held whole.
fn move_columns(tour: &mut UiTour, chevrons: i32) -> Vec<UiColumnRow> {
    let rows: Vec<UiColumnRow> = tour.ask(&UiDoorStep::Columns { chevrons });
    let cut = cut_columns(&rows);
    tour.expect(
        cut.is_empty(),
        format!("after {chevrons} chevrons these columns are cut: {cut:?}"),
    );
    rows
}

fn a_tabs_columns_move_in_blocks_each_shown_whole_or_hidden_and_the_cursor_reaches_the_last(
    tour: &mut UiTour,
) {
    the_wide_tab_shows_every_column_whole_in_the_pictures_window(tour);
    tour.at_least_size(the_wide_tabs_columns_move_in_blocks_to_the_last);
    tour.stop();
}

fn the_wide_tab_shows_every_column_whole_in_the_pictures_window(tour: &mut UiTour) {
    tour.click(WIDE_TAB);
    let rows = move_columns(tour, 0);
    let whole: Vec<&str> = rows
        .iter()
        .flat_map(|row| &row.columns)
        .filter(|column| column.is_shown && column.is_whole)
        .map(|column| column.name.as_str())
        .collect();
    tour.expect(whole == SHOWN_WHOLE, format!("{WIDE_TAB} shows whole: {whole:?}"));
}

/// In the window's least size, where the wide tab's columns do not all fit.
fn the_wide_tabs_columns_move_in_blocks_to_the_last(tour: &mut UiTour) {
    tour.click(WIDE_TAB);
    let at_first = move_columns(tour, 0);
    tour.expect(
        at_first.iter().any(|row| row.more_after),
        format!("no column lies past the glass: {at_first:#?}"),
    );
    let to_the_last = move_columns(tour, CHEVRON_CLICKS);
    tour.expect(to_the_last.iter().all(|row| !row.more_after), format!("{to_the_last:#?}"));
    let back_again = move_columns(tour, -CHEVRON_CLICKS);
    tour.expect(back_again.iter().all(|row| !row.more_before), format!("{back_again:#?}"));
    // A click on Rush step, a choice field of the first column, opens its dropdown too, pictured; ESC closes it, the
    // cursor staying on the field.
    tour.click("Rush step");
    tour.picture_named("a choice field's dropdown at the least size");
    tour.press(&["Escape"]);
    tour.press(&[RIGHT; COLUMNS_BEFORE_THE_LAST]);
    let cursor: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(
        cursor.text.as_deref() == Some(PAST_THE_EDGE),
        format!("the cursor reaches {:?}", cursor.text),
    );
    let reached = move_columns(tour, 0);
    let mut columns = reached.iter().flat_map(|row| &row.columns);
    let last = columns.find(|column| column.name.starts_with(LAST_COLUMN));
    let is_whole = last.is_some_and(|column| column.is_shown && column.is_whole);
    tour.expect(is_whole, format!("the cursor's column is not shown whole: {reached:#?}"));
}

fn a_click_where_nothing_is_to_be_clicked_gives_the_keys_to_the_page_or_the_sidebar_clicked(
    tour: &mut UiTour,
) {
    let opened: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    lists::choose_mode(tour, lists::PATTERNS);
    let _: UiDetailsCursorWords = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: true });
    // Down past the group headings above the list's first row, which open no page, to the row whose page opens.
    let sidebar: UiSidebarShown = tour.ask(&UiDoorStep::Sidebar);
    tour.press(&vec![DOWN; sidebar.headings_above + 1]);
    let in_sidebar: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(in_sidebar.sidebar.is_some(), "the keys went to the page, not the sidebar clicked");
    // The page's cursor shows again once Right gives the page back the keys.
    tour.press(&["Escape", RIGHT]);
    let back: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(back.text == opened.text, "ESC from the row's page leaves the page under it moved");
    let _: UiDetailsCursorWords = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: false });
    tour.press(&[DOWN]);
    let on_page: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(on_page.text != opened.text, "the keys did not come back to the page clicked");
}

/// Each tab clicked shows its own rows, in a tab box as high as every other tab's of its page with the same buttons, but
/// under tiles, whose boxes end with their own settings.
fn every_tab_of_both_of_a_tracks_pages_shows_its_own_rows_in_a_tab_box_of_one_height(
    tour: &mut UiTour,
    track: &str,
    tabs: &[(TrackHalf, UiDetailsDescription)],
) {
    let mut heights: BTreeMap<String, Option<f64>> = BTreeMap::new();
    check_each_tab(tour, track, tabs, |tour, half, page| {
        let tab = show_tab(tour, page);
        let shown = tour.stop().shown;
        let shows_rows = first_words(page).is_some_and(|words| shown.text.contains(&words));
        tour.expect(shows_rows, format!("{tab} does not show its own rows: {shown:?}"));
        let measured: UiFieldBoxes = tour.ask(&UiDoorStep::Boxes);
        let height = measured.tab_box.map(|tab_box| tab_box.height);
        let first = heights.entry(format!("{half:?} {}", page.tab_box.rows)).or_insert(height);
        let is_same = (*first)
            .zip(height)
            .is_some_and(|(first, height)| (first - height).abs() < f64::EPSILON);
        let is_under_tiles = page.tabs.labels.iter().any(|label| label.tile.is_some());
        tour.expect(
            is_same || is_under_tiles,
            format!("{tab}'s tab box is {height:?} high, another's {first:?}"),
        );
        if page.table.is_some() {
            a_tables_columns_are_whole_pixels_wide_in_a_larger_type(tour, &tab);
            the_cursor_stands_on_a_cell_of_a_table_of_fields(tour, &tab);
        }
    });
}

/// On a tab of a table of fields, as the Mod Matrix's: Down from the tab lands on a cell, a look of its own.
fn the_cursor_stands_on_a_cell_of_a_table_of_fields(tour: &mut UiTour, tab: &str) {
    tour.click(tab);
    let on_cell = cursor_after(tour, &[DOWN]);
    let is_on_the_tab = on_cell.text.as_deref() == Some(tab);
    tour.expect(!is_on_the_tab, format!("Down from {tab} stays on it: {on_cell:?}"));
    tour.stop_named(&format!("the cursor on a cell of {tab}"));
}

/// On a tab of a table of fields, as the Mod Matrix's: a size larger, where a character is no whole number of pixels
/// wide, each of the table's columns is, as a list's are; the type put back after.
fn a_tables_columns_are_whole_pixels_wide_in_a_larger_type(tour: &mut UiTour, tab: &str) {
    tour.press(&[LARGER_TYPE]);
    let broken = problems_of_rule(tour, WHOLE_COLUMNS_RULE);
    tour.expect(broken.is_empty(), format!("{tab} in a larger type: {broken:?}"));
    tour.press(&[SMALLER_TYPE]);
}

/// The first words a tab shows of its own: its first field's label, its table's first heading, its list's first row, its
/// drawing's first line, or, for a part that has no settings, what the part is.
fn first_words(page: &UiDetailsDescription) -> Option<String> {
    let columns = page.groups.iter().flat_map(|group| &group.columns);
    let first_row = columns.flat_map(|column| &column.fields).next();
    let first_heading = page.table.iter().flat_map(|table| &table.columns).next();
    let first_listed = page.list().into_iter().flat_map(|list| &list.rows).next();
    let first_line =
        page.grid.iter().flat_map(|grid| &grid.drawing.lines).find(|line| !line.trim().is_empty());
    let words = [
        first_row.map(|field| field.label.clone()),
        first_heading.map(|heading| heading.title.clone()),
        first_listed.map(|row| row.name().to_string()),
        first_line.map(|line| line.trim().to_string()),
        page.panel.as_ref().map(|panel| format!("{}{}", panel.title, panel.detail)),
    ];
    words.into_iter().flatten().next()
}

/// The first track of each kind, by the symbol Arrange shows for its kind on its header, and the first scene, each
/// opened by its name and walked, its page naming it, and each such track's Instrument page walked after; every other
/// track and scene opens the page of its kind, which the window's tests check.
pub(crate) fn the_first_track_of_each_kind_and_the_first_scene_open_their_pages_naming_them(
    tour: &mut UiTour,
) {
    let arrange = crate::test_arrange();
    let mut kinds = Vec::new();
    let tracks = arrange.tracks().filter(|track| {
        let kind = track.icon;
        let is_first = !kinds.contains(&kind);
        kinds.push(kind);
        is_first
    });
    let tracks: Vec<String> = tracks.map(|track| track.name.clone()).collect();
    let scene = arrange.scenes.first().map(|scene| scene.header.name.clone());
    for name in &tracks {
        walk_page_named(tour, name);
        tour.open_track_page(name, TrackHalf::Instrument);
        tour.walk_page(&format!("{name} {INSTRUMENT_PAGE}"));
    }
    if let Some(scene) = scene {
        walk_page_named(tour, &scene);
    }
}

/// The page a name on Arrange opens, opened by a double click on the name and walked, the page naming it.
fn walk_page_named(tour: &mut UiTour, name: &str) {
    tour.press(&[ARRANGE_KEY]);
    let _: UiShown = tour.ask(&UiDoorStep::Open { text: name.to_string() });
    let opened = tour.walk_page(name).shown;
    tour.expect(opened.text.contains(name), format!("{name}'s page does not name it"));
}

/// The first clip on a track of each kind, by the icon Arrange shows for its track's kind, reached by the arrows from
/// its scene's name, opens its own page naming its track and scene; the first clip's first pattern then opens over it,
/// its crumbs the clip's.
pub(crate) fn the_first_clip_of_each_kind_opens_its_own_page_naming_its_track_and_scene(
    tour: &mut UiTour,
) {
    let arrange = crate::test_arrange();
    let _: UiShown = tour.ask(&UiDoorStep::Open { text: arrange.scenes[0].header.name.clone() });
    tour.press(&["Escape"]);
    let mut kinds = Vec::new();
    for (row, scene) in arrange.scenes.iter().enumerate() {
        for track in arrange.tracks() {
            let kind = track.icon;
            if kinds.contains(&kind) || arrange.clip_at(track.id, scene.header.id).is_none() {
                continue;
            }
            let place = Focus::Clip { track: track.id, scene: scene.header.id };
            let column = crate::arrange::rights_to(&arrange, row, &place).unwrap_or_default();
            tour.press(&vec![RIGHT; column]);
            tour.press(&["Enter"]);
            let opened =
                tour.walk_page(&format!("clip {} {}", scene.header.name, track.name)).covering;
            let is_named =
                [&track.name, &scene.header.name].iter().all(|name| opened.on_line.contains(name));
            tour.expect(
                is_named,
                format!("the clip of {} in {} opens {opened:?}", track.name, scene.header.name),
            );
            if kinds.is_empty() {
                a_clips_pattern_opens_over_it(tour);
            }
            kinds.push(kind);
            tour.press(&vec![LEFT; column]);
        }
        tour.press(&[DOWN]);
    }
}

/// From Arrange's cursor on a clip: the clip opened on its Settings, Down reaching its Name and then its first pattern,
/// which ENTER opens over it, pictured, its crumbs the clip's; then Back to Arrange.
fn a_clips_pattern_opens_over_it(tour: &mut UiTour) {
    tour.press(&["Enter", DOWN, DOWN, "Enter"]);
    let opened = tour.stop_named("a clip's pattern").covering;
    tour.expect(
        kind_of(&opened.caption) == PATTERN_KIND,
        format!("the clip's pattern opens {opened:?}"),
    );
    let _: serde_json::Value = tour.ask(&UiDoorStep::Back);
}

/// The tests' clip opened by a double click on Arrange.
fn open_tests_clip(tour: &mut UiTour) {
    let arrange = crate::test_arrange();
    let scene = arrange.scenes.iter().position(|row| row.header.name == TEST_SCENE);
    let track = arrange.tracks().find(|each| each.name == TEST_TRACK).map(|each| each.id);
    let (Some(scene), Some(track)) = (scene, track) else {
        panic!("Arrange shows the tests' track and scene");
    };
    let place = Focus::Clip { track, scene: arrange.scenes[scene].header.id };
    let mut cells = arrange.grid().into_iter().flatten().flatten();
    let target = cells.find(|(_, at)| *at == place).map(|(target, _)| target);
    tour.click_place(target.expect("Arrange shows the tests' clip"), DOUBLE_CLICK);
}

/// The tests' clip opened from Arrange on its Settings, which list its patterns, the sidebar on its Patterns mode: a pattern of the clip's
/// kind it does not play, dragged from the sidebar over the clip's first pattern and not let go, is drawn landing
/// before that row; ESC puts it back, then Back to Arrange.
pub(crate) fn a_pattern_dragged_over_a_clips_patterns_is_drawn_landing_before_the_row(
    tour: &mut UiTour,
) {
    let (played, another) = crate::clip_patterns_and_another(lists::PATTERNS);
    let first = played.first().expect("the tests' clip plays a pattern").clone();
    open_tests_clip(tour);
    tour.press(&[lists::PATTERNS_KEY]);
    let dragged = UiDoorStep::DragOver { from: another.clone(), onto: first.clone() };
    let shown: UiDragShown = tour.ask(&dragged);
    tour.expect(
        shown.is_bar_drawn(&another, LandingKind::Before),
        format!("the drag of {another} over {first} on the clip's Patterns is drawn: {shown:?}"),
    );
    tour.press(&[ESCAPE]);
    let _: serde_json::Value = tour.ask(&UiDoorStep::Back);
}

#[test]
#[ignore = "opens the real window, whose frames it times: run by make -f Makefile.dev test-window"]
fn a_key_pressed_while_the_page_slides_in_acts_at_once() {
    let mut door = UiPageDoor::in_window();
    door.press(&[UP, RIGHT]);
    let keys = ["Enter", DOWN, DOWN];
    let timed = door.press(&keys);
    assert_eq!(timed.unchanged, 0, "{timed}");
    assert_eq!(usize::try_from(timed.painted_first).ok(), Some(keys.len()), "{timed}");
    let cursor: UiDetailsCursorWords = door.ask(&UiDoorStep::Cursor);
    assert_eq!(cursor.text.as_deref(), Some("Kind"));
}
