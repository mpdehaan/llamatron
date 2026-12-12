// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A details page on the glass: it covers the page area whole, with its stripe, its back arrow and the caption naming
//! what it edits first on the glass, when it opens and after it closes, and the back arrow goes straight to Arrange
//! from two pages over it; every track, scene and clip of Arrange opens its own page; every tab of both sides of a track's page
//! shows its own rows; a tab's columns move in blocks, never cut at the glass's edge; a pattern opens in both its
//! views; a click on another tab shows it in the same tab box, a drag on a gauge changes its value, a stepped value
//! moves no field, a key pressed while the page slides in acts at once, every draw section opens and closes on a click,
//! Space and ENTER, and a tab box taller than the glass shows text arrows that scroll it a line.

use std::collections::BTreeMap;

use llamatron_ux::description::arrange::ArrangeDescription;
use llamatron_ux::sample_pages::page_sample::PageFile;
use llamatron_ux::sample_pages::sample_file::SampleFile;
use llamatron_ux::sample_pages::sample_start::SampleStart;
use llamatron_ux::testing::constants::{DRAWS_PAGE, SAMPLE_TRACK_PAGE};
use serde::Deserialize;

use crate::{DoorStep, PageDoor};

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
/// A page's height in pixels short enough that a track's tallest tab is taller than its glass.
const SHORT_PAGE: u32 = 480;

/// A box's size, or a field's place, in the page's pixels.
#[derive(Deserialize, Debug, PartialEq)]
struct Size {
    width: f64,
    height: f64,
}

#[derive(Deserialize, Debug, PartialEq)]
struct Place {
    left: f64,
    top: f64,
}

/// The tab box's size and each field's place by its label.
#[derive(Deserialize, Debug, PartialEq)]
struct FieldBoxes {
    tab_box: Option<Size>,
    fields: BTreeMap<String, Place>,
}

#[derive(Deserialize)]
struct CursorWords {
    text: Option<String>,
}

#[derive(Deserialize)]
struct DraggedValue {
    value: Option<String>,
}

/// Every word on the glass, the tab chosen, the name of the view the page is in, and whether the view's switch stands
/// clear above the tab box.
#[derive(Deserialize, Debug)]
struct Shown {
    is_cursor_seen: bool,
    text: String,
    chosen: Option<String>,
    view: Option<String>,
    is_switch_clear: bool,
}

/// A row of columns: whether columns lie past either end, and each column.
#[derive(Deserialize, Debug)]
struct ColumnRow {
    more_before: bool,
    more_after: bool,
    columns: Vec<ShownColumn>,
}

/// A column by its heading or first label, whether it is shown, and whether it lies whole inside the glass.
#[derive(Deserialize, Debug)]
struct ShownColumn {
    name: String,
    is_shown: bool,
    is_whole: bool,
}

/// The window opened on the first track's page, from Arrange's first scene: up to the corner, right to the track.
fn on_tracks_page() -> PageDoor {
    let mut door = PageDoor::headless();
    door.press(&["ArrowUp", "ArrowRight", "Enter"]);
    door
}

/// How the page area is covered: the glass shown whole inside it, nothing scrolled, how many of Arrange's headers
/// and cells show, the stripe's color, the caption first on the glass, and the back arrow's words, empty where none
/// stands.
#[derive(Deserialize, Debug)]
struct Covering {
    is_inside: bool,
    scrolled: f64,
    arrange_shown: u32,
    stripe: String,
    caption: String,
    back: String,
}

/// What is wrong with a details page as it covers the page area, each problem after the moment it was found at.
fn details_page_problems(moment: &str, covering: &Covering) -> Vec<String> {
    let problems = [
        (!covering.is_inside, "its glass is not whole inside the page area"),
        (covering.scrolled.abs() > f64::EPSILON, "the page area or its glass is scrolled"),
        (covering.arrange_shown > 0, "part of Arrange shows on it"),
        (covering.stripe.is_empty(), "it shows no stripe"),
        (covering.caption.is_empty(), "its glass does not first name what it edits"),
        (covering.back.is_empty(), "it shows no back arrow saying what it does"),
    ];
    let found = problems.into_iter().filter(|(is_wrong, _)| *is_wrong);
    found.map(|(_, problem)| format!("{moment}: {problem}: {covering:?}")).collect()
}

#[test]
fn every_details_page_covers_the_page_area_whole_with_its_stripe_caption_and_back_icon_when_opened_and_closed(
) {
    let mut broken = Vec::new();
    for name in PageFile::names() {
        let mut door = PageDoor::headless_on(Some(SampleStart::Page(name.clone())));
        let opened: Covering = door.ask(&DoorStep::Covering);
        broken.extend(details_page_problems(&format!("{name} opened"), &opened));
        door.press(&["Escape"]);
        let closed: Covering = door.ask(&DoorStep::Covering);
        if !closed.is_inside || closed.scrolled.abs() > f64::EPSILON {
            broken
                .push(format!("{name} closed: Arrange's glass is not whole in place: {closed:?}"));
        }
    }
    assert!(broken.is_empty(), "{broken:#?}");
}

/// The window on a clip's pattern, two pages over Arrange: right from the first scene to its first clip, ENTER on
/// it, ENTER on its first pattern.
fn on_a_clips_pattern() -> PageDoor {
    let mut door = PageDoor::headless();
    door.press(&["ArrowRight", "Enter", "ArrowDown", "Enter"]);
    door
}

#[test]
fn the_back_arrow_goes_straight_to_arrange_from_a_page_opened_over_another() {
    let mut door = on_a_clips_pattern();
    let opened: Covering = door.ask(&DoorStep::Covering);
    assert!(!opened.back.is_empty(), "{opened:?}");
    let home: Covering = door.ask(&DoorStep::Back);
    assert!(home.back.is_empty(), "no back arrow stands over Arrange: {home:?}");
    assert!(home.caption.is_empty(), "Arrange is shown: {home:?}");
}

#[test]
fn every_track_scene_and_clip_of_arrange_opens_its_own_page_naming_it() {
    let arrange: ArrangeDescription = SampleFile::Arrange.read();
    let mut door = PageDoor::headless();
    let mut problems = Vec::new();
    let tracks = arrange.tracks().map(|track| track.name.clone());
    let scenes = arrange.scenes.iter().map(|scene| scene.header.name.clone());
    for name in tracks.chain(scenes) {
        let opened: Shown = door.ask(&DoorStep::Open { text: name.clone() });
        if !opened.text.contains(&name) {
            problems.push(format!("{name}'s page does not name it"));
        }
        door.press(&["Escape"]);
    }
    let _: Shown = door.ask(&DoorStep::Open { text: arrange.scenes[0].header.name.clone() });
    door.press(&["Escape"]);
    for scene in &arrange.scenes {
        for (column, track) in arrange.tracks().enumerate() {
            if arrange.clip_at(&track.name, &scene.header.name).is_none() {
                continue;
            }
            door.press(&vec!["ArrowRight"; column + 1]);
            door.press(&["Enter"]);
            let opened: Shown = door.ask(&DoorStep::Shown);
            if ![&track.name, &scene.header.name]
                .iter()
                .all(|name| opened.text.contains(name.as_str()))
            {
                problems.push(format!(
                    "the clip of {} in {} opens {opened:?}",
                    track.name, scene.header.name
                ));
            }
            door.press(&["Escape"]);
            door.press(&vec!["ArrowLeft"; column + 1]);
        }
        door.press(&["ArrowDown"]);
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn every_tab_of_both_sides_of_a_tracks_page_shows_its_own_rows_when_clicked() {
    let file = PageFile::read(SAMPLE_TRACK_PAGE).expect("the track's page has its file");
    let mut door = PageDoor::headless_on(Some(SampleStart::Page(SAMPLE_TRACK_PAGE.to_string())));
    let mut problems = Vec::new();
    for sample in &file.tabs {
        let side = sample.sides.iter().find(|side| side.is_chosen).map(|side| side.title.clone());
        let tab = sample.chosen_tab().map(|tab| tab.title.clone()).unwrap_or_default();
        if let Some(side) = side {
            let _: FieldBoxes = door.ask(&DoorStep::Click { text: side });
        }
        let _: FieldBoxes = door.ask(&DoorStep::Click { text: tab.clone() });
        let shown: Shown = door.ask(&DoorStep::Shown);
        let first_row = sample.fields().next().map(|field| field.label.clone());
        let first_line =
            sample.grid.iter().flat_map(|grid| &grid.lines).find(|line| !line.trim().is_empty());
        let expected = first_row.or_else(|| first_line.map(|line| line.trim().to_string()));
        let shows_rows = expected.is_some_and(|words| shown.text.contains(&words));
        if shown.chosen.as_deref() != Some(tab.as_str()) || !shows_rows {
            problems.push(format!("{tab}: {shown:?}"));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// What is wrong with a tab's rows of columns: a column cut at the glass's edge, or one shown out of the glass.
fn cut_columns(rows: &[ColumnRow]) -> Vec<String> {
    let columns = rows.iter().flat_map(|row| &row.columns);
    columns
        .filter(|column| column.is_shown && !column.is_whole)
        .map(|column| column.name.clone())
        .collect()
}

#[test]
fn a_tabs_columns_move_in_blocks_each_shown_whole_or_hidden_and_the_cursor_reaches_the_last() {
    let mut door = on_tracks_page();
    let _: FieldBoxes = door.ask(&DoorStep::Click { text: WIDE_TAB.to_string() });
    let at_first: Vec<ColumnRow> = door.ask(&DoorStep::Columns { chevrons: 0 });
    assert!(cut_columns(&at_first).is_empty(), "{at_first:#?}");
    assert!(
        at_first.iter().any(|row| row.more_after),
        "a column lies past the glass: {at_first:#?}"
    );
    let to_the_last: Vec<ColumnRow> = door.ask(&DoorStep::Columns { chevrons: CHEVRON_CLICKS });
    assert!(cut_columns(&to_the_last).is_empty(), "{to_the_last:#?}");
    assert!(to_the_last.iter().all(|row| !row.more_after), "{to_the_last:#?}");
    let back_again: Vec<ColumnRow> = door.ask(&DoorStep::Columns { chevrons: -CHEVRON_CLICKS });
    assert!(cut_columns(&back_again).is_empty(), "{back_again:#?}");
    assert!(back_again.iter().all(|row| !row.more_before), "{back_again:#?}");
    // A click on Restart, a choice field, opens its picker too, which ESC closes, the cursor staying on the field.
    let _: FieldBoxes = door.ask(&DoorStep::Click { text: "Restart".to_string() });
    door.press(&["Escape"]);
    door.press(&["ArrowRight"; COLUMNS_BEFORE_THE_LAST]);
    let cursor: CursorWords = door.ask(&DoorStep::Cursor);
    assert_eq!(cursor.text.as_deref(), Some(PAST_THE_EDGE));
    let reached: Vec<ColumnRow> = door.ask(&DoorStep::Columns { chevrons: 0 });
    assert!(cut_columns(&reached).is_empty(), "{reached:#?}");
    let columns = reached.iter().flat_map(|row| &row.columns);
    let shorten = columns.into_iter().find(|column| column.name.starts_with("Shorten"));
    assert!(shorten.is_some_and(|column| column.is_shown && column.is_whole), "{reached:#?}");
    let broken: Vec<String> = door.ask(&DoorStep::Layout);
    assert!(broken.is_empty(), "{broken:#?}");
}

#[test]
fn a_pattern_opens_from_a_clips_patterns_in_both_its_views_switched_by_the_button_at_the_glasss_top_right(
) {
    let mut door = on_a_clips_pattern();
    let roll: Shown = door.ask(&DoorStep::Shown);
    let hint = "Steps or piano roll (Tab)".to_string();
    let _: serde_json::Value = door.ask(&DoorStep::Button { hint });
    let steps: Shown = door.ask(&DoorStep::Shown);
    assert!(roll.text.contains("Editing Pattern"), "{roll:?}");
    assert_eq!(roll.view.as_deref(), Some("Piano roll"));
    assert_eq!(steps.view.as_deref(), Some("Steps"));
    assert!(roll.is_switch_clear && steps.is_switch_clear, "{roll:?} {steps:?}");
    assert_ne!(roll.text, steps.text);
}

#[test]
fn a_click_where_nothing_is_to_be_clicked_gives_the_keys_to_the_page_or_the_sidebar_clicked() {
    let mut door = on_tracks_page();
    let opened: CursorWords = door.ask(&DoorStep::Cursor);
    let _: CursorWords = door.ask(&DoorStep::ClickBlank { in_sidebar: true });
    door.press(&["ArrowDown"]);
    let in_sidebar: CursorWords = door.ask(&DoorStep::Cursor);
    assert_eq!(in_sidebar.text, opened.text, "the keys went to the sidebar");
    let _: CursorWords = door.ask(&DoorStep::ClickBlank { in_sidebar: false });
    door.press(&["ArrowDown"]);
    let on_page: CursorWords = door.ask(&DoorStep::Cursor);
    assert_ne!(on_page.text, opened.text, "the keys came back to the page");
}

#[test]
fn a_click_on_another_tab_shows_it_and_the_tab_box_keeps_its_size() {
    let mut door = on_tracks_page();
    let before: FieldBoxes = door.ask(&DoorStep::Boxes);
    let after: FieldBoxes = door.ask(&DoorStep::Click { text: "Musician".into() });
    assert!(after.fields.contains_key("Loudness"), "{after:?}");
    assert!(before.tab_box.is_some());
    assert_eq!(before.tab_box, after.tab_box);
}

#[test]
fn a_drag_along_a_gauge_sets_its_value_to_the_place_dragged_to() {
    let mut door = on_tracks_page();
    let _: FieldBoxes = door.ask(&DoorStep::Click { text: "Musician".into() });
    let step = DoorStep::Drag { label: "Loudness".into(), to: DRAGGED_TO, moves: DRAG_MOVES };
    let dragged: DraggedValue = door.ask(&step);
    assert_eq!(dragged.value.as_deref(), Some(DRAGGED_VALUE));
}

#[test]
fn stepping_a_gauge_through_its_range_moves_no_field() {
    let mut door = on_tracks_page();
    let _: FieldBoxes = door.ask(&DoorStep::Click { text: "Musician".into() });
    let before: FieldBoxes = door.ask(&DoorStep::Click { text: "Loudness".into() });
    door.press(&["]"; STEPS_PAST_THE_END]);
    let stepped: FieldBoxes = door.ask(&DoorStep::Boxes);
    assert_eq!(before, stepped);
}

#[test]
#[ignore = "opens the real window, whose frames it times: run by make -f Makefile.dev test-window"]
fn a_key_pressed_while_the_page_slides_in_acts_at_once() {
    let mut door = PageDoor::in_window();
    door.press(&["ArrowUp", "ArrowRight"]);
    let keys = ["Enter", "ArrowDown", "ArrowDown"];
    let timed = door.press(&keys);
    assert_eq!(timed.unchanged, 0, "{timed}");
    assert_eq!(usize::try_from(timed.painted_first).ok(), Some(keys.len()), "{timed}");
    let cursor: CursorWords = door.ask(&DoorStep::Cursor);
    assert_eq!(cursor.text.as_deref(), Some("Kind"));
}

/// A scroll arrow of the glass clicked: whether an area the arrows scroll holds more than it shows, whether an arrow
/// shows, the lines its area moved and how far the glass itself scrolled.
#[derive(Deserialize, Debug)]
struct ArrowScroll {
    overflows: bool,
    is_shown: bool,
    rows: u32,
    glass: f64,
}

/// The tracker's marks of an open and a closed draw section before its title, as the page draws them.
const OPEN_SECTION: &str = "- ";
const CLOSED_SECTION: &str = "+ ";

#[test]
fn every_draw_section_opens_and_closes_on_a_click_and_on_space_and_enter_showing_its_lines() {
    let page = PageFile::read(DRAWS_PAGE).expect("the draws' page is made");
    let sections = page.tabs.first().map(|tab| tab.sections.clone()).unwrap_or_default();
    assert!(!sections.is_empty(), "the Draws page has sections");
    let mut door = PageDoor::headless_on(Some(SampleStart::Page(DRAWS_PAGE.into())));
    let mut problems = Vec::new();
    for section in sections {
        let title = &section.title;
        let first_line =
            section.grid.lines.iter().map(|line| line.trim()).find(|line| !line.is_empty());
        let first_line = first_line.unwrap_or_default().to_string();
        let mut expect = |door: &mut PageDoor, moment: &str, mark: &str| {
            let shown: Shown = door.ask(&DoorStep::Shown);
            if !shown.text.contains(&format!("{mark}{title}")) {
                problems.push(format!("{title} after {moment} is not marked {mark:?}"));
            }
            if mark == OPEN_SECTION && !shown.text.contains(&first_line) {
                problems.push(format!("{title} after {moment} does not show {first_line:?}"));
            }
            if !shown.is_cursor_seen {
                problems
                    .push(format!("after {moment}, the cursor on {title} lies outside the glass"));
            }
        };
        if !section.is_open {
            let _: FieldBoxes =
                door.ask(&DoorStep::Click { text: format!("{CLOSED_SECTION}{title}") });
            expect(&mut door, "a click", OPEN_SECTION);
        }
        door.press(&[" "]);
        expect(&mut door, "Space", CLOSED_SECTION);
        door.press(&["Enter"]);
        expect(&mut door, "ENTER", OPEN_SECTION);
        let _: FieldBoxes = door.ask(&DoorStep::Click { text: format!("{OPEN_SECTION}{title}") });
        expect(&mut door, "a click on the open one", CLOSED_SECTION);
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn the_tab_boxs_text_arrows_show_only_where_it_is_taller_than_the_glass_and_scroll_it_a_line() {
    let mut door = PageDoor::headless_on(Some(SampleStart::Page(SAMPLE_TRACK_PAGE.into())));
    let fits: ArrowScroll = door.ask(&DoorStep::ScrollArrow { down: true, count: 1 });
    assert!(!fits.overflows && !fits.is_shown, "{fits:?}");
    let _: String = door.ask(&DoorStep::Height { height: SHORT_PAGE });
    let scrolled: ArrowScroll = door.ask(&DoorStep::ScrollArrow { down: true, count: 1 });
    assert!(scrolled.overflows && scrolled.is_shown, "{scrolled:?}");
    assert_eq!(scrolled.rows, 1, "{scrolled:?}");
    assert!(scrolled.glass.abs() < f64::EPSILON, "the glass itself never scrolls: {scrolled:?}");
}
