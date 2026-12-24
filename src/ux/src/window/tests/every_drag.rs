// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every drag a person can make, each lands where it is let go as one step of undo, chooses what a field shows, or
//! changes nothing where it cannot.

use crate::window::testing::{every_drag, UiDragEnd};

/// Drags of each kind of thing the walk makes at least: were the set to lack what one needs, the walk would be short.
const FEWEST_DRAGS: usize = 40;

#[test]
fn every_drag_lands_as_one_undo_step_or_changes_nothing_where_it_cannot_land() {
    let (mut window, cases) = every_drag();
    assert!(cases.len() >= FEWEST_DRAGS, "{} drags", cases.len());
    for case in cases {
        let made = case.make(&mut window);
        let made = made.unwrap_or_else(|| panic!("{}: the window drags nothing", case.name));
        let end = UiDragEnd::from_states(&made.before, &made.after);
        assert_eq!(end, case.end, "{}: what letting go does", case.name);
        let is_refused = end == UiDragEnd::ChangesNothing;
        assert_eq!(made.landing.is_none(), is_refused, "{}: where it would land", case.name);
        assert!(made.undone == made.before, "{}: one step takes it back", case.name);
    }
}
