// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A MIDI device with an audio input on the real page: the Instrument page of a track that plays it, and its dialog,
//! each whole at the pictures' size and at the window's least.

use std::path::Path;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures::add_midi_device;
use llamatron_document::Document;
use llamatron_model::objects::midi_devices::settings::{InputWidth, AUDIO_INPUT, INPUTS};
use llamatron_model::objects::midi_devices::MidiDevice;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_ux::testing::constants::{ENGINE_FIELD, TEST_SET};
use llamatron_ux::testing::window_on;
use llamatron_ux::window::UiWindow;

use crate::constants::{ENTER, ESCAPE, PICTURES_WINDOW, RIGHT};
use crate::import_midi::expect_open;
use crate::instrument_tiles::wait_for_pictures;
use crate::least_window;
use crate::tour::UiTour;

/// The Engine that plays a MIDI device, a stereo synth of such an Engine with the names of its port and its interface,
/// Device, and the titles of the dialogs that the buttons beside it open, in the buttons' order.
const MIDI: &str = "MIDI";
const SYNTH: &str = "Stereo synth";
const PORT: &str = "USB MIDI Port 1";
const INTERFACE: &str = "USB Audio Interface";
const DEVICE_FIELD: &str = "Device";
const NEW_DIALOG: &str = "New device";
const EDIT_DIALOG: &str = "Edit device";

/// A synth on two inputs of an interface, both of them unplugged.
fn stereo_synth() -> MidiDevice {
    let mut device = MidiDevice::new(SYNTH, Some(PORT.to_string())).expect("the synth");
    device.set(&AUDIO_INPUT, Some(INTERFACE.to_string())).expect("its interface");
    device.set(&INPUTS, Some(InputWidth::Stereo)).expect("its inputs");
    device
}

/// The window on the tests' set, on a computer where the synth is set up.
pub(crate) fn window_with_a_stereo_synth() -> UiWindow {
    let mut document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    add_midi_device(&mut document, stereo_synth());
    window_on(document)
}

/// The Right arrow goes to the next button beside Device, where ENTER opens the dialog of a title, whole and pictured at
/// each size; ESC closes it.
fn the_next_buttons_dialog_is_whole(tour: &mut UiTour, title: &str) {
    tour.press(&[RIGHT]);
    for (width, height) in [PICTURES_WINDOW, least_window()] {
        tour.at_size((width, height), |tour| {
            tour.press(&[ENTER]);
            expect_open(tour, title, ENTER);
            tour.picture_named(&format!("{title} {width} wide"));
            tour.press(&[ESCAPE]);
        });
    }
}

/// The first track plays a stereo synth: its page shows the effect slots and Output in place at each size, and the
/// buttons beside Device each open their dialog.
pub(crate) fn a_track_on_a_device_with_an_audio_input_shows_its_page_and_dialogs(
    tour: &mut UiTour,
) {
    let (track, _) = crate::first_track_tabs();
    tour.open_track_page(&track, TrackHalf::Instrument);
    for choice in [ENGINE_FIELD, MIDI, DEVICE_FIELD, SYNTH] {
        tour.click(choice);
    }
    wait_for_pictures(tour);
    tour.stop();
    tour.at_least_size(|tour| {
        tour.stop_in_any_size();
    });
    the_next_buttons_dialog_is_whole(tour, NEW_DIALOG);
    the_next_buttons_dialog_is_whole(tour, EDIT_DIALOG);
}
