// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of a note, through the real page as a person's keys reach it on a pattern's Roll: E opens it, Down and Up
//! go along the list of its parts, the window staying one size, and ESC closes it.

use llamatron_model::pages::row_sections::RowSection;

use crate::constants::{DOWN, EDIT_NOTE_KEY, ESCAPE, UP};
use crate::tour::UiTour;
use crate::{UiDoorStep, UiSubwindowShown};

/// The window's title.
const TITLE: &str = "Edit note";
/// The parts of a melodic note's settings in a set with no draw and no keyswitch, in the order of the window's list.
const PARTS: [RowSection; 5] = [
    RowSection::Chord,
    RowSection::Velocity,
    RowSection::Timing,
    RowSection::Ccs,
    RowSection::Advanced,
];

fn window_shown(tour: &mut UiTour) -> Option<UiSubwindowShown> {
    tour.ask(&UiDoorStep::Subwindow)
}

/// E on a pattern's Roll opens the note's window; Down goes to the last of its parts, then Up shows each in turn, which
/// is pictured and as large as the window was when it opened; ESC closes it.
pub(crate) fn a_notes_window_shows_each_of_its_parts_in_one_size(tour: &mut UiTour) {
    tour.press(&[EDIT_NOTE_KEY]);
    let Some(opened) = window_shown(tour).filter(|shown| shown.title == TITLE) else {
        return tour.fault(format!("E opens no window {TITLE}"));
    };
    tour.press(&[DOWN; PARTS.len() - 1]);
    for (at, part) in PARTS.into_iter().rev().enumerate() {
        if at > 0 {
            tour.press(&[UP]);
        }
        let label = part.tab().label();
        tour.picture_named(&format!("the note window's {label}"));
        let size = window_shown(tour).map(|shown| (shown.width, shown.height));
        tour.expect(
            size == Some((opened.width, opened.height)),
            format!("{TITLE} on {label} is {size:?}, opened {:?}", (opened.width, opened.height)),
        );
    }
    tour.press(&[ESCAPE]);
    let is_closed = window_shown(tour).is_none();
    tour.expect(is_closed, format!("ESC leaves {TITLE} open"));
}
