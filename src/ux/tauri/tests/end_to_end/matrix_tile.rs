// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix of a synth with a route in every slot, each between the longest names that the parts of a sound
//! offer, one of them with a Via; and a slot that reads a MIDI CC, with the CC's number beside it.

use llamatron_strings::synths::MSG_MIDI_CC_CHOICE;
use llamatron_strings::{fill, named};
use llamatron_synthesis::synth::matrix::text::{MSG_DESTINATION, MSG_SOURCE, MSG_VIA};
use llamatron_ux::testing::live_pages::details;

use crate::constants::{LEAST_SIZE, SINGLE_CLICK, UNDO};
use crate::instrument_tiles::{check_look, choose_on_tile, OSCILLATORS, ROUTES};
use crate::tour::UiTour;

/// The types whose sources and whose destinations have the longest names.
const LONGEST_NAMED: [(&str, &str); 2] = [(OSCILLATORS, "Asheville"), ("Mod 1", "Snail")];
/// A route for each slot, what it reads and what it moves as the lists name them, no name twice on a side.
const ROUTE_ENDS: [(&str, &str); 6] = [
    ("Mod 1 (Snail) / Slowest X", "Osc (All) / Pulse Width"),
    ("Mod 1 (Snail) / Slowest Y", "Osc 1 / Pulse Width"),
    ("Mod 1 (Snail) / Slowest Z", "Osc 2 / Pulse Width"),
    ("Mod 1 (Snail) / Slower X", "Osc 3 / Pulse Width"),
    ("Mod 1 (Snail) / Slower Y", "Filter / Resonance"),
    ("Mod 1 (Snail) / Slower Z", "Osc 1 / Pitch"),
];
/// How many of a route's ends are chosen.
const ENDS: usize = 2;
const VIA: &str = "Velocity";
const WITH_A_CC: &str = "Mod Matrix slot with MIDI CC";
const WITH_A_VIA: &str = "Mod Matrix route with a Via";
const WITH_EVERY_ROUTE: &str = "Mod Matrix with six routes";

/// A choice of a slot's field in the table, by the field's label.
fn choose_in_slot(tour: &mut UiTour, label: &str, slot: usize, choice: &str) {
    let label = named(label, &[(fill::NUMBER, slot.into())]);
    let field = label.clone();
    let target = tour.door_window(move |window| {
        let table = details(window)?.table?;
        let cell = table.cells().find(|cell| cell.label == field)?;
        Some(cell.target)
    });
    match target {
        Some(target) => {
            tour.click_place(target, SINGLE_CLICK);
            tour.click(choice);
        }
        None => tour.fault(format!("the table has no {label}")),
    }
}

/// Checks a look of the Mod Matrix at both sizes.
fn check_at_each_size(tour: &mut UiTour, name: &str) {
    check_look(tour, name);
    tour.at_least_size(|tour| check_look(tour, &format!("{name}{LEAST_SIZE}")));
}

/// The first slot reading a MIDI CC, then every slot with a route, the first alone with a Via; the synth as it was
/// after.
pub(crate) fn show_a_route_in_every_slot(tour: &mut UiTour) {
    for (tile, choice) in LONGEST_NAMED {
        choose_on_tile(tour, (tile, choice));
    }
    tour.click(ROUTES);
    choose_in_slot(tour, MSG_SOURCE, 1, MSG_MIDI_CC_CHOICE);
    check_at_each_size(tour, WITH_A_CC);
    tour.press(&[UNDO]);
    for (at, (source, destination)) in ROUTE_ENDS.into_iter().enumerate() {
        choose_in_slot(tour, MSG_SOURCE, at + 1, source);
        choose_in_slot(tour, MSG_DESTINATION, at + 1, destination);
    }
    check_at_each_size(tour, WITH_EVERY_ROUTE);
    choose_in_slot(tour, MSG_VIA, 1, VIA);
    check_at_each_size(tour, WITH_A_VIA);
    tour.press(&[UNDO; 1 + ENDS * ROUTE_ENDS.len() + LONGEST_NAMED.len()]);
}
