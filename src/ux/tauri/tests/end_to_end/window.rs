// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window as a whole: it opens showing its regions, and a key's answer is painted inside the budget.

use std::fmt;

use serde::Deserialize;

use crate::{DoorStep, WindowDoor};

/// The presses a measurement walks, and the share of them whose change must show on the first frame after the key.
const PRESSES: u32 = 200;
const SHARE_PAINTED_FIRST: f64 = 0.95;
/// The most llamatron's own work for a key may take, from the key to its description applied, in 95 of 100 presses
/// (answer 1058), in milliseconds.
const OWN_WORK_MOST: f64 = 8.0;

/// A region's box on the page, in the page's pixels.
#[derive(Deserialize, Debug)]
struct RegionBox {
    width: f64,
    height: f64,
}

impl RegionBox {
    fn is_shown(&self) -> bool {
        self.width > 0.0 && self.height > 0.0
    }
}

/// The four regions' boxes, none where the region is not on the page.
#[derive(Deserialize, Debug)]
struct RegionBoxes {
    top_bar: Option<RegionBox>,
    sidebar: Option<RegionBox>,
    page: Option<RegionBox>,
    info_bar: Option<RegionBox>,
}

/// The median, the 95th of 100 and the slowest of a run's times, in milliseconds.
#[derive(Deserialize)]
struct TimeSpread {
    median: f64,
    p95: f64,
    slowest: f64,
}

impl fmt::Display for TimeSpread {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "median {} ms, 95th {} ms, slowest {} ms", self.median, self.p95, self.slowest)
    }
}

/// A run of presses: llamatron's own work for each (the key to its description applied), the whole from the key to
/// the frame painted, how many showed their change on the first frame after the key, and how many changed nothing.
#[derive(Deserialize)]
struct PressTimes {
    count: u32,
    own_work: TimeSpread,
    whole: TimeSpread,
    painted_first: u32,
    unchanged: u32,
}

impl fmt::Display for PressTimes {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "{} presses; own work {}; key to frame painted {}; painted on the first frame {}; unchanged {}",
            self.count, self.own_work, self.whole, self.painted_first, self.unchanged
        )
    }
}

#[test]
fn the_window_opens_showing_its_four_regions() {
    let mut door = WindowDoor::open();
    let regions: RegionBoxes = door.ask(&DoorStep::Regions);
    let shown = [&regions.top_bar, &regions.sidebar, &regions.page, &regions.info_bar];
    let is_each_shown = shown.iter().all(|region| region.as_ref().is_some_and(RegionBox::is_shown));
    assert!(is_each_shown, "{regions:?}");
}

#[test]
fn a_key_reaches_rust_and_its_answer_is_painted_inside_the_budget() {
    let mut door = WindowDoor::open();
    let _: PressTimes = door.ask(&DoorStep::Press { keys: vec!["ArrowRight".into()], count: 1 });
    let keys = vec!["Enter".into(), "Escape".into()];
    let timed: PressTimes = door.ask(&DoorStep::Press { keys, count: PRESSES });
    println!("{timed}");
    assert_eq!(timed.unchanged, 0, "every key opened or closed the clip's page");
    let least_painted_first = SHARE_PAINTED_FIRST * f64::from(PRESSES);
    assert!(f64::from(timed.painted_first) >= least_painted_first, "{timed}");
    assert!(timed.own_work.p95 < OWN_WORK_MOST, "{timed}");
}
