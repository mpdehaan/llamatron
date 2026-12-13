// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A details page on the tour: every track, scene and clip of Arrange opens its own page naming it, and a clip's
//! pattern opens over it; every tab of both sides of a track's page shows its own rows; a tab's columns move in
//! blocks, never cut at the glass's edge; a click on another tab shows it in the same tab box, a drag on a gauge
//! changes its value, a stepped value moves no field, a click where nothing is to be clicked gives the keys to the
//! page or the sidebar clicked, every draw section opens and closes on a click, Space and ENTER, and a tab box taller
//! than the glass shows text arrows that scroll it a line. In the real window alone: a key pressed while the page
//! slides in acts at once.

use std::collections::BTreeMap;

use llamatron_ux::description::arrange::UiArrangeDescription;
use llamatron_ux::keys::constants::J;
use llamatron_ux::sample_pages::page_sample::UiPageFile;
use llamatron_ux::sample_pages::sample_file::UiSampleFile;
use llamatron_ux::testing::constants::{DRAWS_PAGE, SAMPLE_TRACK_PAGE};
use llamatron_ux::window::page_address::UiPageAddress;
use serde::Deserialize;

use crate::constants::DROPDOWN_PICTURE;
use crate::lists::{choose_mode, DRAWS};
use crate::tour::{picture_path, UiTour};
use crate::window::UiShown;
use crate::{menus, UiDoorStep, UiPageDoor};

/// The key that opens the page of what the cursor is on, the web engine's name for it the tracker's, and how the
/// captions of the pages it opens from a clip name what they edit.
pub(crate) const JUMP: &str = J;
const PATTERN_CAPTION: &str = "Pattern:";
const CLIP_CAPTION: &str = "Clip:";
/// Where along the gauge a drag ends, as a share of its width, the value it then shows, and the moves it takes.
const DRAGGED_TO: f64 = 0.8;
const DRAGGED_VALUE: &str = "80%";
const DRAG_MOVES: u32 = 5;
/// Steps of `]` that take a centered gauge from its middle past its end.
const STEPS_PAST_THE_END: usize = 12;
/// The tab of a track's page whose fourth column runs past the glass at 1280 by 800, and that column's first label.
const WIDE_TAB: &str = "Timing";
const PAST_THE_EDGE: &str = "Shorten step";
/// Clicks of a row's chevron, more than its columns, so that the row is moved to its end.
const CHEVRON_CLICKS: i32 = 5;
/// The wide tab's columns before its last, in the row its first field stands in.
const COLUMNS_BEFORE_THE_LAST: usize = 3;
/// A page's height in pixels short enough that a track's tallest tab is taller than its glass, and the headless page's
/// own height (`src/ux/tauri/web/headless_page.mjs`).
const SHORT_PAGE: u32 = 480;
const FULL_PAGE: u32 = 800;
/// The tab of a track's page with a gauge, and that gauge's label.
const GAUGE_TAB: &str = "Musician";
const GAUGE: &str = "Loudness";

/// A box's size, or a field's place, in the page's pixels.
#[derive(Deserialize, Debug, PartialEq)]
struct UiPixelSize {
    width: f64,
    height: f64,
}

#[derive(Deserialize, Debug, PartialEq)]
struct UiPixelPosition {
    left: f64,
    top: f64,
}

/// The tab box's size and each field's place by its label.
#[derive(Deserialize, Debug, PartialEq)]
struct UiFieldBoxes {
    tab_box: Option<UiPixelSize>,
    fields: BTreeMap<String, UiPixelPosition>,
}

#[derive(Deserialize)]
struct UiDetailsCursorWords {
    text: Option<String>,
}

#[derive(Deserialize)]
struct UiDraggedValue {
    value: Option<String>,
}

/// A row of columns: whether columns lie past either end, and each column.
#[derive(Deserialize, Debug)]
struct UiColumnRow {
    more_before: bool,
    more_after: bool,
    columns: Vec<UiColumnVisibility>,
}

/// A column by its heading or first label, whether it is shown, and whether it lies whole inside the glass.
#[derive(Deserialize, Debug)]
struct UiColumnVisibility {
    name: String,
    is_shown: bool,
    is_whole: bool,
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

/// The tracker's marks of an open and a closed draw section before its title, as the page draws them.
const OPEN_SECTION: &str = "- ";
const CLOSED_SECTION: &str = "+ ";

/// The sample track's page opened from Arrange by a double-click on its name and held to what a track's page does,
/// then closed by ESC under the keys list.
pub(crate) fn a_tracks_page(tour: &mut UiTour) {
    let file = UiPageFile::read(SAMPLE_TRACK_PAGE).expect("the track's page has its file");
    let UiPageAddress::Track { track } = &file.address else {
        panic!("{SAMPLE_TRACK_PAGE} is a track's page");
    };
    let _: UiShown = tour.ask(&UiDoorStep::Open { text: track.clone() });
    tour.stop();
    menus::tabs_that_do_not_fit_scroll_sideways_behind_a_chevron_at_each_end_that_has_more(tour);
    the_tab_boxs_text_arrows_show_only_where_it_is_taller_than_the_glass_and_scroll_it_a_line(tour);
    a_click_on_another_tab_shows_it_and_the_tab_box_keeps_its_size(tour);
    a_drag_along_a_gauge_sets_its_value_to_the_place_dragged_to(tour);
    stepping_a_gauge_through_its_range_moves_no_field(tour);
    a_tabs_columns_move_in_blocks_each_shown_whole_or_hidden_and_the_cursor_reaches_the_last(tour);
    a_click_where_nothing_is_to_be_clicked_gives_the_keys_to_the_page_or_the_sidebar_clicked(tour);
    every_tab_of_both_sides_of_a_tracks_page_shows_its_own_rows_when_clicked(tour, &file);
    menus::f1_opens_the_keys_list_over_the_page_and_escape_closes_it_before_the_page_under_it(tour);
}

/// On a track's page and its first tab.
fn the_tab_boxs_text_arrows_show_only_where_it_is_taller_than_the_glass_and_scroll_it_a_line(
    tour: &mut UiTour,
) {
    let fits: UiArrowScroll = tour.ask(&UiDoorStep::ScrollArrow { down: true, count: 1 });
    tour.expect(!fits.overflows && !fits.is_shown, format!("the tab box fits the glass: {fits:?}"));
    let _: String = tour.ask(&UiDoorStep::Height { height: SHORT_PAGE });
    let scrolled: UiArrowScroll = tour.ask(&UiDoorStep::ScrollArrow { down: true, count: 1 });
    tour.expect(
        scrolled.overflows && scrolled.is_shown,
        format!("the short page shows no arrow: {scrolled:?}"),
    );
    tour.expect(scrolled.rows == 1, format!("the arrow scrolls {scrolled:?}"));
    tour.expect(
        scrolled.glass.abs() < f64::EPSILON,
        format!("the glass itself scrolls: {scrolled:?}"),
    );
    let _: String = tour.ask(&UiDoorStep::Height { height: FULL_PAGE });
}

fn a_click_on_another_tab_shows_it_and_the_tab_box_keeps_its_size(tour: &mut UiTour) {
    let before: UiFieldBoxes = tour.ask(&UiDoorStep::Boxes);
    let after: UiFieldBoxes = tour.ask(&UiDoorStep::Click { text: GAUGE_TAB.into() });
    tour.expect(after.fields.contains_key(GAUGE), format!("{GAUGE_TAB} shows {after:?}"));
    let is_same = before.tab_box.is_some() && before.tab_box == after.tab_box;
    tour.expect(is_same, format!("the tab box changes from {before:?} to {after:?}"));
}

/// On the tab with the gauge.
fn a_drag_along_a_gauge_sets_its_value_to_the_place_dragged_to(tour: &mut UiTour) {
    let step = UiDoorStep::Drag { label: GAUGE.into(), to: DRAGGED_TO, moves: DRAG_MOVES };
    let dragged: UiDraggedValue = tour.ask(&step);
    tour.expect(
        dragged.value.as_deref() == Some(DRAGGED_VALUE),
        format!("the drag sets {:?}", dragged.value),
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
fn cut_columns(rows: &[UiColumnRow]) -> Vec<String> {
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
    tour.press(&["ArrowRight"; COLUMNS_BEFORE_THE_LAST]);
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
    tour.stop();
}

fn a_click_where_nothing_is_to_be_clicked_gives_the_keys_to_the_page_or_the_sidebar_clicked(
    tour: &mut UiTour,
) {
    let opened: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    let _: UiDetailsCursorWords = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: true });
    tour.press(&["ArrowDown"]);
    let in_sidebar: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(
        in_sidebar.text == opened.text,
        "the keys went to the page, not the sidebar clicked",
    );
    let _: UiDetailsCursorWords = tour.ask(&UiDoorStep::ClickBlank { in_sidebar: false });
    tour.press(&["ArrowDown"]);
    let on_page: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(on_page.text != opened.text, "the keys did not come back to the page clicked");
}

fn every_tab_of_both_sides_of_a_tracks_page_shows_its_own_rows_when_clicked(
    tour: &mut UiTour,
    file: &UiPageFile,
) {
    for sample in &file.tabs {
        let side = sample.sides.iter().find(|side| side.is_chosen).map(|side| side.title.clone());
        let tab = sample.chosen_tab().map(|tab| tab.title.clone()).unwrap_or_default();
        if let Some(side) = side {
            tour.click(&side);
        }
        tour.click(&tab);
        let shown = tour.stop().shown;
        let first_row = sample.fields().next().map(|field| field.label.clone());
        let first_line =
            sample.grid.iter().flat_map(|grid| &grid.lines).find(|line| !line.trim().is_empty());
        let expected = first_row.or_else(|| first_line.map(|line| line.trim().to_string()));
        let shows_rows = expected.is_some_and(|words| shown.text.contains(&words));
        tour.expect(shows_rows, format!("{tab} does not show its own rows: {shown:?}"));
    }
}

pub(crate) fn every_track_and_scene_of_arrange_opens_its_own_page_naming_it(tour: &mut UiTour) {
    let arrange: UiArrangeDescription = UiSampleFile::Arrange.read();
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
    let arrange: UiArrangeDescription = UiSampleFile::Arrange.read();
    let _: UiShown = tour.ask(&UiDoorStep::Open { text: arrange.scenes[0].header.name.clone() });
    tour.press(&["Escape"]);
    let mut is_first_clip = true;
    for scene in &arrange.scenes {
        for (column, track) in arrange.tracks().enumerate() {
            if arrange.clip_at(&track.name, &scene.header.name).is_none() {
                continue;
            }
            tour.press(&vec!["ArrowRight"; column + 1]);
            tour.press(&["Enter"]);
            let opened =
                tour.walk_page(&format!("clip {} {}", scene.header.name, track.name)).shown;
            let is_named = [&track.name, &scene.header.name]
                .iter()
                .all(|name| opened.text.contains(name.as_str()));
            tour.expect(
                is_named,
                format!("the clip of {} in {} opens {opened:?}", track.name, scene.header.name),
            );
            j_opens_a_clips_one_pattern_or_else_the_clip(tour, &track.name, &scene.header.name);
            if is_first_clip {
                a_clips_pattern_opens_over_it(tour);
                is_first_clip = false;
            }
            tour.press(&vec!["ArrowLeft"; column + 1]);
        }
        tour.press(&["ArrowDown"]);
    }
}

/// From Arrange's cursor on a clip, J opens its one pattern or, where it has several, the clip, as the tracker's J
/// does; ESC goes back to Arrange, its cursor on the clip.
fn j_opens_a_clips_one_pattern_or_else_the_clip(tour: &mut UiTour, track: &str, scene: &str) {
    let clip = UiPageAddress::Clip { track: track.to_string(), scene: scene.to_string() };
    let patterns = UiPageFile::of(&clip).map(UiPageFile::list_names).unwrap_or_default();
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
/// its cursor on the pattern's row, where J opens the pattern again, walked and closed by the back arrow, which goes
/// straight to Arrange.
fn a_clips_pattern_opens_over_it(tour: &mut UiTour) {
    tour.press(&["Enter", "ArrowDown"]);
    let on_row: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.press(&["Enter", "Escape"]);
    let back: UiDetailsCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(
        back.text == on_row.text,
        format!("ESC from a pattern comes back on {:?}", back.text),
    );
    tour.press(&[JUMP]);
    let opened = tour.walk_page("a clip's pattern").shown;
    tour.expect(
        opened.text.contains("Editing Pattern"),
        format!("the clip's pattern opens {opened:?}"),
    );
}

pub(crate) fn every_draw_section_opens_and_closes_on_a_click_and_on_space_and_enter_showing_its_lines(
    tour: &mut UiTour,
) {
    let page = UiPageFile::read(DRAWS_PAGE).expect("the draws' page is made");
    let sections = page.tabs.first().map(|tab| tab.sections.clone()).unwrap_or_default();
    tour.expect(!sections.is_empty(), "the Draws page has no sections");
    let rows = choose_mode(tour, DRAWS);
    tour.click_row(rows.first().map(String::as_str).unwrap_or_default());
    tour.press(&["Enter"]);
    for section in sections {
        let title = &section.title;
        let first_line =
            section.grid.lines.iter().map(|line| line.trim()).find(|line| !line.is_empty());
        let first_line = first_line.unwrap_or_default().to_string();
        let expect = |tour: &mut UiTour, moment: &str, mark: &str| {
            let shown = tour.stop().shown;
            tour.expect(
                shown.text.contains(&format!("{mark}{title}")),
                format!("{title} after {moment} is not marked {mark:?}"),
            );
            let shows_lines = mark != OPEN_SECTION || shown.text.contains(&first_line);
            tour.expect(
                shows_lines,
                format!("{title} after {moment} does not show {first_line:?}"),
            );
            tour.expect(
                shown.is_cursor_seen,
                format!("after {moment}, the cursor on {title} lies outside the glass"),
            );
        };
        if !section.is_open {
            tour.click(&format!("{CLOSED_SECTION}{title}"));
            expect(tour, "a click", OPEN_SECTION);
        }
        tour.press(&[" "]);
        expect(tour, "Space", CLOSED_SECTION);
        tour.press(&["Enter"]);
        expect(tour, "ENTER", OPEN_SECTION);
        tour.click(&format!("{OPEN_SECTION}{title}"));
        expect(tour, "a click on the open one", CLOSED_SECTION);
    }
    let _: serde_json::Value = tour.ask(&UiDoorStep::Back);
}

#[test]
#[ignore = "opens the real window, whose frames it times: run by make -f Makefile.dev test-window"]
fn a_key_pressed_while_the_page_slides_in_acts_at_once() {
    let mut door = UiPageDoor::in_window();
    door.press(&["ArrowUp", "ArrowRight"]);
    let keys = ["Enter", "ArrowDown", "ArrowDown"];
    let timed = door.press(&keys);
    assert_eq!(timed.unchanged, 0, "{timed}");
    assert_eq!(usize::try_from(timed.painted_first).ok(), Some(keys.len()), "{timed}");
    let cursor: UiDetailsCursorWords = door.ask(&UiDoorStep::Cursor);
    assert_eq!(cursor.text.as_deref(), Some("Kind"));
}
