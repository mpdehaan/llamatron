// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Import MIDI on the real page: a MIDI file dropped on the window opens its dialog, and ENTER on a field of choices
//! opens the list of them under the field, each whole at the pictures' size and at the window's least.

use serde_json::Value;

use crate::constants::{DOWN, ENTER, PICTURES_WINDOW, UP};
use crate::tour::UiTour;
use crate::{from_crate, least_window, UiDoorStep, UiSubwindowShown};

/// The tune of the examples a person imports.
const TUNE: &str = "../../../examples/midi/entertainer.mid";
/// The dialog's title, and its field of choices under Song name.
const DIALOG: &str = "Import MIDI file";
const LONGEST: &str = "Longest pattern";
const ESCAPE: &str = "Escape";

/// The rows of the subwindow that takes the keys, which is the one titled so.
fn expect_open(tour: &mut UiTour, title: &str, after: &str) -> Vec<String> {
    let shown: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    let is_whole = shown
        .as_ref()
        .is_some_and(|shown| shown.title == title && shown.is_in_place && shown.cut.is_empty());
    tour.expect(is_whole, format!("after {after}, {title} is not whole in its place: {shown:?}"));
    shown.map(|shown| shown.rows).unwrap_or_default()
}

/// A MIDI file dropped on the window opens Import MIDI, ENTER on Longest pattern drops its choices down from it, at
/// each size; and ESC closes the dialog, nothing imported.
pub(crate) fn a_midi_file_dropped_on_the_window_opens_import_midi(tour: &mut UiTour) {
    let _: Value = tour.ask(&UiDoorStep::DropFile { path: from_crate(TUNE) });
    for (width, height) in [PICTURES_WINDOW, least_window()] {
        tour.at_size((width, height), |tour| {
            expect_open(tour, DIALOG, "a file dropped");
            tour.picture_named(&format!("{DIALOG} {width} wide"));
            tour.press(&[DOWN, ENTER]);
            expect_open(tour, LONGEST, ENTER);
            tour.picture_named(&format!("{LONGEST} {width} wide"));
            tour.press(&[ESCAPE, UP]);
        });
    }
    each_way_out_of_a_fields_list_leaves_the_dialog(tour);
    tour.press(&[ESCAPE]);
}

/// A click on Longest pattern opens its list, and the second click of two leaves it open; ESC, ENTER on the next choice,
/// a click on a choice and a click beside the list each close the list alone.
fn each_way_out_of_a_fields_list_leaves_the_dialog(tour: &mut UiTour) {
    tour.click(LONGEST);
    let choice = expect_open(tour, LONGEST, "one click").into_iter().next().unwrap_or_default();
    tour.press(&[ESCAPE]);
    expect_open(tour, DIALOG, ESCAPE);
    let _: Value = tour.ask(&UiDoorStep::DoubleClick { text: LONGEST.into() });
    expect_open(tour, LONGEST, "two clicks");
    tour.press(&[ESCAPE]);
    tour.press(&[ENTER, DOWN, ENTER]);
    expect_open(tour, DIALOG, "ENTER on a choice");
    tour.press(&[ENTER]);
    tour.click(&choice);
    expect_open(tour, DIALOG, "a click on a choice");
    tour.press(&[ENTER]);
    let _: Value = tour.ask(&UiDoorStep::ClickShade);
    expect_open(tour, DIALOG, "a click beside the list");
}
