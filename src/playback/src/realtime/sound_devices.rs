// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The computer's sound outputs and sound inputs as a page names them, those that share a name told apart by a number;
//! while the run is silent, those a test connected.

#[cfg(feature = "testing")]
use std::sync::Mutex;

use llamatron_backend::audio::devices::{input_devices, output_devices, SoundDevice};
use llamatron_model::objects::computer_devices::ConnectedSoundDevice;
use llamatron_model::objects::naming::display_name;
use llamatron_synthesis::constants::systems::HAS_EXTERNAL_MIDI;

use crate::realtime::sound_output::is_silent;

/// The computer's sound outputs, as they are now, those that share a name numbered in the system's order.
pub fn connected_outputs() -> Vec<ConnectedSoundDevice> {
    if is_silent() {
        #[cfg(feature = "testing")]
        return numbered(TEST_OUTPUTS.connected());
        #[cfg(not(feature = "testing"))]
        return Vec::new();
    }
    numbered(output_devices())
}

/// The computer's sound inputs, as they are now, those that share a name numbered in the system's order; none on a
/// system without external MIDI, since only a MIDI device is heard through one.
pub fn connected_inputs() -> Vec<ConnectedSoundDevice> {
    if !HAS_EXTERNAL_MIDI {
        return Vec::new();
    }
    if is_silent() {
        #[cfg(feature = "testing")]
        return numbered(TEST_INPUTS.connected());
        #[cfg(not(feature = "testing"))]
        return Vec::new();
    }
    numbered(input_devices())
}

/// Some devices by the names they are shown by.
fn numbered(devices: Vec<SoundDevice>) -> Vec<ConnectedSoundDevice> {
    let own_names: Vec<String> = devices.iter().map(|device| device.name.clone()).collect();
    let connected = devices.into_iter().enumerate().map(|(at, device)| ConnectedSoundDevice {
        id: device.id,
        name: display_name(&own_names, at),
        own_name: device.name,
        channels: device.channels,
        is_default: device.is_default,
    });
    connected.collect()
}

/// The sound devices of one direction that a test connected, which are listed in place of the computer's.
#[cfg(feature = "testing")]
struct TestDevices(Mutex<Vec<SoundDevice>>);

#[cfg(feature = "testing")]
static TEST_OUTPUTS: TestDevices = TestDevices(Mutex::new(Vec::new()));
#[cfg(feature = "testing")]
static TEST_INPUTS: TestDevices = TestDevices(Mutex::new(Vec::new()));

#[cfg(feature = "testing")]
impl TestDevices {
    fn connected(&self) -> Vec<SoundDevice> {
        self.0.lock().map(|devices| devices.clone()).unwrap_or_default()
    }

    /// Connect these devices alone, each by its name and how many channels it has, the first the computer's default.
    fn connect(&self, devices: &[(&str, usize)]) {
        let connected = devices.iter().enumerate().map(|(place, (name, channels))| SoundDevice {
            id: place.to_string(),
            name: name.to_string(),
            channels: *channels,
            is_default: place == 0,
        });
        if let Ok(mut listed) = self.0.lock() {
            *listed = connected.collect();
        }
    }
}

/// Connect these sound outputs alone for the rest of a test's run, each by its name and how many outputs it has, the
/// first the computer's default: what is played through them is heard by no one.
#[cfg(feature = "testing")]
pub fn connect_test_outputs(outputs: &[(&str, usize)]) {
    TEST_OUTPUTS.connect(outputs);
}

/// Connect these sound inputs alone for the rest of a test's run, each by its name and how many inputs it has, the first
/// the computer's default.
#[cfg(feature = "testing")]
pub fn connect_test_inputs(inputs: &[(&str, usize)]) {
    TEST_INPUTS.connect(inputs);
}
