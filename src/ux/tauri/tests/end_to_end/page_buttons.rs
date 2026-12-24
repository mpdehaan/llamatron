// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a page's buttons are on the glass, in the pictures' window and in the least: Listen in one place on every tab
//! of a clip's page, and on every tile of an instrument's.

use llamatron_model::constants::tabs;
use llamatron_model::pages::sound_tabs::part_tabs;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_ux::testing::constants::MATRIX_TRACK;

use crate::constants::ARRANGE_KEY;
use crate::details::{open_tests_clip, UiFieldBoxes};
use crate::tour::UiTour;
use crate::wizard_steps::LEAST_SIZE;
use crate::UiDoorStep;

/// How far down the glass the page's buttons are on a tab, once it is clicked.
fn buttons_top(tour: &mut UiTour, tab: &str) -> f64 {
    let shown: UiFieldBoxes = tour.ask(&UiDoorStep::Click { text: tab.to_string() });
    let buttons = shown.buttons.unwrap_or_else(|| panic!("the {tab} tab has buttons under it"));
    buttons.top
}

/// The tabs of the page shown clicked in turn and pictured, and how far down the buttons are on each.
fn tops_pictured(tour: &mut UiTour, page: &str, names: &[String], size: &str) -> Vec<f64> {
    let top = |name: &String| {
        let top = buttons_top(tour, name);
        tour.picture_named(&format!("{page} {name}{size}"));
        top
    };
    names.iter().map(top).collect()
}

fn show_the_buttons(tour: &mut UiTour, size: &str) {
    tour.press(&[ARRANGE_KEY]);
    open_tests_clip(tour);
    let of_a_clip = [tabs::SETTINGS, tabs::VELOCITY_RAMPS, tabs::SHAPES].map(|tab| tab.label());
    buttons_are_in_one_place(tour, "Buttons clip", &of_a_clip, size);
    tour.open_track_page(MATRIX_TRACK, TrackHalf::Instrument);
    let of_an_instrument = [part_tabs::OSCILLATORS, part_tabs::FILTER, part_tabs::MATRIX];
    let of_an_instrument = of_an_instrument.map(|tab| tab.label());
    buttons_are_in_one_place(tour, "Buttons instrument", &of_an_instrument, size);
}

/// The page's buttons are as far down the glass on each of some tabs.
fn buttons_are_in_one_place(tour: &mut UiTour, page: &str, names: &[String], size: &str) {
    let tops = tops_pictured(tour, page, names, size);
    tour.expect(
        tops.iter().all(|top| (top - tops[0]).abs() < f64::EPSILON),
        format!("Listen is at {tops:?} on {names:?}{size}"),
    );
}

pub(crate) fn a_pages_buttons_are_in_one_place_on_every_tab_that_has_them(tour: &mut UiTour) {
    show_the_buttons(tour, "");
    tour.at_least_size(|tour| show_the_buttons(tour, LEAST_SIZE));
}
