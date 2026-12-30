// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Keyswitch Map of an instrument, through the real page as a person's keys reach it: K on the Instrument page
//! opens it, N names a slot in a box inside it, and ENTER opens its note picker, which ESC closes alone.

use llamatron_model::pages::track_half::TrackHalf;

use crate::constants::{ENTER, ESCAPE, KEYSWITCH_KEY, RENAME};
use crate::roll::drag;
use crate::tour::UiTour;
use crate::{UiDoorStep, UiSubwindowShown};

/// The Keyswitch Map's title, and its note picker's title's start.
const KEYSWITCH_MAP_TITLE: &str = "Keyswitch Map";
const NOTE_PICKER_TITLE: &str = "Note of slot";
/// The first slot's line, under the headings; what an empty slot shows for its name and its note.
const FIRST_SLOT_LINE: usize = 1;
const NONE_SHOWN: &str = "(none)";
const NAME_AND_NOTE: usize = 2;
/// A character of the map's drawing that no row is on: its heading's first.
const CORNER: (u32, u32) = (0, 0);

/// The map's lines, read by a click where it has no row.
fn map_lines(tour: &mut UiTour) -> Vec<String> {
    drag(tour, CORNER, CORNER).lines
}

/// Whether the dialog open is the map.
fn is_map_open(tour: &mut UiTour) -> bool {
    let shown: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    shown.is_some_and(|shown| shown.title == KEYSWITCH_MAP_TITLE)
}

/// N on the map's slot opens its name's box inside the map, which stays as tall; ESC closes the box.
fn the_maps_name_box_leaves_its_height_as_it_was(tour: &mut UiTour) {
    let height = |tour: &mut UiTour| {
        tour.ask::<Option<UiSubwindowShown>>(&UiDoorStep::Subwindow).map(|shown| shown.height)
    };
    let closed = height(tour);
    tour.press(&[RENAME]);
    let renaming = height(tour);
    tour.expect(
        renaming == closed,
        format!(
            "the Keyswitch Map is {renaming:?} high with its name's box open, {closed:?} without"
        ),
    );
    tour.press(&[ESCAPE]);
}

/// The first track's Instrument page: K opens its Keyswitch Map, ENTER the note picker over it, which ESC closes alone,
/// and ESC the map; each pictured.
pub(crate) fn the_instrument_pages_keyswitch_map_opens_with_its_note_picker(tour: &mut UiTour) {
    let (track, _) = crate::first_track_tabs();
    tour.open_track_page(&track, TrackHalf::Instrument);
    tour.press(&[KEYSWITCH_KEY]);
    let is_shown = is_map_open(tour);
    tour.expect(is_shown, "K opens no Keyswitch Map");
    let lines = map_lines(tour);
    let nones = lines.get(FIRST_SLOT_LINE).map_or(0, |line| line.matches(NONE_SHOWN).count());
    let problem =
        format!("the first slot draws other than none for its name and its note: {lines:#?}");
    tour.expect(nones == NAME_AND_NOTE, problem);
    tour.picture_named("the Keyswitch Map");
    the_maps_name_box_leaves_its_height_as_it_was(tour);
    tour.press(&[ENTER]);
    let lines = map_lines(tour);
    let has_picker = lines.iter().any(|line| line.contains(NOTE_PICKER_TITLE));
    tour.expect(has_picker, format!("ENTER opens no note picker: {lines:#?}"));
    tour.picture_named("the Keyswitch Map's note picker");
    tour.press(&[ESCAPE]);
    let is_shown = is_map_open(tour);
    tour.expect(is_shown, "ESC on the note picker closes the map");
    tour.press(&[ESCAPE]);
    let is_shown = is_map_open(tour);
    tour.expect(!is_shown, "ESC leaves the Keyswitch Map open");
    let _: serde_json::Value = tour.ask(&UiDoorStep::Back);
}
