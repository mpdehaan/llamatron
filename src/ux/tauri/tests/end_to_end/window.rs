// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window as a whole, checked at every stop of the tour: it shows its regions, the bars in the same place as on
//! Arrange and the page beside the sidebar; the top bar reads in its order from its left and nothing in it moves;
//! the layout rules are followed; one thing at most shows the keys' cursor, and nothing but a text box has the web
//! engine's focus; every tab shows its icon; every button and icon round the page says what it does under the
//! pointer; and a page covers the page area whole and is named, by its place on the line over it or by its tabs.
//! Measured only when asked, in the real window: a key's answer is painted inside the budget.

use std::collections::BTreeSet;

use llamatron_model::commands::bars::TOP_BAR_ORDER;
use llamatron_model::commands::command::Command;
use serde::Deserialize;

use crate::constants::{DOWN, NAMES, RIGHT};
use crate::{UiDoorStep, UiPageBox, UiPageDoor, UiPressTimes};

/// The presses a measurement walks, and the share of them whose change must show on the first frame after the key.
const PRESSES: u32 = 200;
/// How far apart, in the page's pixels, two edges may stand and be one edge: below a device pixel's rounding.
pub(crate) const EDGE_GRAIN: f64 = 0.5;
const SHARE_PAINTED_FIRST: f64 = 0.95;
/// The most llamatron's own work for a key may take, from the key to its description applied, in 95 of 100 presses
/// (answer 1058), in milliseconds.
const OWN_WORK_MOST: f64 = 8.0;

/// Everything one stop of the tour reads at once: the regions' boxes, the layout rules broken and those that looked at
/// nothing, the top bar, the tabs drawn without an icon, the buttons silent under the pointer, how the page area is
/// covered, what the glass shows, the titles of its tabs and of the tabs of the part its panel shows, everything that
/// shows the keys' cursor, and what holds the web engine's focus other than the page or a text box.
#[derive(Deserialize, Debug)]
pub(crate) struct UiStopReport {
    cursors: Vec<String>,
    focused: Option<String>,
    regions: UiRegionBoxes,
    layout: Vec<String>,
    idle_rules: BTreeSet<u32>,
    top_bar: Vec<UiTopBarThing>,
    tabs_without_icon: Vec<String>,
    untitled: Vec<String>,
    pub(crate) covering: UiCovering,
    pub(crate) shown: UiShown,
    pub(crate) tabs: Vec<String>,
    pub(crate) part_tabs: Vec<String>,
}

/// The regions' boxes and the glass the person sees, none where one is not on the page.
#[derive(Deserialize, Debug, PartialEq, Clone)]
struct UiRegionBoxes {
    top_bar: Option<UiPageBox>,
    context_bar: Option<UiPageBox>,
    sidebar: Option<UiPageBox>,
    glass_stack: Option<UiPageBox>,
    sidebar_list: Option<UiPageBox>,
    glass: Option<UiPageBox>,
}

impl UiRegionBoxes {
    /// The regions that are in one place whatever is shown: the two bars, and the page's top and right edges and its
    /// height, its left edge being the sidebar's right one, which its open list moves.
    fn fixed(&self) -> Vec<Option<UiPageBox>> {
        let from_the_right =
            |page: UiPageBox| UiPageBox { left: page.left + page.width, width: 0.0, ..page };
        vec![self.top_bar, self.context_bar, self.glass_stack.map(from_the_right)]
    }
}

/// One thing of the top bar, by its name (a button's action, or what it is), and its box.
#[derive(Deserialize, Debug, PartialEq, Clone)]
struct UiTopBarThing {
    name: String,
    #[serde(rename = "box")]
    box_: UiPageBox,
}

/// The top bar's things shown, from its left, and the glass's color.
#[derive(Deserialize, Debug)]
pub(crate) struct UiTopBarShown {
    things: Vec<UiTopBarThing>,
    pub(crate) glass: String,
}

impl UiTopBarShown {
    /// The actions' names of the buttons shown, from the bar's left.
    pub(crate) fn button_names(&self) -> Vec<String> {
        let names = self.things.iter().map(|thing| thing.name.clone());
        names.filter(|name| name != NAMES).collect()
    }
}

/// How the page area is covered: the glass shown whole inside it, nothing scrolled, how many of Arrange's headers
/// and cells show, whether Arrange is the page shown, what the page shown is, empty on Arrange, and the names of the
/// things on the line over the page.
#[derive(Deserialize, Debug)]
pub(crate) struct UiCovering {
    is_inside: bool,
    scrolled: f64,
    arrange_shown: u32,
    pub(crate) is_on_arrange: bool,
    pub(crate) caption: String,
    pub(crate) on_line: Vec<String>,
}

/// Every word on the glass, the tab chosen, the labels of its fields and table rows, and whether the
/// cursor's row and the first line it opens lie inside the tab box.
#[derive(Deserialize, Debug)]
pub(crate) struct UiShown {
    pub(crate) is_cursor_seen: bool,
    pub(crate) text: String,
    pub(crate) chosen: Option<String>,
    pub(crate) labels: Vec<String>,
}

/// What every stop is held against: the regions and the top bar of the first stop, on Arrange.
pub(crate) struct UiBaseline {
    regions: UiRegionBoxes,
    top_bar: Vec<UiTopBarThing>,
}

impl UiBaseline {
    /// The first stop as the baseline, with what is wrong with it: a region not shown.
    pub(crate) fn of(first: &UiStopReport) -> (UiBaseline, Vec<String>) {
        let regions = &first.regions;
        let each = [regions.top_bar, regions.context_bar, regions.glass];
        let is_each_shown = each.iter().all(|region| region.is_some_and(|box_| box_.width > 0.0));
        let problems = if is_each_shown {
            Vec::new()
        } else {
            vec![format!("a region is not shown: {regions:?}")]
        };
        (UiBaseline { regions: regions.clone(), top_bar: first.top_bar.clone() }, problems)
    }
}

/// What is wrong at a stop, by every rule of the window as a whole.
pub(crate) fn stop_problems(report: &UiStopReport, baseline: &UiBaseline) -> Vec<String> {
    let mut problems = report.layout.clone();
    if report.regions.fixed() != baseline.regions.fixed() {
        problems.push(format!("the regions moved: {:?}", report.regions));
    }
    problems.extend(top_bar_problems(&report.top_bar, &baseline.top_bar));
    problems
        .extend(report.tabs_without_icon.iter().map(|tab| format!("the tab {tab} has no icon")));
    problems
        .extend(report.untitled.iter().map(|thing| format!("{thing} is silent under the pointer")));
    problems.extend(covering_problems(&report.covering));
    problems.extend(report.focus_problems());
    problems
}

impl UiStopReport {
    /// Whether the page shown names a thing: its caption, or else what its glass shows, holds the name.
    pub(crate) fn names(&self, name: &str) -> bool {
        self.covering.caption.contains(name) || self.shown.text.contains(name)
    }

    /// The layout rules broken at the stop.
    pub(crate) fn layout_problems(&self) -> &[String] {
        &self.layout
    }

    /// The numbers of the layout rules that looked at nothing at the stop.
    pub(crate) fn idle_rules(&self) -> &BTreeSet<u32> {
        &self.idle_rules
    }

    /// What is wrong with where the keys are shown: more than one thing under the keys' cursor, or anything but a text
    /// box holding the web engine's focus, which would take a key from llamatron.
    pub(crate) fn focus_problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.cursors.len() > 1 {
            problems
                .push(format!("more than one thing shows the keys' cursor: {:?}", self.cursors));
        }
        if let Some(element) = &self.focused {
            problems.push(format!("{element} holds the web engine's focus"));
        }
        problems
    }
}

/// What is wrong with a top bar beside the first stop's: its buttons not in the order the model lists them, the set's
/// file name before Save, and anything moved.
fn top_bar_problems(things: &[UiTopBarThing], first: &[UiTopBarThing]) -> Vec<String> {
    let buttons = TOP_BAR_ORDER.iter().flat_map(|bar| bar.commands());
    let named = |id: Command| {
        let set_name = (id == Command::Save).then(|| NAMES.to_string());
        set_name.into_iter().chain([format!("{id:?}")])
    };
    let order: Vec<String> = buttons.flat_map(named).collect();
    let shown: Vec<String> = things.iter().map(|thing| thing.name.clone()).collect();
    let is_in_order = shown == order;
    let misread = (!is_in_order).then(|| format!("the top bar reads {shown:?}, not {order:?}"));
    let is_moved = |thing: &&UiTopBarThing| {
        let same = first.iter().find(|other| other.name == thing.name);
        same.is_some_and(|other| other.box_ != thing.box_)
    };
    let moved = things.iter().filter(is_moved).map(|thing| format!("{} moved", thing.name));
    misread.into_iter().chain(moved).collect()
}

/// What is wrong with how the page area is covered: a page not whole inside it, scrolled, showing part of Arrange or
/// not named.
fn covering_problems(covering: &UiCovering) -> Vec<String> {
    let is_scrolled = covering.scrolled.abs() > f64::EPSILON;
    let is_page = !covering.is_on_arrange;
    let problems = [
        (!covering.is_inside, "the glass is not whole inside the page area"),
        (is_scrolled, "the page area or its glass is scrolled"),
        (is_page && covering.arrange_shown > 0, "part of Arrange shows on the page"),
        (is_page && covering.caption.is_empty(), "nothing says what the page is"),
    ];
    let found = problems.into_iter().filter(|(is_wrong, _)| *is_wrong);
    found.map(|(_, problem)| format!("{problem}: {covering:?}")).collect()
}

/// Presses timed against the budget: the whole on the first frame in 95 of 100, llamatron's own work under 8 ms.
fn assert_inside_the_budget(timed: &UiPressTimes) {
    println!("{timed}");
    assert_eq!(timed.unchanged, 0, "every key changed what is shown");
    let least_painted_first = SHARE_PAINTED_FIRST * f64::from(PRESSES);
    assert!(f64::from(timed.painted_first) >= least_painted_first, "{timed}");
    assert!(timed.own_work.p95 < OWN_WORK_MOST, "{timed}");
}

#[test]
#[ignore = "opens the real window: a measurement, run only when asked by make -f Makefile.dev measure-window"]
fn a_key_reaches_rust_and_its_answer_is_painted_inside_the_budget() {
    let mut door = UiPageDoor::in_window();
    door.press(&[RIGHT]);
    let keys = vec!["Enter".into(), "Escape".into()];
    assert_inside_the_budget(&door.ask(&UiDoorStep::Press { keys, count: PRESSES }));
}

#[test]
#[ignore = "opens the real window: a measurement, run only when asked by make -f Makefile.dev measure-window"]
fn one_key_on_the_stress_table_repaints_every_cell_inside_the_budget() {
    let mut door = UiPageDoor::in_window_on_stress_table();
    let keys = vec![DOWN.into()];
    assert_inside_the_budget(&door.ask(&UiDoorStep::Press { keys, count: PRESSES }));
}
