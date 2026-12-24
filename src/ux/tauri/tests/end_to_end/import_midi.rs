// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Import MIDI on the real page: a MIDI file dropped on the window opens its dialog, whole at the pictures' size and at
//! the window's least.

use serde_json::Value;

use crate::constants::PICTURES_WINDOW;
use crate::tour::UiTour;
use crate::{from_crate, least_window, UiDoorStep, UiSubwindowShown};

/// The tune of the examples a person imports.
const TUNE: &str = "../../../examples/midi/entertainer.mid";
/// The dialog's title.
const DIALOG: &str = "Import MIDI file";
const ESCAPE: &str = "Escape";

/// The subwindow that takes the keys, in its place with nothing cut, and pictured, at the pictures' size and at the
/// least; none where nothing is open at either.
fn subwindow_at_each_size(tour: &mut UiTour, name: &str) -> Option<UiSubwindowShown> {
    let mut last = None;
    for size in [PICTURES_WINDOW, least_window()] {
        tour.at_size(size, |tour| {
            let (width, _) = size;
            let shown: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
            let is_whole =
                shown.as_ref().is_some_and(|shown| shown.is_in_place && shown.cut.is_empty());
            tour.expect(is_whole, format!("{name} at {width} wide shows {shown:?}"));
            tour.picture_named(&format!("{name} {width} wide"));
            last = shown;
        });
    }
    last
}

/// A MIDI file dropped on the window opens Import MIDI, and ESC closes it, nothing imported.
pub(crate) fn a_midi_file_dropped_on_the_window_opens_import_midi(tour: &mut UiTour) {
    let _: Value = tour.ask(&UiDoorStep::DropFile { path: from_crate(TUNE) });
    let dialog = subwindow_at_each_size(tour, DIALOG);
    let is_import = dialog.as_ref().is_some_and(|dialog| dialog.title == DIALOG);
    tour.expect(is_import, format!("a MIDI file dropped opens {dialog:?}"));
    tour.press(&[ESCAPE]);
}
