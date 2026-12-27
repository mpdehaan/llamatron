// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the computer's MIDI devices: what their file saves and reads, which names they take, and which inputs of an
//! interface a device plays into.

use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::setting::SettingId;

use super::settings::{GAIN, LATENCY, MIDI_CHANNEL};
use super::*;
use crate::fields::field_edits::object_row;
use crate::objects::computer_devices::AUDIO_INPUTS;
use crate::objects::naming::NAME_LIMIT;

const BASS_SYNTH: &str = "Bass synth";
const LEAD_SYNTH: &str = "Lead synth";
const PORT: &str = "USB MIDI Port 1";
/// An interface with four inputs, which the tests list as connected.
const INTERFACE: &str = "Interface";
const INTERFACE_INPUTS: usize = 4;

/// The tests' interface, as what lists the computer's sound inputs gives it.
fn interface() -> Vec<ConnectedSoundDevice> {
    vec![ConnectedSoundDevice {
        id: INTERFACE.to_string(),
        name: INTERFACE.to_string(),
        own_name: INTERFACE.to_string(),
        channels: INTERFACE_INPUTS,
        is_default: true,
    }]
}

fn device(name: &str) -> MidiDevice {
    MidiDevice::new(name, Some(PORT.to_string())).expect("the device's settings")
}

/// A device on a stereo pair of the interface's inputs, every setting moved.
fn device_with_audio_input() -> MidiDevice {
    let (channel, latency, gain, second_pair) = (3, 12, -6, 3);
    let mut device = device(BASS_SYNTH);
    device.set(&MIDI_CHANNEL, Some(channel)).expect("a channel");
    device.set(&LATENCY, Some(latency)).expect("a latency");
    device.choose_audio_input(Some(INTERFACE.to_string())).expect("an interface");
    device.set(&FIRST_INPUT, Some(second_pair)).expect("an input");
    device.choose_inputs(Some(InputWidth::Stereo)).expect("two inputs");
    device.set(&GAIN, Some(gain)).expect("a gain");
    device
}

/// Some devices, saved in order.
fn devices(saved: &[MidiDevice]) -> MidiDevices {
    let mut devices = MidiDevices::default();
    for each in saved {
        devices.save(None, each.clone()).expect("the device is saved");
    }
    devices
}

fn row(device: &MidiDevice, setting: SettingId) -> ResolvedRow {
    object_row(device, &(), setting).expect("a setting of a device")
}

/// The labels of a field's choices.
fn offered(device: &MidiDevice, setting: SettingId) -> Vec<String> {
    let choices = row(device, setting).choices.expect("a list of choices");
    choices.into_iter().map(|choice| choice.label).collect()
}

#[test]
fn devices_read_back_from_their_file_as_they_were_saved() {
    let saved = devices(&[device_with_audio_input(), device(LEAD_SYNTH)]);
    let read = MidiDevices::read_text(&saved.to_text()).expect("the file reads back");
    assert_eq!(read, saved);
}

#[test]
fn a_file_with_no_devices_in_it_reads_as_none() {
    for text in [String::new(), MidiDevices::default().to_text()] {
        let read = MidiDevices::read_text(&text).expect("no devices");
        assert!(read.devices().is_empty(), "{text:?}");
    }
}

/// A file that is not a list of devices, each with a name of its own, is refused whole, so that none of it is lost.
#[test]
fn a_file_that_is_not_a_list_of_named_devices_is_refused() {
    let twice =
        "devices:\n- {name: Bass synth, midi_device: a}\n- {name: bass synth, midi_device: b}\n";
    let unnamed = "devices:\n- {midi_device: a}\n";
    for text in ["devices: 4\n", "- Bass synth\n", "devices: [4]\n", "a: [\n", twice, unnamed] {
        assert!(MidiDevices::read_text(text).is_err(), "{text:?}");
    }
}

/// A device takes a name of its own, compared without regard to case, and requires a MIDI device.
#[test]
fn a_device_is_saved_with_a_name_of_its_own_and_a_midi_device() {
    let mut set_up = devices(&[device(BASS_SYNTH)]);
    let before = set_up.clone();
    let without_port = MidiDevice::new(LEAD_SYNTH, None).expect("the device's settings");
    for refused in [device(BASS_SYNTH), device("bass SYNTH"), device(""), without_port] {
        assert!(set_up.save(None, refused.clone()).is_err(), "{refused:?}");
        assert_eq!(set_up, before);
    }
    let recased = "BASS synth";
    set_up.save(Some(BASS_SYNTH), device(recased)).expect("its own name in another case");
    set_up.save(None, device(LEAD_SYNTH)).expect("another device");
    assert_eq!(set_up.names(), [recased, LEAD_SYNTH]);
}

/// Where the file could not be read, the devices take no change, and each refusal says why.
#[test]
fn devices_whose_file_could_not_be_read_take_no_change() {
    let mut set_up = MidiDevices::unreadable("devices.yml", "not a list");
    assert!(set_up.save(None, device(BASS_SYNTH)).is_err());
    assert!(set_up.delete(BASS_SYNTH).is_err());
    let refusal = set_up.refusal().expect("why they cannot be changed");
    assert!(refusal.contains("devices.yml") && refusal.contains("not a list"), "{refusal}");
}

/// Mono offers each input of the interface and Stereo each pair, and Stereo takes the pair that the input was in.
#[test]
fn a_device_plays_into_one_input_or_a_pair() {
    AUDIO_INPUTS.list_with(interface);
    let mut plugged = device(BASS_SYNTH);
    plugged.choose_audio_input(Some(INTERFACE.to_string())).expect("an interface");
    let last = INTERFACE_INPUTS as i64;
    let each_input: Vec<String> = (1..=last).map(|input| input.to_string()).collect();
    assert_eq!(offered(&plugged, FIRST_INPUT.id()), each_input);
    plugged.set(&FIRST_INPUT, Some(last)).expect("the last input");
    plugged.choose_inputs(Some(InputWidth::Stereo)).expect("two inputs");
    assert_eq!(offered(&plugged, FIRST_INPUT.id()), ["1 & 2", "3 & 4"]);
    assert_eq!(plugged.get(&FIRST_INPUT), last - 1);
    assert!(plugged.fits_inputs(INTERFACE_INPUTS));
    assert!(!plugged.fits_inputs(INTERFACE_INPUTS - 1), "an interface with fewer inputs");
}

/// Audio input offers none beside the interfaces, and with none chosen the other audio settings cannot be changed.
#[test]
fn an_audio_input_can_be_none() {
    AUDIO_INPUTS.list_with(interface);
    let without = device(BASS_SYNTH);
    assert_eq!(offered(&without, AUDIO_INPUT.id()), ["(none)", INTERFACE]);
    for setting in [INPUTS.id(), GAIN.id()] {
        assert!(row(&without, setting).locked.is_some(), "{setting:?}");
        assert!(row(&device_with_audio_input(), setting).locked.is_none(), "{setting:?}");
    }
}

#[test]
fn a_devices_name_is_as_long_as_every_name_can_be() {
    assert_eq!(row(&device(BASS_SYNTH), NAME.id()).text_limit, NAME_LIMIT);
}
