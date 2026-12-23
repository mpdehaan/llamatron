// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every page a set has, opened by its address: each follows every rule of the window; and each look of a page, by its
//! kind, its tabs and its labels, once, has every place a cursor can be on at least a line of text high, reached by the
//! arrows, and given the cursor by a press in its middle on whatever the page shows there.

use std::collections::BTreeSet;

use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_ux::testing::live_pages::{added_generator_name, every_page_address, open_page};

use crate::constants::NOTHING;
use crate::tour::{kind_of, UiTour};
use crate::window::UiStopReport;
use crate::UiDoorStep;

/// What parts the words of a look.
const LOOK_JOIN: &str = "|";

/// A page opened by its address, the page shown answering a key that does nothing.
pub(crate) fn open(tour: &mut UiTour, address: &PageAddress) -> UiStopReport {
    let opened = address.clone();
    tour.door_window(move |window| open_page(window, &opened));
    tour.press(&[NOTHING]);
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
