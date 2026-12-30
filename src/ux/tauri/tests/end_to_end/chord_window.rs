// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord window, through the real page as a person's keys reach it on a pattern's Roll: C opens it, the arrows go
//! along its lists, the window staying one size as the chord changes, and ESC closes it.

use llamatron_model::pages::chord_lists::ChordList;

use crate::constants::{CHORD_KEY, DOWN, ESCAPE, RIGHT};
use crate::tour::UiTour;
use crate::{UiDoorStep, UiSubwindowShown};

/// The window's title.
const TITLE: &str = "Chord";

fn window_shown(tour: &mut UiTour) -> Option<UiSubwindowShown> {
    tour.ask(&UiDoorStep::Subwindow)
}

/// C on a pattern's Roll opens the Chord window; on each of its lists Down goes to the next row, which is pictured, and
/// the window is as large as it was when it opened; ESC closes it.
pub(crate) fn a_chords_window_stays_one_size_as_each_list_changes_it(tour: &mut UiTour) {
    tour.press(&[CHORD_KEY]);
    let Some(opened) = window_shown(tour).filter(|shown| shown.title == TITLE) else {
        return tour.fault(format!("C opens no window {TITLE}"));
    };
    for (at, list) in ChordList::ALL.into_iter().enumerate() {
        if at > 0 {
            tour.press(&[RIGHT]);
        }
        tour.press(&[DOWN]);
        let heading = list.heading();
        tour.picture_named(&format!("the chord window's {heading}"));
        let size = window_shown(tour).map(|shown| (shown.width, shown.height));
        tour.expect(
            size == Some((opened.width, opened.height)),
            format!("{TITLE} on {heading} is {size:?}, opened {:?}", (opened.width, opened.height)),
        );
    }
    tour.press(&[ESCAPE]);
    let is_closed = window_shown(tour).is_none();
    tour.expect(is_closed, format!("ESC leaves {TITLE} open"));
}
