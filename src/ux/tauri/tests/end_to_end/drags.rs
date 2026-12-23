// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every drag a person can make, by the mouse on the real page: pressed on what the page shows there, moved, let go, and
//! what it changed read from the set and undone. Each is made first by the window's own inputs, whose tests say what it
//! does, and must come to the same by the mouse, its landing drawn on the way; ESC puts each back; and a row moved down
//! its list by a drag is moved there by the keys too.

use llamatron_session::dragging::LandingKind;
use llamatron_ux::window::testing::{UiDragCase, UiDragMade, UiDragState};
use serde_json::Value;

use crate::arrange::UiDragShown;
use crate::constants::{DOWN, ENTER, ESCAPE, MOVE_ROW, NOTHING, SINGLE_CLICK, UNDO};
use crate::tour::UiTour;
use crate::UiDoorStep;

/// Each drag made by the mouse, at the window's size.
pub(crate) fn every_drag_lands_where_it_is_let_go(tour: &mut UiTour, cases: &[UiDragCase]) {
    for case in cases {
        let making = case.clone();
        let Some(made) = tour.door_window(move |window| making.make(window)) else {
            tour.fault(format!("{}: the window drags nothing", case.name));
            continue;
        };
        put_back_by_escape(tour, case, &made);
        open(tour, case);
        carry(tour, case, &made);
        let_go(tour);
        expect_state(tour, &made.after, &format!("{}: let go", case.name));
        tour.stop_in_any_size();
        if made.after != made.before {
            tour.press(&[UNDO]);
        }
        expect_state(tour, &made.before, &format!("{}: undone", case.name));
        if let Some(downs) = case.downs {
            move_by_keys(tour, (case, &made), downs);
        }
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
