// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A drag of each kind, by how the block on the pointer looks and how the drag lands, made by the mouse on the real page:
//! pressed on what the page shows there, moved, its landing drawn on the way, and let go. The window's own test of every
//! drag says what each does; each here must come to the same. One is put back by ESC, one taken back by Undo, one made
//! by the keys too, one made by the heading of a box, and one in the window's least size.

use std::mem::discriminant;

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
/// The drag made in the window's least size: its landing is at the grid's edge there.
const AT_THE_GRIDS_EDGE: &str = "a pattern onto the row that adds a scene";

/// A drag and what the window's own inputs make of it.
struct UiDrag<'a> {
    case: &'a UiDragCase,
    made: UiDragMade,
}

impl<'a> UiDrag<'a> {
    /// The drag as the window makes it by its own inputs; a fault where the window drags nothing.
    fn from_case(tour: &mut UiTour, case: &'a UiDragCase) -> Option<UiDrag<'a>> {
        let making = case.clone();
        let made = tour.door_window(move |window| making.make(window));
        tour.expect(made.is_some(), format!("{}: the window drags nothing", case.name));
        Some(UiDrag { case, made: made? })
    }

    /// Whether the page draws this drag as another: the block on the pointer and the landing each of one kind.
    fn is_drawn_as(&self, other: &UiDrag<'_>) -> bool {
        let landing = |drag: &UiDrag<'_>| drag.made.landing.map(|(_, kind)| kind);
        discriminant(&self.made.look) == discriminant(&other.made.look)
            && landing(self) == landing(other)
    }
}

/// The first drag of each kind made by the mouse; and one drag each put back by ESC, made by the keys, made by the
/// heading of a box, and made in the window's least size.
pub(crate) fn a_drag_of_each_kind_lands_where_it_is_let_go(
    tour: &mut UiTour,
    cases: &[UiDragCase],
) {
    // Before a drag whose page folds the sidebar's groups, which lists no pattern of them after.
    tour.at_least_size(|tour| {
        let Some(drag) = named(tour, cases, AT_THE_GRIDS_EDGE) else { return };
        make_by_mouse(tour, &drag);
        take_back(tour, &drag);
    });
    let mut drawn: Vec<UiDrag<'_>> = Vec::new();
    for case in cases {
        let Some(drag) = UiDrag::from_case(tour, case) else { continue };
        if drawn.iter().any(|met| met.is_drawn_as(&drag)) {
            continue;
        }
        tour.walk_named(&case.name, |tour| {
            if drawn.is_empty() {
                put_back_by_escape(tour, &drag);
            }
            make_by_mouse(tour, &drag);
            take_back(tour, &drag);
        });
        drawn.push(drag);
    }
    let moved_down = cases.iter().find_map(|case| Some((case, case.downs?)));
    tour.expect(moved_down.is_some(), "no drag moves a row down its list");
    if let Some((case, downs)) = moved_down {
        move_by_keys(tour, case, downs);
    }
    drag_by_heading(tour, cases);
}

/// The first drag whose name starts so, made once the page has shown its places, as many as its window has room for; a
/// fault where there is none.
fn named<'a>(tour: &mut UiTour, cases: &'a [UiDragCase], name: &str) -> Option<UiDrag<'a>> {
    let case = cases.iter().find(|case| case.name.starts_with(name));
    tour.expect(case.is_some(), format!("no drag is named {name}"));
    open(tour, case?);
    UiDrag::from_case(tour, case?)
}

/// A drag made whole by the mouse: the set and the page are then as the window's own inputs make them.
fn make_by_mouse(tour: &mut UiTour, drag: &UiDrag<'_>) {
    open(tour, drag.case);
    move_over(tour, drag);
    let_go(tour);
    expect_state(tour, &drag.made.after, &format!("{}: let go", drag.case.name));
    tour.stop_in_any_size();
}

/// What a drag changed taken back by the key that does.
fn take_back(tour: &mut UiTour, drag: &UiDrag<'_>) {
    match drag.case.end {
        UiDragEnd::Lands => tour.press(&[UNDO]),
        UiDragEnd::Chooses => tour.press(&[DELETE]),
        UiDragEnd::ChangesNothing => {}
    }
    expect_state(tour, &drag.made.before, &format!("{}: taken back", drag.case.name));
}

/// An effect's slot dragged by the heading of its box onto the heading of another's: it lands where a drag from its type
/// to the other's puts it.
fn drag_by_heading(tour: &mut UiTour, cases: &[UiDragCase]) {
    let Some(drag) = named(tour, cases, ONTO_ANOTHER_SLOT) else { return };
    open(tour, drag.case);
    let [from, onto] = SLOT_HEADINGS.map(str::to_string);
    let _: UiDragShown = tour.ask(&UiDoorStep::DragOver { from, onto });
    let_go(tour);
    expect_state(tour, &drag.made.after, &format!("{}: by its heading", drag.case.name));
    take_back(tour, &drag);
}

/// The page of a drag shown, the page answering a key that does nothing.
fn open(tour: &mut UiTour, case: &UiDragCase) {
    let opening = case.clone();
    tour.door_window(move |window| opening.open(window));
    tour.press(&[NOTHING]);
}

/// The thing pressed and moved over the place it is let go on: drawn there as the window says it would land.
fn move_over(tour: &mut UiTour, UiDrag { case, made }: &UiDrag<'_>) {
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
fn put_back_by_escape(tour: &mut UiTour, drag: &UiDrag<'_>) {
    open(tour, drag.case);
    move_over(tour, drag);
    tour.press(&[ESCAPE]);
    let_go(tour);
    expect_state(tour, &drag.made.before, &format!("{}: put back by ESC", drag.case.name));
}

/// The row picked up by its key, moved down by the arrow and dropped by ENTER is where the drag puts it.
fn move_by_keys(tour: &mut UiTour, case: &UiDragCase, downs: usize) {
    let Some(drag) = UiDrag::from_case(tour, case) else { return };
    open(tour, case);
    tour.click_place(drag.made.from, SINGLE_CLICK);
    tour.press(&[MOVE_ROW]);
    tour.press(&vec![DOWN; downs]);
    tour.press(&[ENTER]);
    expect_state(tour, &drag.made.after, &format!("{}: moved by keys", case.name));
    take_back(tour, &drag);
}
