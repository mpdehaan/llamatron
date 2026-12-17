// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page and a dialog's row of tabs in the window's least size and a narrow one, through the real page: the
//! pattern's page keeps layout rule 3 (nothing runs past what holds it, such as a field of the header over its roll);
//! Munge, opened by M on it, stepped by Right to its last tab and by Left back to its first, keeps layout rule 24 at
//! every tab (its More marks seen at each end with tabs past it, no tab cut at either end), each tab's picture recorded.

use llamatron_model::objects::pattern::munge_table::MungeTab;

use crate::constants::{LEAST_WINDOW, LEFT, MUNGE_KEY, NARROW_WIDTH, RIGHT};
use crate::tour::UiTour;
use crate::UiDoorStep;

/// ESC, by the web engine's name.
const ESCAPE_KEY: &str = "Escape";
/// The widths walked: the least, and a narrow window's, where Munge's tabs do not all fit.
const WIDTHS: [u32; 2] = [LEAST_WINDOW.0, NARROW_WIDTH];
/// The layout rule that holds a row of tabs' ends, and the one that holds that nothing runs past what holds it.
const TAB_ROW_RULE: &str = "24:";
pub(crate) const NOTHING_RUNS_PAST_RULE: &str = "3:";
/// The regions whose problems are told after their name, as "sidebar: 3: …".
const NAMED_REGIONS: [&str; 2] = ["sidebar: ", "top bar: "];

/// The problems a stop's layout rule of a number finds, in every region.
pub(crate) fn problems_of_rule(tour: &mut UiTour, rule: &str) -> Vec<String> {
    let report: crate::window::UiStopReport = tour.ask(&UiDoorStep::Stop);
    let rule_of = |each: &str| -> bool {
        let told = NAMED_REGIONS.iter().find_map(|region| each.strip_prefix(region));
        told.unwrap_or(each).starts_with(rule)
    };
    report.layout_problems().iter().filter(|each| rule_of(each)).cloned().collect()
}

/// Munge's row of tabs at one tab, in a window of one width: rule 24's problems told, the picture recorded under the
/// width and the tab.
fn hold_the_ends(tour: &mut UiTour, width: u32, at: usize) {
    let broken = problems_of_rule(tour, TAB_ROW_RULE);
    tour.expect(broken.is_empty(), format!("Munge's tab {at}, {width} wide: {broken:?}"));
    tour.picture_named(&format!("Munge {width} wide tab {at}"));
}

/// On a pattern's page, in the window's least size and in a narrow window: the page holding rule 3, where its header's
/// columns do not all fit; then Munge opened, where its tabs do not all fit, stepped right to its last tab and left back
/// to its first, its row of tabs holding rule 24 at each; ESC closes it, and the window comes back to its least size.
pub(crate) fn a_patterns_page_and_munges_tabs_show_whole_in_a_narrow_window(tour: &mut UiTour) {
    let (_, height) = LEAST_WINDOW;
    for width in WIDTHS {
        let _: String = tour.ask(&UiDoorStep::Size { width, height });
        let running_past = problems_of_rule(tour, NOTHING_RUNS_PAST_RULE);
        tour.expect(
            running_past.is_empty(),
            format!("a pattern's page, {width} wide: {running_past:?}"),
        );
        tour.press(&[MUNGE_KEY]);
        let last = MungeTab::ALL.len() - 1;
        hold_the_ends(tour, width, 0);
        for at in 1..=last {
            tour.press(&[RIGHT]);
            hold_the_ends(tour, width, at);
        }
        for at in (0..last).rev() {
            tour.press(&[LEFT]);
            hold_the_ends(tour, width, at);
        }
        tour.press(&[ESCAPE_KEY]);
    }
    let (width, height) = LEAST_WINDOW;
    let _: String = tour.ask(&UiDoorStep::Size { width, height });
}
