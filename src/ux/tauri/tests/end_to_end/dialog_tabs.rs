// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page and a dialog's row of tabs in the window's least size, through the real page: the pattern's page
//! follows layout rule 3 (nothing runs past what contains it, such as a field of the header over its roll); Manipulate,
//! opened by M on it, stepped by Right to its last tab and by Left back to its first, follows layout rule 24 at every
//! tab (its More marks seen at each end with tabs past it, no tab cut at either end).

use llamatron_model::objects::pattern::manipulation_table::ManipulationTab;

use crate::clip_page::every_box_shows_whole_under_the_notes;
use crate::constants::{LEFT, MANIPULATE_KEY, RIGHT};
use crate::least_window;
use crate::tour::UiTour;

/// The page in what a fault says and in the names of the pictures.
const PATTERNS_PAGE: &str = "a pattern's page";
/// ESC, by the web engine's name.
const ESCAPE_KEY: &str = "Escape";
/// The layout rule that holds a row of tabs' ends, and the one that holds that nothing runs past what holds it.
const TAB_ROW_RULE: &str = "24:";
pub(crate) const NOTHING_RUNS_PAST_RULE: &str = "3:";
/// The layout rule that holds the cursor's row whole in the area that scrolls it.
const CURSORS_ROW_RULE: &str = "40:";
/// The regions whose problems are told after their name, as "sidebar: 3: …".
const NAMED_REGIONS: [&str; 2] = ["sidebar: ", "top bar: "];

/// The problems a stop's layout rule of a number finds, in every region.
pub(crate) fn problems_of_rule(tour: &mut UiTour, rule: &str) -> Vec<String> {
    let report = tour.read_stop();
    let rule_of = |each: &str| -> bool {
        let told = NAMED_REGIONS.iter().find_map(|region| each.strip_prefix(region));
        told.unwrap_or(each).starts_with(rule)
    };
    report.layout_problems().iter().filter(|each| rule_of(each)).cloned().collect()
}

/// The cursor's row shows whole, in the page, the list or the dropdown that scrolls it.
pub(crate) fn hold_the_cursors_row_whole(tour: &mut UiTour, place: &str) {
    let broken = problems_of_rule(tour, CURSORS_ROW_RULE);
    tour.expect(broken.is_empty(), format!("{place}: {broken:?}"));
}

/// Manipulate's row of tabs at one tab, in a window of one width: rule 24's problems told under the width and
/// the tab.
fn hold_the_ends(tour: &mut UiTour, width: u32, at: usize) {
    let broken = problems_of_rule(tour, TAB_ROW_RULE);
    tour.expect(broken.is_empty(), format!("Manipulate's tab {at}, {width} wide: {broken:?}"));
    tour.name_look(&format!("Manipulate {width} wide tab {at}"));
}

/// On a pattern's page, in the window's least size: the page following rule 3, where its fields need more lines than in a
/// wide window, and each box under its notes shown whole; then Manipulate opened, stepped right to its last tab and left back to its first, its row of tabs following
/// rule 24 at each; ESC closes it, and the window comes back to the pictures' size.
pub(crate) fn a_patterns_page_and_manipulates_tabs_show_whole_at_the_least_size(tour: &mut UiTour) {
    tour.at_least_size(a_patterns_page_and_manipulates_tabs_show_whole);
}

/// The pattern's page and Manipulate's tabs shown whole in the window as it is, the least size.
fn a_patterns_page_and_manipulates_tabs_show_whole(tour: &mut UiTour) {
    let (width, _) = least_window();
    let running_past = problems_of_rule(tour, NOTHING_RUNS_PAST_RULE);
    tour.expect(
        running_past.is_empty(),
        format!("{PATTERNS_PAGE}, {width} wide: {running_past:?}"),
    );
    every_box_shows_whole_under_the_notes(tour, PATTERNS_PAGE);
    tour.press(&[MANIPULATE_KEY]);
    let last = ManipulationTab::ALL.len() - 1;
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
