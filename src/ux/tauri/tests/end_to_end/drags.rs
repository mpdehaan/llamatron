// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every drag a person can make, by the mouse on the real page: pressed on what the page shows there, moved, let go, and
//! what it changed read from the set and the page and taken back. Each is made first by the window's own inputs, whose tests say what it
//! does, and must come to the same by the mouse, its landing drawn on the way; ESC puts each back; and a row moved down
//! its list by a drag is moved there by the keys too.

use llamatron_session::dragging::LandingKind;
use llamatron_ux::window::testing::{UiDragCase, UiDragEnd, UiDragMade, UiDragState};
use serde_json::Value;

use crate::arrange::UiDragShown;
use crate::constants::{DOWN, ENTER, ESCAPE, MOVE_ROW, NOTHING, SINGLE_CLICK, UNDO};
use crate::main_paths::DELETE;
use crate::tour::UiTour;
use crate::UiDoorStep;

/// How the drags of an effect onto another's slot are named, and the headings of those two slots' boxes.
const ONTO_ANOTHER_SLOT: &str = "an effect onto another";
const SLOT_HEADINGS: [&str; 2] = ["FX 1", "FX 3"];

/// Each drag made by the mouse, at the window's size.
pub(crate) fn every_drag_lands_where_it_is_let_go(tour: &mut UiTour, cases: &[UiDragCase]) {
    for case in cases {
        tour.walk_named(&case.name, |tour| a_drag_lands_where_it_is_let_go(tour, case));
    }
}

fn a_drag_lands_where_it_is_let_go(tour: &mut UiTour, case: &UiDragCase) {
    let making = case.clone();
    let Some(made) = tour.door_window(move |window| making.make(window)) else {
        return tour.fault(format!("{}: the window drags nothing", case.name));
    };
    put_back_by_escape(tour, case, &made);
    open(tour, case);
    carry(tour, case, &made);
    let_go(tour);
    expect_state(tour, &made.after, &format!("{}: let go", case.name));
    tour.stop_in_any_size();
    match case.end {
        UiDragEnd::Lands => tour.press(&[UNDO]),
        UiDragEnd::Chooses => tour.press(&[DELETE]),
        UiDragEnd::ChangesNothing => {}
    }
    expect_state(tour, &made.before, &format!("{}: taken back", case.name));
    if let Some(downs) = case.downs {
        move_by_keys(tour, (case, &made), downs);
    }
}

/// An effect's slot dragged by the heading of its box onto the heading of another's, on every page that has slots: it
/// lands where a drag from its type to the other's puts it.
pub(crate) fn an_effects_slot_is_dragged_by_the_heading_of_its_box(
    tour: &mut UiTour,
    cases: &[UiDragCase],
) {
    let of_slots: Vec<&UiDragCase> =
        cases.iter().filter(|case| case.name.starts_with(ONTO_ANOTHER_SLOT)).collect();
    tour.expect(!of_slots.is_empty(), format!("no drag is named {ONTO_ANOTHER_SLOT}"));
    for case in of_slots {
        let making = case.clone();
        let Some(made) = tour.door_window(move |window| making.make(window)) else {
            tour.fault(format!("{}: the window drags nothing", case.name));
            continue;
        };
        open(tour, case);
        let [from, onto] = SLOT_HEADINGS.map(str::to_string);
        let _: UiDragShown = tour.ask(&UiDoorStep::DragOver { from, onto });
        let_go(tour);
        expect_state(tour, &made.after, &format!("{}: by its heading", case.name));
        tour.press(&[UNDO]);
        expect_state(tour, &made.before, &format!("{}: by its heading, undone", case.name));
    }
}

/// The page of a drag shown, the page answering a key that does nothing.
fn open(tour: &mut UiTour, case: &UiDragCase) {
    let opening = case.clone();
    tour.door_window(move |window| opening.open(window));
    tour.press(&[NOTHING]);
    tour.stop_in_any_size();
}

/// The thing pressed and moved over the place it is let go on: drawn there as the window says it would land.
fn carry(tour: &mut UiTour, case: &UiDragCase, made: &UiDragMade) {
    let landing = made.landing.map_or(made.onto, |(target, _)| target);
    let look = made.look.clone();
    let step = UiDoorStep::DragPlaces { from: made.from, onto: made.onto, landing, look };
    let answer: Value = tour.ask(&step);
    let Ok(shown) = serde_json::from_value::<UiDragShown>(answer.clone()) else {
        return tour.fault(format!("{}: {answer}", case.name));
    };
    let is_drawn = match made.landing {
        Some((_, LandingKind::Onto)) => shown.is_outline_drawn(&made.name),
        Some((_, kind)) => shown.is_bar_drawn(&made.name, kind),
        None => shown.is_refusal_drawn(&made.name),
    };
    tour.expect(is_drawn, format!("{}: drawn {shown:?}", case.name));
}

fn let_go(tour: &mut UiTour) {
    let _: Value = tour.ask(&UiDoorStep::LetGo);
}

/// The set and the page shown are as given.
fn expect_state(tour: &mut UiTour, expected: &UiDragState, at: &str) {
    let now = tour.door_window(|window| UiDragState::of(window));
    tour.expect(now == *expected, format!("{at}, the set or the page is another"));
}

/// ESC on the way puts the thing back, and letting go after changes nothing.
fn put_back_by_escape(tour: &mut UiTour, case: &UiDragCase, made: &UiDragMade) {
    open(tour, case);
    carry(tour, case, made);
    tour.press(&[ESCAPE]);
    let_go(tour);
    expect_state(tour, &made.before, &format!("{}: put back by ESC", case.name));
}

/// The row picked up by its key, moved down by the arrow and dropped by ENTER is where the drag puts it.
fn move_by_keys(tour: &mut UiTour, (case, made): (&UiDragCase, &UiDragMade), downs: usize) {
    open(tour, case);
    tour.click_place(made.from, SINGLE_CLICK);
    tour.press(&[MOVE_ROW]);
    tour.press(&vec![DOWN; downs]);
    tour.press(&[ENTER]);
    expect_state(tour, &made.after, &format!("{}: moved by keys", case.name));
    tour.press(&[UNDO]);
    expect_state(tour, &made.before, &format!("{}: moved by keys and undone", case.name));
}
