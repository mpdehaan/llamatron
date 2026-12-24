// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The box over a page's columns, as a person goes through it on the real page: the arrows go down its name and the
//! rows under it and on into the columns, and back up; and a song's Description of many lines shows there whole.

use llamatron_model::objects::generators::constants::generators;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_ux::testing::live_pages::added_generator_name;
use serde_json::Value;

use crate::constants::{DOWN, ENTER, UNDO, UP};
use crate::details::UiDraggedValue;
use crate::every_page::open;
use crate::lists::UiCursorWords;
use crate::tour::UiTour;
use crate::UiDoorStep;

/// The tab of the current song, and the labels of its fields and of a named generator's that a person goes through.
pub(crate) const SONG_TAB: &str = "Song";
pub(crate) const NAME: &str = "Name";
const ACTIVE_SONG: &str = "Active song";
const DESCRIPTION: &str = "Description";
/// The rows under a song's name in its box, then the first row under the box; and those under a named generator's name
/// that are in its box.
const UNDER_A_SONGS_NAME: [&str; 4] = [DESCRIPTION, "Genre", "Subgenre", "Tempo"];
const UNDER_A_GENERATORS_NAME: [&str; 2] = ["Enabled", "Restart"];
/// A song's Description longer than its box is wide.
const LONG_DESCRIPTION: &str = "A slow song for the end of the night, which starts with the pads alone, \
    adds the drums at its second verse, and after its last chorus takes one part away in each scene, so that only the \
    bass and the first tune are left when it ends.";

/// The page of the current song, and a named generator's.
pub(crate) fn the_arrows_go_through_the_box_over_the_columns(tour: &mut UiTour) {
    open(tour, &PageAddress::SetFile);
    tour.click(SONG_TAB);
    walk_under_the_name(tour, &UNDER_A_SONGS_NAME);
    tour.press(&[UP]);
    expect_cursor_on(tour, ACTIVE_SONG);
    a_long_description_shows_whole(tour);
    let name = added_generator_name(generators::TIMING);
    open(tour, &PageAddress::Item { mode: SidebarMode::Generators, name });
    walk_under_the_name(tour, &UNDER_A_GENERATORS_NAME);
}

/// Down from a page's name through the rows under it, and Up as many times back to the name.
fn walk_under_the_name(tour: &mut UiTour, under: &[&str]) {
    tour.click(NAME);
    for label in under {
        tour.press(&[DOWN]);
        expect_cursor_on(tour, label);
    }
    tour.press(&vec![UP; under.len()]);
    expect_cursor_on(tour, NAME);
}

/// The cursor is on the field of a label, in view.
pub(crate) fn expect_cursor_on(tour: &mut UiTour, label: &str) {
    let cursor: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
    let is_there = cursor.text.as_deref() == Some(label) && cursor.is_in_view;
    tour.expect(is_there, format!("the cursor is on {:?}, not on {label} in view", cursor.text));
}

/// A Description of more words than a line has room for is typed, shows whole in its box, and one Undo takes it out.
fn a_long_description_shows_whole(tour: &mut UiTour) {
    tour.click(DESCRIPTION);
    let before = description_shown(tour);
    tour.press(&[ENTER]);
    let _: Value = tour.ask(&UiDoorStep::TypeBox { text: LONG_DESCRIPTION.into() });
    tour.press(&[ENTER]);
    let typed = description_shown(tour);
    tour.expect(typed == LONG_DESCRIPTION, format!("the Description shows {typed:?}"));
    tour.stop_in_any_size();
    tour.press(&[UNDO]);
    let undone = description_shown(tour);
    tour.expect(undone == before, format!("Undo leaves the Description at {undone:?}"));
}

fn description_shown(tour: &mut UiTour) -> String {
    let field: UiDraggedValue = tour.ask(&UiDoorStep::Field { label: DESCRIPTION.into() });
    field.value.unwrap_or_default()
}
