// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window as a whole, held at every stop of the tour: it shows its regions, the key legend among them, each in the
//! same place as on Arrange; the legend shows the page's own keys, whole, in columns on no more lines than the window
//! gives it;
//! the top bar reads in its order from its left, its clock stands farthest right, Preview pattern shows only where it
//! applies and nothing else in the bar moves;
//! the layout rules hold; one thing at most shows the keys' cursor, and nothing but a text box holds the web engine's
//! focus; every tab shows its icon; every button and icon outside the glass says what it does under the
//! pointer; a details page covers the page area whole with its stripe, its back arrow and the caption naming what it
//! edits first on the glass, and Arrange stands whole in place. Measured only when asked, in the real window: a key's
//! answer is painted inside the budget.

use llamatron_ux::actions::bars::{UiBarGroups, TOP_BAR, TOP_BAR_ORDER};
use llamatron_ux::actions::UiActionStanding;
use llamatron_ux::captured_pages::capture_start::UiCaptureStart;
use serde::Deserialize;

use crate::constants::{CLOCK, NAMES};
use crate::{UiDoorStep, UiPageBox, UiPageDoor, UiPressTimes};

/// The presses a measurement walks, and the share of them whose change must show on the first frame after the key.
const PRESSES: u32 = 200;
/// How far apart, in the page's pixels, two edges may stand and be one edge: below a device pixel's rounding.
const EDGE_GRAIN: f64 = 0.5;
const SHARE_PAINTED_FIRST: f64 = 0.95;
/// The most llamatron's own work for a key may take, from the key to its description applied, in 95 of 100 presses
/// (answer 1058), in milliseconds.
const OWN_WORK_MOST: f64 = 8.0;
/// The things whose place may change from stop to stop: Preview pattern, shown only where a pattern can be
/// previewed, and Play or Listen, whose word differs; the right edge of Play or Listen stands still.
const MOVABLE: [&str; 3] = ["PreviewPattern", "Play", "Listen"];

/// Everything one stop of the tour reads at once: the regions' boxes, the layout rules broken, the key legend, the top
/// bar, the tabs drawn without an icon, the buttons silent under the pointer, how the page area is covered, what the
/// glass shows, the titles of its sides and tabs, everything that shows the keys' cursor, and what holds the web
/// engine's focus other than the page or a text box.
#[derive(Deserialize, Debug)]
pub(crate) struct UiStopReport {
    cursors: Vec<String>,
    focused: Option<String>,
    regions: UiRegionBoxes,
    layout: Vec<String>,
    legend: UiShownLegend,
    top_bar: Vec<UiTopBarThing>,
    tabs_without_icon: Vec<String>,
    untitled: Vec<String>,
    pub(crate) covering: UiCovering,
    pub(crate) shown: UiShown,
    pub(crate) sides: Vec<String>,
    pub(crate) tabs: Vec<String>,
}

/// The regions' boxes and the glass the person sees, none where one is not on the page.
#[derive(Deserialize, Debug, PartialEq, Clone)]
struct UiRegionBoxes {
    top_bar: Option<UiPageBox>,
    sidebar: Option<UiPageBox>,
    page: Option<UiPageBox>,
    stripe: Option<UiPageBox>,
    glass_stack: Option<UiPageBox>,
    info_bar: Option<UiPageBox>,
    legend: Option<UiPageBox>,
    glass: Option<UiPageBox>,
}

impl UiRegionBoxes {
    /// The regions as they must stand at every stop: the legend by its foot alone, since a pattern's page gives it
    /// more lines, upward over the glass; and the stripe left out, since it takes whatever room the top bar's buttons
    /// leave, which differ from page to page.
    fn standing(&self) -> UiRegionBoxes {
        let foot = |legend: UiPageBox| UiPageBox {
            top: legend.top + legend.height,
            height: 0.0,
            ..legend
        };
        UiRegionBoxes { legend: self.legend.map(foot), stripe: None, ..self.clone() }
    }

    /// What is wrong with the stripe in the top bar: missing, empty, or standing out of the bar.
    fn stripe_off_the_top_bar(&self) -> Option<String> {
        let (Some(stripe), Some(bar)) = (self.stripe, self.top_bar) else {
            return Some(format!("the stripe or the top bar is not shown: {self:?}"));
        };
        let is_in = stripe.width > 0.0
            && stripe.top >= bar.top - EDGE_GRAIN
            && stripe.top + stripe.height <= bar.top + bar.height + EDGE_GRAIN;
        (!is_in).then(|| format!("the stripe {stripe:?} does not stand in the top bar {bar:?}"))
    }
}

/// The key legend at the glass's foot: the titles of the keys shown, the left edges of each line's cells, and the
/// keys cut.
#[derive(Deserialize, Debug)]
struct UiShownLegend {
    titles: Vec<String>,
    lines: Vec<Vec<f64>>,
    cut: Vec<String>,
}

/// One thing of the top bar, by its name (a button's action, or what it is), and its box.
#[derive(Deserialize, Debug, PartialEq, Clone)]
struct UiTopBarThing {
    name: String,
    #[serde(rename = "box")]
    box_: UiPageBox,
}

/// How the page area is covered: the glass shown whole inside it, nothing scrolled, how many of Arrange's headers
/// and cells show, the stripe's color, the caption first on the glass, and the back arrow's words, empty where none
/// stands.
#[derive(Deserialize, Debug)]
pub(crate) struct UiCovering {
    is_inside: bool,
    scrolled: f64,
    arrange_shown: u32,
    stripe: String,
    pub(crate) caption: String,
    pub(crate) back: String,
}

/// Every word on the glass, the tab chosen, the name of the view the page is in, whether the cursor's row and the
/// first line it opens lie inside the tab box, and whether the view's switch stands clear above the tab box.
#[derive(Deserialize, Debug)]
pub(crate) struct UiShown {
    pub(crate) is_cursor_seen: bool,
    pub(crate) text: String,
    pub(crate) chosen: Option<String>,
    pub(crate) view: Option<String>,
    pub(crate) is_switch_clear: bool,
}

/// What every stop is held against: the regions and the top bar of the first stop, on Arrange.
pub(crate) struct UiBaseline {
    regions: UiRegionBoxes,
    top_bar: Vec<UiTopBarThing>,
}

/// What the window itself says a stop should show: the titles of the keys of its legend and its lines, and where
/// Preview pattern stands.
pub(crate) struct UiWindowFacts {
    pub(crate) legend: Vec<String>,
    pub(crate) legend_lines: u32,
    pub(crate) preview: UiActionStanding,
}

impl UiBaseline {
    /// The first stop as the baseline, with what is wrong with it: a region not shown.
    pub(crate) fn of(first: &UiStopReport) -> (UiBaseline, Vec<String>) {
        let regions = &first.regions;
        let each = [
            regions.top_bar,
            regions.sidebar,
            regions.page,
            regions.stripe,
            regions.info_bar,
            regions.legend,
            regions.glass,
        ];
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
pub(crate) fn stop_problems(
    report: &UiStopReport,
    baseline: &UiBaseline,
    facts: &UiWindowFacts,
) -> Vec<String> {
    let mut problems = report.layout.clone();
    if report.regions.standing() != baseline.regions.standing() {
        problems.push(format!("the regions moved: {:?}", report.regions));
    }
    if let Some(problem) = report.regions.stripe_off_the_top_bar() {
        problems.push(problem);
    }
    problems.extend(legend_problems(&report.legend, facts));
    problems.extend(top_bar_problems(&report.top_bar, &baseline.top_bar, facts.preview));
    problems
        .extend(report.tabs_without_icon.iter().map(|tab| format!("the tab {tab} has no icon")));
    problems
        .extend(report.untitled.iter().map(|thing| format!("{thing} is silent under the pointer")));
    problems.extend(covering_problems(&report.covering));
    problems.extend(report.focus_problems());
    problems
}

impl UiStopReport {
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

/// What is wrong with the legend: a key cut, keys other than the page's own first ones, more lines than the window
/// gives it, cells out of columns, and the page's own keys past its last line.
fn legend_problems(shown: &UiShownLegend, facts: &UiWindowFacts) -> Vec<String> {
    let titles = &facts.legend;
    let mut problems: Vec<String> =
        shown.cut.iter().map(|title| format!("{title} is cut")).collect();
    let is_first_ones = titles.starts_with(&shown.titles);
    if !is_first_ones || (shown.titles.is_empty() && !titles.is_empty()) {
        problems.push(format!("the legend shows {:?} of {titles:?}", shown.titles));
    }
    if shown.lines.len() > facts.legend_lines as usize {
        problems.push(format!("the legend shows {} lines", shown.lines.len()));
    }
    let first_line = shown.lines.first().cloned().unwrap_or_default();
    if !shown.lines.iter().all(|line| first_line.starts_with(line)) {
        problems.push(format!("the legend's cells stand out of columns: {:?}", shown.lines));
    }
    let past = titles.get(shown.titles.len()..).unwrap_or_default();
    if !past.is_empty() {
        problems.push(format!("the legend cannot show {past:?}"));
    }
    problems
}

/// What is wrong with a top bar beside Arrange's: from its left, not the program's name (the power button), the set's
/// file name, the song's button's two parts and the set's buttons in the order the top bar lists them; Preview pattern
/// shown where it
/// cannot apply or missing where it can; the clock not farthest right; and anything else moved (the set's file name by
/// its left edge, as it is cut at its right where the bar is crowded).
fn top_bar_problems(
    things: &[UiTopBarThing],
    first: &[UiTopBarThing],
    preview: UiActionStanding,
) -> Vec<String> {
    let mut problems = Vec::new();
    // The power button, the program's name, stands left of the set's file name; the rest of the order follows it.
    let mut leading_bars = TOP_BAR_ORDER.iter().take_while(|bar| **bar != TOP_BAR);
    let named = |bar: &UiBarGroups| -> Vec<String> {
        bar.iter().flat_map(|group| group.iter()).map(|id| format!("{id:?}")).collect()
    };
    let power = leading_bars.next().map(named).unwrap_or_default();
    let leading: Vec<String> =
        [power, vec![NAMES.to_string()], leading_bars.flat_map(named).collect()].concat();
    let shown: Vec<String> =
        things.iter().take(leading.len()).map(|thing| thing.name.clone()).collect();
    if shown != leading {
        problems.push(format!("the top bar's left reads {shown:?}, not {leading:?}"));
    }
    let is_shown = things.iter().any(|thing| thing.name == MOVABLE[0]);
    if is_shown != (preview != UiActionStanding::Absent) {
        problems.push(format!("Preview pattern shown is {is_shown} where it stands {preview:?}"));
    }
    if things.last().map(|thing| thing.name.as_str()) != Some(CLOCK) {
        problems.push(format!("the clock is not farthest right: {things:?}"));
    }
    let right = |thing: &UiTopBarThing| thing.box_.left + thing.box_.width;
    for thing in things {
        let same = first.iter().find(|other| other.name == thing.name);
        let is_play = thing.name == "Play" || thing.name == "Listen";
        let play_right =
            first.iter().find(|other| other.name == "Play" || other.name == "Listen").map(right);
        let moved = if is_play {
            play_right.is_some_and(|edge| (edge - right(thing)).abs() > f64::EPSILON)
        } else if thing.name == NAMES {
            same.is_some_and(|other| (other.box_.left - thing.box_.left).abs() > f64::EPSILON)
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

/// What is wrong with how the page area is covered: a details page not whole inside it, scrolled, showing part of
/// Arrange or missing its stripe, caption or back arrow; Arrange not whole in place.
fn covering_problems(covering: &UiCovering) -> Vec<String> {
    let is_scrolled = covering.scrolled.abs() > f64::EPSILON;
    let is_page = !covering.back.is_empty();
    let problems = [
        (!covering.is_inside, "the glass is not whole inside the page area"),
        (is_scrolled, "the page area or its glass is scrolled"),
        (is_page && covering.arrange_shown > 0, "part of Arrange shows on the page"),
        (is_page && covering.stripe.is_empty(), "the page shows no stripe"),
        (
            is_page && covering.caption.is_empty(),
            "the page's glass does not first name what it edits",
        ),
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
    door.press(&["ArrowRight"]);
    let keys = vec!["Enter".into(), "Escape".into()];
    assert_inside_the_budget(&door.ask(&UiDoorStep::Press { keys, count: PRESSES }));
}

#[test]
#[ignore = "opens the real window: a measurement, run only when asked by make -f Makefile.dev measure-window"]
fn one_key_on_the_stress_table_repaints_every_cell_inside_the_budget() {
    let mut door = UiPageDoor::in_window_on(&UiCaptureStart::StressTable);
    let keys = vec!["ArrowDown".into()];
    assert_inside_the_budget(&door.ask(&UiDoorStep::Press { keys, count: PRESSES }));
}
