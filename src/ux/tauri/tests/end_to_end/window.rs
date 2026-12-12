// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window as a whole, walked over every sample its command line opens, on the headless page: it shows its
//! regions, the key legend among them, each in the same place on every page; the legend shows the page's own keys,
//! whole, on two lines at most in columns; the top bar's clock stands farthest right, Preview pattern shows only where
//! it applies and nothing else in the bar moves; the layout rules hold, each page's picture saved for a person to look
//! at; every tab shows its icon. Measured only when asked, in the real window: a key's answer is painted inside the
//! budget.

use std::fs;

use llamatron_ux::actions::{standing, ActionId, ActionStanding};
use llamatron_ux::description::legend::KeyLegend;
use llamatron_ux::sample_pages::page_sample::PageFile;
use llamatron_ux::sample_pages::sample_start::SampleStart;
use llamatron_ux::testing::constants::SAMPLE_TRACK_PAGE;
use llamatron_ux::window::UxWindow;
use serde::Deserialize;

use crate::constants::{CLOCK, PICTURES, PICTURE_EXTENSION};
use crate::{from_crate, DoorStep, PageBox, PageDoor, PressTimes};

/// The presses a measurement walks, and the share of them whose change must show on the first frame after the key.
const PRESSES: u32 = 200;
const SHARE_PAINTED_FIRST: f64 = 0.95;
/// The most llamatron's own work for a key may take, from the key to its description applied, in 95 of 100 presses
/// (answer 1058), in milliseconds.
const OWN_WORK_MOST: f64 = 8.0;

/// The regions' boxes and the glass the person sees, none where one is not on the page.
#[derive(Deserialize, Debug, PartialEq)]
struct RegionBoxes {
    top_bar: Option<PageBox>,
    sidebar: Option<PageBox>,
    page: Option<PageBox>,
    stripe: Option<PageBox>,
    info_bar: Option<PageBox>,
    legend: Option<PageBox>,
    glass: Option<PageBox>,
}

/// Every sample the window opens on that is a page of the program; the stress table is the speed test's alone and
/// is made to run past the glass.
fn pages() -> impl Iterator<Item = SampleStart> {
    SampleStart::all().filter(|sample| *sample != SampleStart::StressTable)
}

/// Each page opened in turn on the headless page, with what a check of it found wrong.
fn walk_pages(check: impl Fn(&mut PageDoor, &SampleStart) -> Vec<String>) -> Vec<String> {
    let problems = pages().flat_map(|sample| {
        let mut door = PageDoor::headless_on(Some(sample.clone()));
        check(&mut door, &sample)
            .into_iter()
            .map(move |problem| format!("{}: {problem}", sample.name()))
    });
    problems.collect()
}

#[test]
fn every_page_shows_the_regions_and_the_glass_in_the_same_places() {
    let mut boxes = pages().map(|sample| {
        let regions: RegionBoxes =
            PageDoor::headless_on(Some(sample.clone())).ask(&DoorStep::Regions);
        (sample.name().to_string(), regions)
    });
    let (first, shown) = boxes.next().expect("there are samples");
    let regions = [
        shown.top_bar,
        shown.sidebar,
        shown.page,
        shown.stripe,
        shown.info_bar,
        shown.legend,
        shown.glass,
    ];
    let is_each_shown = regions.iter().all(|region| region.is_some_and(|box_| box_.width > 0.0));
    assert!(is_each_shown, "{first}: {shown:?}");
    for (sample, other) in boxes {
        assert_eq!(other, shown, "{sample} beside {first}");
    }
}

#[test]
fn every_page_keeps_the_layout_rules() {
    let pictures = from_crate(PICTURES);
    fs::create_dir_all(&pictures).expect("the pictures' folder is made");
    let broken = walk_pages(|door, sample| {
        let broken = door.ask(&DoorStep::Layout);
        let path = pictures.join(sample.name()).with_extension(PICTURE_EXTENSION);
        let _: String = door.ask(&DoorStep::Picture { path });
        broken
    });
    assert!(broken.is_empty(), "{broken:#?}");
}

/// The key legend at the glass's foot: the titles of the keys shown, the left edges of each line's cells, and the
/// keys cut.
#[derive(Deserialize, Debug)]
struct ShownLegend {
    titles: Vec<String>,
    lines: Vec<Vec<f64>>,
    cut: Vec<String>,
}

/// The most lines the legend shows (the user, 2026-12-11).
const LEGEND_LINES: usize = 2;

/// The legend's place, the same on every page, is held with the regions'.
#[test]
fn every_page_shows_its_own_keys_whole_in_the_legend_on_two_lines_at_most_their_cells_in_columns() {
    let broken = walk_pages(|door, sample| {
        let shown: ShownLegend = door.ask(&DoorStep::Legend);
        let window = UxWindow::on_sample(Some(sample.clone()));
        let titles: Vec<String> =
            KeyLegend::of(&window).keys.into_iter().map(|key| key.title).collect();
        let mut problems: Vec<String> =
            shown.cut.iter().map(|title| format!("{title} is cut")).collect();
        let is_first_ones = titles.starts_with(&shown.titles);
        if !is_first_ones || (shown.titles.is_empty() && !titles.is_empty()) {
            problems.push(format!("the legend shows {:?} of {titles:?}", shown.titles));
        }
        if shown.lines.len() > LEGEND_LINES {
            problems.push(format!("the legend shows {} lines", shown.lines.len()));
        }
        let first_line = shown.lines.first().cloned().unwrap_or_default();
        let in_columns = shown.lines.iter().all(|line| first_line.starts_with(line));
        if !in_columns {
            problems.push(format!("the legend's cells stand out of columns: {:?}", shown.lines));
        }
        problems
    });
    assert!(broken.is_empty(), "{broken:#?}");
}

/// One thing of the top bar, by its name (a button's action, or what it is), and its box.
#[derive(Deserialize, Debug, PartialEq)]
struct TopBarThing {
    name: String,
    #[serde(rename = "box")]
    box_: PageBox,
}

/// The things whose place may change from page to page: Preview pattern, shown only where a pattern can be
/// previewed, and Play or Listen, whose word differs; the right edge of Play or Listen stands still.
const MOVABLE: [&str; 3] = ["PreviewPattern", "Play", "Listen"];

/// The top bar's things, each its box by its name.
fn top_bar(door: &mut PageDoor) -> Vec<TopBarThing> {
    door.ask(&DoorStep::TopBar)
}

/// What is wrong with a top bar beside the first page's: Preview pattern shown where it cannot apply or missing where
/// it can, the clock not farthest right, and anything else moved.
fn top_bar_problems(
    things: &[TopBarThing],
    first: &[TopBarThing],
    preview: ActionStanding,
) -> Vec<String> {
    let mut problems = Vec::new();
    let is_shown = things.iter().any(|thing| thing.name == MOVABLE[0]);
    if is_shown != (preview != ActionStanding::Absent) {
        problems.push(format!("Preview pattern shown is {is_shown} where it stands {preview:?}"));
    }
    if things.last().map(|thing| thing.name.as_str()) != Some(CLOCK) {
        problems.push(format!("the clock is not farthest right: {things:?}"));
    }
    let right = |thing: &TopBarThing| thing.box_.left + thing.box_.width;
    for thing in things {
        let same = first.iter().find(|other| other.name == thing.name);
        let is_play = thing.name == "Play" || thing.name == "Listen";
        let play_right =
            first.iter().find(|other| other.name == "Play" || other.name == "Listen").map(right);
        let moved = if is_play {
            play_right.is_some_and(|edge| (edge - right(thing)).abs() > f64::EPSILON)
        } else {
            !MOVABLE.contains(&thing.name.as_str())
                && same.is_some_and(|other| other.box_ != thing.box_)
        };
        if moved {
            problems.push(format!("{} moved", thing.name));
        }
    }
    problems
}

#[test]
fn the_top_bars_clock_stands_farthest_right_preview_pattern_shows_only_where_it_applies_and_nothing_else_moves(
) {
    let first = top_bar(&mut PageDoor::headless());
    let mut broken = walk_pages(|door, sample| {
        let window = UxWindow::on_sample(Some(sample.clone()));
        top_bar_problems(&top_bar(door), &first, standing(&window, ActionId::PreviewPattern))
    });
    let mut door = PageDoor::headless_on(Some(SampleStart::Page(SAMPLE_TRACK_PAGE.into())));
    let page = PageFile::read(SAMPLE_TRACK_PAGE).expect("the track's page is made");
    let side = page.tabs.first().and_then(|tab| tab.sides.get(1)).expect("a track has two sides");
    let _: serde_json::Value = door.ask(&DoorStep::Click { text: side.title.clone() });
    broken.extend(top_bar_problems(&top_bar(&mut door), &first, ActionStanding::Applies));
    assert!(broken.is_empty(), "{broken:#?}");
}

#[test]
fn every_tab_shows_its_icon_before_its_name() {
    let broken = walk_pages(|door, _| door.ask(&DoorStep::TabsWithoutIcon));
    assert!(broken.is_empty(), "tabs without an icon: {broken:#?}");
}

#[test]
fn every_button_and_icon_outside_the_glass_says_what_it_does_under_the_pointer_and_shows_its_word()
{
    let broken = walk_pages(|door, _| door.ask(&DoorStep::Untitled));
    assert!(broken.is_empty(), "silent under the pointer: {broken:#?}");
}

/// Presses timed against the budget: the whole on the first frame in 95 of 100, llamatron's own work under 8 ms.
fn assert_inside_the_budget(timed: &PressTimes) {
    println!("{timed}");
    assert_eq!(timed.unchanged, 0, "every key changed what is shown");
    let least_painted_first = SHARE_PAINTED_FIRST * f64::from(PRESSES);
    assert!(f64::from(timed.painted_first) >= least_painted_first, "{timed}");
    assert!(timed.own_work.p95 < OWN_WORK_MOST, "{timed}");
}

#[test]
#[ignore = "opens the real window: a measurement, run only when asked by make -f Makefile.dev measure-window"]
fn a_key_reaches_rust_and_its_answer_is_painted_inside_the_budget() {
    let mut door = PageDoor::in_window();
    door.press(&["ArrowRight"]);
    let keys = vec!["Enter".into(), "Escape".into()];
    assert_inside_the_budget(&door.ask(&DoorStep::Press { keys, count: PRESSES }));
}

#[test]
#[ignore = "opens the real window: a measurement, run only when asked by make -f Makefile.dev measure-window"]
fn one_key_on_the_stress_table_repaints_every_cell_inside_the_budget() {
    let mut door = PageDoor::in_window_on(&SampleStart::StressTable);
    let keys = vec!["ArrowDown".into()];
    assert_inside_the_budget(&door.ask(&DoorStep::Press { keys, count: PRESSES }));
}
