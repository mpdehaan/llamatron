// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every page a set has, opened by its address: each follows every rule of the window; and each look of a page, by its
//! kind, its tabs and its labels, once, has every place a cursor can be on at least a line of text high, with nothing
//! over its middle, where a person clicks; and in the largest type no chevron covers a page of any kind.

use std::collections::BTreeSet;

use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_ux::testing::live_pages::{
    every_page_address, is_on_glass, open_page, page_on_glass,
};

use crate::constants::{LARGER_TYPE, NOTHING, SMALLER_TYPE, STEPS_TO_THE_LARGEST_TYPE};
use crate::dialog_tabs::problems_of_rule;
use crate::tour::{kind_of, UiTour};
use crate::window::UiStopReport;
use crate::UiDoorStep;

/// The layout rule that a chevron is clear of its row, by the start of its problems.
const CHEVRONS_IN_THE_MARGIN_RULE: &str = "25:";

/// What parts the words of a look.
const LOOK_JOIN: &str = "|";

/// A page opened by its address, the page shown answering a key that does nothing; a window of settings once the page it
/// is over is shown, as a person opens it. That page is not shown again for the next window over it, which is most of
/// the time that a walk of every page takes.
fn show(tour: &mut UiTour, address: &PageAddress) {
    let page = address.on_glass();
    if !is_on_glass(address) && tour.door_window(|window| page_on_glass(window)) != page {
        show(tour, &page);
    }
    let opened = address.clone();
    tour.door_window(move |window| open_page(window, &opened));
    tour.press(&[NOTHING]);
}

/// A page opened by its address, every rule of the window checked on it.
pub(crate) fn open(tour: &mut UiTour, address: &PageAddress) -> UiStopReport {
    show(tour, address);
    tour.stop_in_any_size()
}

/// The kind of thing a page shows, named; none for the pages other tours walk: Arrange, the stress table, a setting's
/// own editor (`edits.rs`), and a chord's window (`chord_window.rs`).
fn thing_shown(address: &PageAddress) -> Option<String> {
    match address {
        PageAddress::Arrange
        | PageAddress::StressTable
        | PageAddress::OwnEditor(_)
        | PageAddress::Chord(_) => None,
        PageAddress::SetFile => Some("the set".to_string()),
        PageAddress::Global => Some("the global settings".to_string()),
        PageAddress::Scene { .. } => Some("a scene".to_string()),
        PageAddress::Clip { .. } => Some("a clip".to_string()),
        PageAddress::Track { .. } => Some("a track".to_string()),
        PageAddress::Item { mode, .. } => Some(format!("{mode:?}")),
        PageAddress::Window { .. } => Some("a window of settings".to_string()),
    }
}

/// The kinds of thing a set's pages show, every sidebar mode's among them.
fn things() -> BTreeSet<String> {
    let things = ["the set", "a scene", "a clip", "a track", "a window of settings"];
    let mut things: BTreeSet<String> = things.map(str::to_string).into();
    things.extend(SidebarMode::ALL.map(|mode| format!("{mode:?}")));
    things
}

/// Each page opened in turn, and each tab of each look of a page not met before.
pub(crate) fn every_place_of_every_page_is_seen_whole(tour: &mut UiTour) {
    let pages = every_page_address();
    let shown: BTreeSet<String> = pages.iter().filter_map(thing_shown).collect();
    let missing: Vec<String> = things().difference(&shown).cloned().collect();
    tour.expect(missing.is_empty(), format!("no page of the walk shows {missing:?}"));
    let mut looks = BTreeSet::new();
    for address in &pages {
        let opened = open(tour, address);
        tour.expect(!opened.covering.caption.is_empty(), format!("{address:?} opens no page"));
        if !looks.insert(look_of(&opened)) {
            continue;
        }
        check_places(tour);
        for title in &opened.tabs {
            tour.click(title);
            let tab = tour.stop_in_any_size();
            tour.expect(
                tab.shown.chosen.as_ref() == Some(title),
                format!("{title} is not chosen: {:?}", tab.shown.chosen),
            );
            if looks.insert(look_of(&tab)) {
                check_places(tour);
            }
        }
    }
}

/// Each tab of the first page that shows each kind of thing, in the window's least size with the glass's largest type:
/// every chevron is in the margin, clear of the boxes, lists and texts of its row.
pub(crate) fn no_chevron_is_over_a_page_in_the_largest_type(tour: &mut UiTour) {
    tour.press(&[LARGER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
    let mut met = BTreeSet::new();
    for address in every_page_address() {
        let Some(thing) = thing_shown(&address).filter(|thing| met.insert(thing.clone())) else {
            continue;
        };
        show(tour, &address);
        let tabs = tour.read_stop().tabs;
        check_chevrons(tour, &thing);
        for title in &tabs {
            tour.click(title);
            check_chevrons(tour, &format!("{thing} {title}"));
        }
    }
    tour.press(&[SMALLER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
}

fn check_chevrons(tour: &mut UiTour, place: &str) {
    let covering = problems_of_rule(tour, CHEVRONS_IN_THE_MARGIN_RULE);
    tour.expect(covering.is_empty(), format!("{place}: {covering:?}"));
}

/// A look of a page: its kind, its tabs, the one chosen, and its labels.
fn look_of(report: &UiStopReport) -> String {
    let chosen = report.shown.chosen.clone().unwrap_or_default();
    let words = [&[kind_of(&report.covering.caption), chosen], &report.tabs[..]].concat();
    [words, report.shown.labels.clone()].concat().join(LOOK_JOIN)
}

/// Each place of the page shown is a line of text high at least, with nothing over its middle.
fn check_places(tour: &mut UiTour) {
    let problems: Vec<String> = tour.ask(&UiDoorStep::Places);
    for problem in problems {
        tour.fault(problem);
    }
}
