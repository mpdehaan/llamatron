// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A details page on the tour: every track, scene and clip of Arrange opens its own page naming it, and a clip's
//! pattern opens over it; every tab of both sides of a track's page shows its own rows; a tab's columns move in
//! blocks, never cut at the glass's edge; a click on another tab shows it in the same tab box, a drag on a gauge
//! changes its value, a double click on a gauge or a stepped number opens its box, a stepped value moves no field, a click where nothing is to be clicked gives the keys to the
//! page or the sidebar clicked, every draw opens its own page of its settings over its slots, and a tab box taller
//! than the glass shows text arrows that scroll it a line. In the real window alone: a key pressed while the page
//! slides in acts at once.

use std::collections::BTreeMap;

use llamatron_session::navigation::focus::Focus;
use llamatron_ux::description::details::UiDetailsDescription;
use llamatron_ux::testing::constants::{ENGINE_FIELD, INSTRUMENT_SIDE};
use serde::Deserialize;

use crate::constants::{DOWN, DROPDOWN_PICTURE, JUMP, LEFT, RIGHT, UNDO, UP};
use crate::lists::{choose_mode, DRAWS};
use crate::tour::{picture_path, UiTour};
use crate::window::UiShown;
use crate::{menus, UiDoorStep, UiPageDoor};

/// How the
/// captions of the pages it opens from a clip name what they edit.
const PATTERN_CAPTION: &str = "PATTERN:";
const CLIP_CAPTION: &str = "CLIP:";
/// Where along the gauge a drag ends, as a share of its width, and the moves it takes.
const DRAGGED_TO: f64 = 0.8;
const DRAG_MOVES: u32 = 5;
/// Steps of `]` that take a centered gauge from its middle past its end.
const STEPS_PAST_THE_END: usize = 12;
/// The tab of a track's page whose fourth column runs past the glass at the window's least size, and that column's
/// first label.
const WIDE_TAB: &str = "Timing";
const PAST_THE_EDGE: &str = "Shorten step";
/// Clicks of a row's chevron, more than its columns, so that the row is moved to its end.
const CHEVRON_CLICKS: i32 = 5;
/// The wide tab's columns before its last, in the row its first field stands in.
const COLUMNS_BEFORE_THE_LAST: usize = 3;
/// Steps of the glass's type from its first size to its largest, which makes a track's tallest tab taller than its
/// glass in the window's least size, the window never shorter.
const STEPS_TO_THE_LARGEST_TYPE: usize = 5;
/// The tab of a track's page with a gauge, and that gauge's label.
const GAUGE_TAB: &str = "Musician";
const GAUGE: &str = "Loudness";
/// Numbers of the set's page, each by its tab and label: the song's Tempo, stepped or typed, and the set's Octave, only
/// stepped.
const SET_PAGE_NUMBERS: [(&str, &str); 2] = [("Song", "Tempo"), ("Set", "Octave")];
/// A switch on a track's page's first tab.
const SWITCH: &str = "Mute";
/// The keys that make the glass's type a size larger and smaller, and ESC, by the web engine's names.
const LARGER_TYPE: &str = "Control+=";
const SMALLER_TYPE: &str = "Control+-";
const ESCAPE_KEY: &str = "Escape";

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

/// The tab box's size and each field's place by its label.
#[derive(Deserialize, Debug, PartialEq)]
pub(crate) struct UiFieldBoxes {
    tab_box: Option<UiPixelSize>,
    pub(crate) fields: BTreeMap<String, UiPixelPosition>,
}

#[derive(Deserialize)]
struct UiDetailsCursorWords {
    text: Option<String>,
    sidebar: Option<String>,
}

/// A field as the glass shows it: its value's text, and whether a switch's square is on.
#[derive(Deserialize)]
struct UiDraggedValue {
    value: Option<String>,
    is_on: bool,
}

/// Whether a dialog's box has the caret.
#[derive(Deserialize)]
struct UiBoxFocus {
    is_box_focused: bool,
}

/// The size of the glass's type in pixels, and the layout rules broken.
#[derive(Deserialize, Debug)]
struct UiGlassType {
    size: f64,
    layout: Vec<String>,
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

/// A scroll arrow of the glass clicked: whether an area the arrows scroll holds more than it shows, whether an arrow
/// shows, the lines its area moved and how far the glass itself scrolled.
#[derive(Deserialize, Debug)]
struct UiArrowScroll {
    overflows: bool,
    is_shown: bool,
    rows: u32,
    glass: f64,
}

/// The line of a draw's strip of slots that numbers them, counted from the strip's last line.
const SLOT_NUMBERS_FROM_END: usize = 4;

/// The first track's page opened from Arrange by a double-click on its name and held to what a track's page does,
/// then closed by ESC under the keys list.
pub(crate) fn a_tracks_page(tour: &mut UiTour) {
    let (track, tabs) = crate::first_track_tabs();
    let _: UiShown = tour.ask(&UiDoorStep::Open { text: track });
    tour.stop();
    tour.at_least_size(
        menus::tabs_that_do_not_fit_scroll_sideways_behind_a_chevron_at_each_end_that_has_more,
    );
    the_tab_boxs_text_arrows_show_only_where_it_is_taller_than_the_glass_and_scroll_it_a_line(
        tour, &tabs,
    );
    a_click_on_a_switchs_square_flips_it_and_on_its_label_leaves_it(tour);
    control_plus_and_minus_make_the_glasss_type_a_size_larger_and_smaller_breaking_no_rule(tour);
    a_click_on_another_tab_shows_it_and_the_tab_box_keeps_its_size(tour);
    a_drag_along_a_gauge_moves_its_value(tour);
    a_double_click_on_a_gauge_opens_its_box_with_the_caret_in_it(tour);
    stepping_a_gauge_through_its_range_moves_no_field(tour);
    a_tabs_columns_move_in_blocks_each_shown_whole_or_hidden_and_the_cursor_reaches_the_last(tour);
    a_click_where_nothing_is_to_be_clicked_gives_the_keys_to_the_page_or_the_sidebar_clicked(tour);
    every_tab_of_both_sides_of_a_tracks_page_shows_its_own_rows_in_a_tab_box_of_one_height(
        tour, &tabs,
    );
    menus::f1_opens_the_keys_list_over_the_page_and_escape_closes_it_before_the_page_under_it(tour);
}

/// The first track's Instrument side on each other engine its Engine offers, such as the General MIDI player and MIDI,
/// a stop on every tab the engine shows, the set put back by Undo after each, so that every sound tab of every engine is
/// pictured.
pub(crate) fn every_engine_shows_each_of_its_instrument_tabs(tour: &mut UiTour) {
    let (track, _) = crate::first_track_tabs();
    let _: UiShown = tour.ask(&UiDoorStep::Open { text: track });
    tour.click(INSTRUMENT_SIDE);
    for (engine, tabs) in crate::first_track_engines() {
        // The Engine stands on every engine's first tab, the instrument's settings.
        if let Some(first) = tabs.first() {
            tour.click(first);
        }
        tour.click(ENGINE_FIELD);
        tour.click(&engine);
        for tab in &tabs {
            tour.click(tab);
            tour.stop();
        }
        tour.press(&[UNDO]);
    }
    let _: serde_json::Value = tour.ask(&UiDoorStep::Back);
}

/// On a track's page and its first tab, left there: at the least size and the largest type, each tab of both sides
/// whose own rows stand past the glass shows the arrows, which scroll it a line, and every other shows none.
fn the_tab_boxs_text_arrows_show_only_where_it_is_taller_than_the_glass_and_scroll_it_a_line(
    tour: &mut UiTour,
    tabs: &[UiDetailsDescription],
) {
    let fits: UiArrowScroll = tour.ask(&UiDoorStep::ScrollArrow { down: true, count: 1 });
    tour.expect(!fits.overflows && !fits.is_shown, format!("the tab box fits the glass: {fits:?}"));
    tour.at_least_size(|tour| {
        tour.press(&[LARGER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
        let mut overflowing = 0;
        for page in tabs {
            let tab = click_side_and_tab(tour, page);
            let scrolled: UiArrowScroll =
                tour.ask(&UiDoorStep::ScrollArrow { down: true, count: 1 });
            tour.expect(
                scrolled.overflows == scrolled.is_shown,
                format!("{tab}'s arrows show only where it overflows: {scrolled:?}"),
            );
            if scrolled.overflows {
                overflowing += 1;
                tour.expect(scrolled.rows == 1, format!("{tab}'s arrow scrolls {scrolled:?}"));
                tour.expect(
                    scrolled.glass.abs() < f64::EPSILON,
                    format!("the glass itself scrolls on {tab}: {scrolled:?}"),
                );
            }
        }
        tour.expect(overflowing > 0, "no tab stands past the glass at the largest type");
        tour.press(&[SMALLER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
    });
    if let Some(first) = tabs.first() {
        click_side_and_tab(tour, first);
    }
}

/// The side and the tab a page of a tab stands on clicked, so that the page shows that tab; the tab's title.
fn click_side_and_tab(tour: &mut UiTour, page: &UiDetailsDescription) -> String {
    if let Some(side) = page.sides.labels.iter().find(|side| side.is_chosen) {
        tour.click(&side.title);
    }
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

/// A double click on a field by its label gives its box the caret, and ESC closes the box.
fn double_click_opens_its_box(tour: &mut UiTour, label: &str) {
    let focus: UiBoxFocus = tour.ask(&UiDoorStep::DoubleClick { text: label.into() });
    tour.expect(focus.is_box_focused, format!("a double click on {label} gives its box the caret"));
    tour.press(&[ESCAPE_KEY]);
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
    tour.at_least_size(the_wide_tabs_columns_move_in_blocks_to_the_last);
    tour.stop();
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
    // A click on Restart, a choice field, opens its dropdown too, whose picture is saved; ESC closes it, the cursor
    // staying on the field.
    tour.click("Restart");
    let _: String = tour.ask(&UiDoorStep::Picture { path: picture_path(DROPDOWN_PICTURE) });
    tour.press(&["Escape"]);
    tour.press(&[RIGHT; COLUMNS_BEFORE_THE_LAST]);
    let cursor: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(
        cursor.text.as_deref() == Some(PAST_THE_EDGE),
        format!("the cursor reaches {:?}", cursor.text),
    );
    let reached = move_columns(tour, 0);
    let mut columns = reached.iter().flat_map(|row| &row.columns);
    let shorten = columns.find(|column| column.name.starts_with("Shorten"));
    let is_whole = shorten.is_some_and(|column| column.is_shown && column.is_whole);
    tour.expect(is_whole, format!("the cursor's column is not shown whole: {reached:#?}"));
}

fn a_click_where_nothing_is_to_be_clicked_gives_the_keys_to_the_page_or_the_sidebar_clicked(
    tour: &mut UiTour,
) {
    let opened: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    let _: UiDetailsCursorWords = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: true });
    tour.press(&[DOWN]);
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

/// Each tab clicked shows its own rows, in a tab box as high as every other tab's of its side, a tab of a table such as
/// the Mod Matrix's and one of a list such as More Generators' included.
fn every_tab_of_both_sides_of_a_tracks_page_shows_its_own_rows_in_a_tab_box_of_one_height(
    tour: &mut UiTour,
    tabs: &[UiDetailsDescription],
) {
    let mut heights: BTreeMap<String, Option<f64>> = BTreeMap::new();
    for page in tabs {
        let side =
            page.sides.labels.iter().find(|side| side.is_chosen).map(|side| side.title.clone());
        let tab = click_side_and_tab(tour, page);
        let shown = tour.stop().shown;
        let shows_rows = first_words(page).is_some_and(|words| shown.text.contains(&words));
        tour.expect(shows_rows, format!("{tab} does not show its own rows: {shown:?}"));
        let measured: UiFieldBoxes = tour.ask(&UiDoorStep::Boxes);
        let height = measured.tab_box.map(|tab_box| tab_box.height);
        let first = heights.entry(side.unwrap_or_default()).or_insert(height);
        let is_same = (*first)
            .zip(height)
            .is_some_and(|(first, height)| (first - height).abs() < f64::EPSILON);
        tour.expect(is_same, format!("{tab}'s tab box is {height:?} high, its side's {first:?}"));
    }
}

/// The first words a tab shows of its own: its first field's label, its table's first heading, its list's first row
/// or its drawing's first line.
fn first_words(page: &UiDetailsDescription) -> Option<String> {
    let columns = page.groups.iter().flat_map(|group| &group.columns);
    let first_row = columns.flat_map(|column| &column.fields).next().map(|field| &field.label);
    let first_heading = page.table.iter().flat_map(|table| &table.columns).next();
    let first_listed = page.list.iter().flat_map(|list| &list.rows).next();
    let first_line =
        page.grid.iter().flat_map(|grid| &grid.drawing.lines).find(|line| !line.trim().is_empty());
    first_row
        .cloned()
        .or_else(|| first_heading.map(|heading| heading.title.clone()))
        .or_else(|| first_listed.map(|row| row.name().to_string()))
        .or_else(|| first_line.map(|line| line.trim().to_string()))
}

pub(crate) fn every_track_and_scene_of_arrange_opens_its_own_page_naming_it(tour: &mut UiTour) {
    let arrange = crate::test_arrange();
    let tracks = arrange.tracks().map(|track| track.name.clone());
    let scenes = arrange.scenes.iter().map(|scene| scene.header.name.clone());
    for name in tracks.chain(scenes) {
        let _: UiShown = tour.ask(&UiDoorStep::Open { text: name.clone() });
        let opened = tour.walk_page(&name).shown;
        tour.expect(opened.text.contains(&name), format!("{name}'s page does not name it"));
    }
}

/// Each clip of Arrange, reached by the arrows from its scene's name, opens its own page naming its track and scene.
pub(crate) fn every_clip_of_arrange_opens_its_own_page_naming_its_track_and_scene(
    tour: &mut UiTour,
) {
    let arrange = crate::test_arrange();
    let _: UiShown = tour.ask(&UiDoorStep::Open { text: arrange.scenes[0].header.name.clone() });
    tour.press(&["Escape"]);
    let mut is_first_clip = true;
    for (row, scene) in arrange.scenes.iter().enumerate() {
        for track in arrange.tracks() {
            if arrange.clip_at(track.id, scene.header.id).is_none() {
                continue;
            }
            let place = Focus::Clip { track: track.id, scene: scene.header.id };
            let column = crate::arrange::rights_to(&arrange, row, &place).unwrap_or_default();
            tour.press(&vec![RIGHT; column]);
            tour.press(&["Enter"]);
            let opened =
                tour.walk_page(&format!("clip {} {}", scene.header.name, track.name)).covering;
            let is_named = [&track.name, &scene.header.name]
                .iter()
                .all(|name| opened.caption.contains(name.as_str()));
            tour.expect(
                is_named,
                format!("the clip of {} in {} opens {opened:?}", track.name, scene.header.name),
            );
            j_opens_a_clips_one_pattern_or_else_the_clip(tour, &track.name, &scene.header.name);
            if is_first_clip {
                a_clips_pattern_opens_over_it(tour);
                is_first_clip = false;
            }
            tour.press(&vec![LEFT; column]);
        }
        tour.press(&[DOWN]);
    }
}

/// From Arrange's cursor on a clip, J opens its one pattern or, where it has several, the clip;
/// ESC goes back to Arrange, its cursor on the clip.
fn j_opens_a_clips_one_pattern_or_else_the_clip(tour: &mut UiTour, track: &str, scene: &str) {
    let patterns = crate::clip_patterns(track, scene);
    let before: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.press(&[JUMP]);
    let caption = tour.stop().covering.caption;
    let kind = if patterns.len() == 1 { PATTERN_CAPTION } else { CLIP_CAPTION };
    tour.expect(
        caption.contains(kind),
        format!("J on {track} in {scene} ({} patterns) opens {caption}", patterns.len()),
    );
    tour.press(&["Escape"]);
    let after: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(after.text == before.text, format!("ESC from J comes back on {:?}", after.text));
}

/// From Arrange's cursor on a clip: the clip opened, its first pattern opened over it; ESC goes back to the clip,
/// its cursor on the pattern's row, where J opens the pattern again, walked and closed by Back to Arrange, which goes
/// straight to Arrange.
fn a_clips_pattern_opens_over_it(tour: &mut UiTour) {
    tour.press(&["Enter", DOWN]);
    let on_row: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.press(&["Enter", "Escape"]);
    let back: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(
        back.text == on_row.text,
        format!("ESC from a pattern comes back on {:?}", back.text),
    );
    tour.press(&[JUMP]);
    let opened = tour.walk_page("a clip's pattern").covering;
    tour.expect(
        opened.caption.contains(PATTERN_CAPTION),
        format!("the clip's pattern opens {opened:?}"),
    );
}

/// Each draw's page is one screen, named by the draw: its settings, then the strip of its slots as the text UI draws it.
pub(crate) fn every_draw_opens_its_own_page_of_its_settings_then_its_slots(tour: &mut UiTour) {
    let rows = choose_mode(tour, DRAWS);
    tour.expect(!rows.is_empty(), "the Draws mode lists no draws");
    for row in &rows {
        tour.click_row(row);
        tour.press(&["Enter"]);
        let opened = tour.stop();
        let lines = crate::draw_lines(DRAWS, row);
        let numbers = lines.len().checked_sub(SLOT_NUMBERS_FROM_END).and_then(|at| lines.get(at));
        let numbers = numbers.map(|line| line.trim()).unwrap_or_default();
        let shown = &opened.shown;
        let is_shown = opened.names(row) && shown.text.contains(numbers);
        tour.expect(is_shown, format!("{row}'s page does not show its name and {numbers:?}"));
        tour.expect(
            shown.is_cursor_seen,
            format!("the cursor on {row}'s page lies outside the glass"),
        );
        let _: serde_json::Value = tour.ask(&UiDoorStep::Back);
        choose_mode(tour, DRAWS);
    }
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
