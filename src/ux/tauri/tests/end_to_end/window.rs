// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window as a whole, walked over every sample its command line opens, on the headless page: it shows its
//! regions, the key legend among them, each in the same place on every page; the legend shows the keys that act there,
//! whole; the layout rules hold, each page's picture saved for a person to look at; every tab shows its icon. Measured only when asked, in the real window: a key's answer is painted inside the
//! budget.

use std::fs;

use llamatron_ux::description::legend::KeyLegend;
use llamatron_ux::sample_pages::sample_start::SampleStart;
use llamatron_ux::window::UxWindow;
use serde::Deserialize;

use crate::constants::{PICTURES, PICTURE_EXTENSION};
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

/// The key legend at the glass's foot: each key's title, and those not shown whole.
#[derive(Deserialize, Debug)]
struct ShownLegend {
    titles: Vec<String>,
    cut: Vec<String>,
}

/// The legend's place, the same on every page, is held with the regions'.
#[test]
fn every_page_shows_the_keys_that_act_there_whole_in_the_legend_at_the_glasss_foot() {
    let broken = walk_pages(|door, sample| {
        let shown: ShownLegend = door.ask(&DoorStep::Legend);
        let window = UxWindow::on_sample(Some(sample.clone()));
        let titles: Vec<String> =
            KeyLegend::of(&window).keys.into_iter().map(|key| key.title).collect();
        let mut problems: Vec<String> =
            shown.cut.iter().map(|title| format!("{title} is cut")).collect();
        if shown.titles != titles || titles.is_empty() {
            problems.push(format!("the legend shows {:?}, not {titles:?}", shown.titles));
        }
        problems
    });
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
