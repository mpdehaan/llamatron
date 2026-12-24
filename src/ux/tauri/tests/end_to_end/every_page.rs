// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every page a set has, opened by its address: each follows every rule of the window; and each look of a page, by its
//! kind, its tabs and its labels, once, has every place a cursor can be on at least a line of text high, reached by the
//! arrows, and given the cursor by a press in its middle on whatever the page shows there; and in the largest type no
//! chevron covers a page of any kind.

use std::collections::BTreeSet;

use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_ux::testing::live_pages::{added_generator_name, every_page_address, open_page};

use crate::constants::{LARGER_TYPE, NOTHING, SMALLER_TYPE, STEPS_TO_THE_LARGEST_TYPE};
use crate::dialog_tabs::problems_of_rule;
use crate::tour::{kind_of, UiTour};
use crate::window::UiStopReport;
use crate::UiDoorStep;

/// The layout rule that a chevron is clear of its row, by the start of its problems.
const CHEVRONS_IN_THE_MARGIN_RULE: &str = "25:";

/// What parts the words of a look.
const LOOK_JOIN: &str = "|";

/// A page opened by its address, the page shown answering a key that does nothing.
fn show(tour: &mut UiTour, address: &PageAddress) {
    let opened = address.clone();
    tour.door_window(move |window| open_page(window, &opened));
    tour.press(&[NOTHING]);
}

/// A page opened by its address, every rule of the window checked on it.
pub(crate) fn open(tour: &mut UiTour, address: &PageAddress) -> UiStopReport {
    show(tour, address);
    tour.stop_in_any_size()
}

/// The kind of thing a page shows, named; none for the pages other tours walk: Arrange, the stress table, and a
/// setting's own editor (`edits.rs`).
fn thing_shown(address: &PageAddress) -> Option<String> {
    match address {
        PageAddress::Arrange | PageAddress::StressTable | PageAddress::OwnEditor(_) => None,
        PageAddress::SetFile => Some("the set".to_string()),
        PageAddress::Scene { .. } => Some("a scene".to_string()),
        PageAddress::Clip { .. } => Some("a clip".to_string()),
        PageAddress::Pending(_) => Some("a new song".to_string()),
        PageAddress::Track { half, .. } => Some(format!("{half:?}")),
        PageAddress::Item { mode: SidebarMode::Generators, name } => Some(name.clone()),
        PageAddress::Item { mode, .. } => Some(format!("{mode:?}")),
    }
}

/// The kinds of thing a set's pages show, every sidebar mode's, every kind of generator's and a track's two halves
/// among them.
fn things() -> BTreeSet<String> {
    let mut things: BTreeSet<String> =
        ["the set", "a scene", "a clip", "a new song"].map(str::to_string).into();
    things.extend(TrackHalf::ALL.map(|half| format!("{half:?}")));
    let modes = SidebarMode::ALL.into_iter().filter(|mode| *mode != SidebarMode::Generators);
    things.extend(modes.map(|mode| format!("{mode:?}")));
    things.extend(GENERATOR_REGISTRY.iter().map(|entry| added_generator_name(entry.name)));
    things
}

/// Each page opened in turn, and each tab of each look of a page not met before.
pub(crate) fn every_page_takes_the_pointer_in_every_place(tour: &mut UiTour) {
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
        tour.reach_from_settings(&opened);
        check_places(tour);
        for title in &opened.tabs {
            click_tab(tour, address, title);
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

/// A tab of the page clicked, the page opened again where a place pressed before led away from it.
fn click_tab(tour: &mut UiTour, address: &PageAddress, title: &str) {
    if !tour.read_stop().tabs.iter().any(|tab| tab == title) {
        open(tour, address);
    }
    tour.click(title);
}

fn check_places(tour: &mut UiTour) {
    let problems: Vec<String> = tour.ask(&UiDoorStep::Places);
    for problem in problems {
        tour.fault(problem);
    }
}
