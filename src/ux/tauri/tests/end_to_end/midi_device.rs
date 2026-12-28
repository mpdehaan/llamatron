// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A MIDI device's settings on the real page: the Instrument page of a track with no device, and with one that has an
//! audio input, each whole at the pictures' size and at the window's least.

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

use crate::instrument_tiles::{wait_for_pictures, FIRST_EFFECT};
use crate::tour::UiTour;

/// The Engine that plays a MIDI device, a stereo synth of such an Engine with the names of its port and its interface,
/// and Device.
const MIDI: &str = "MIDI";
const SYNTH: &str = "Stereo synth";
const PORT: &str = "USB MIDI Port 1";
const INTERFACE: &str = "USB Audio Interface";
const DEVICE_FIELD: &str = "Device";

/// A synth on two inputs of an interface, both of them unplugged.
fn stereo_synth() -> MidiDevice {
    let mut device = MidiDevice::new(SYNTH, PORT);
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

/// The MIDI engine's page with no device, and with a stereo synth chosen, whose settings are in the MIDI block beside
/// those of its audio input, with the effect slots and Output in place, then with its first effect chosen: each at each
/// size.
pub(crate) fn a_track_shows_its_midi_device_in_its_block(tour: &mut UiTour) {
    let (track, _) = crate::first_track_tabs();
    tour.open_track_page(&track, TrackHalf::Instrument);
    for choice in [ENGINE_FIELD, MIDI] {
        tour.click(choice);
    }
    stop_at_each_size(tour, "MIDI with no device");
    for choice in [DEVICE_FIELD, SYNTH] {
        tour.click(choice);
    }
    wait_for_pictures(tour);
    stop_at_each_size(tour, "MIDI with a stereo device");
    tour.click(FIRST_EFFECT);
    wait_for_pictures(tour);
    stop_at_each_size(tour, "MIDI with its first effect chosen");
}

/// The page whole at the pictures' size and at the window's least, pictured under a name at each.
pub(crate) fn stop_at_each_size(tour: &mut UiTour, name: &str) {
    tour.stop();
    tour.picture_named(name);
    tour.at_least_size(|tour| {
        tour.stop_in_any_size();
        tour.picture_named(&format!("{name} at the least size"));
    });
}
