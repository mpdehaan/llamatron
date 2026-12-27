// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The MIDI device of the computer's that an instrument plays through, and the route its notes take to it.

use llamatron_backend::input::MOST_INPUTS;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_midi::MIN_CHANNEL;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::midi_devices::settings::{LATENCY, MIDI_CHANNEL, MIDI_DEVICE, NAME};
use llamatron_model::objects::midi_devices::MidiDevice;
use llamatron_synthesis::dsp::MILLISECONDS_A_SECOND;

use crate::constants::ports::INPUT_PORT_PREFIX;
use crate::realtime::timeline::TrackOutput;

/// The MIDI device that an instrument plays through; none where its engine is another one, or the device is not set up on
/// this computer.
pub(crate) fn midi_device_of<'a>(
    document: &'a Document,
    instrument: &Instrument,
) -> Option<&'a MidiDevice> {
    document.global().midi_devices().device(&instrument.played_device()?)
}

/// The MIDI output port of the MIDI device that an instrument plays through, by the port's name.
pub(crate) fn port_of(document: &Document, instrument: &Instrument) -> Option<String> {
    midi_device_of(document, instrument)?.own(&MIDI_DEVICE)
}

/// The route to a MIDI device: its port and channel, its latency, and the slot its audio input is heard in.
pub(crate) fn device_route(document: &Document, device: &MidiDevice) -> TrackOutput {
    let port = device.own(&MIDI_DEVICE).unwrap_or_default();
    TrackOutput {
        latency: latency_of(device),
        input: input_slot(document, device),
        ..TrackOutput::new(port, device.get(&MIDI_CHANNEL) - MIN_CHANNEL)
    }
}

/// How many seconds after a note is sent to a device it is heard.
pub(crate) fn latency_of(device: &MidiDevice) -> f64 {
    device.get(&LATENCY) as f64 / MILLISECONDS_A_SECOND
}

/// The slot of the engine a device's audio input is heard in: its place among the computer's devices that have one, so
/// that no edit of a song moves it; none for a device without one, and past the engine's slots.
pub(crate) fn input_slot(document: &Document, device: &MidiDevice) -> Option<usize> {
    let devices = document.global().midi_devices().devices();
    let mut heard = devices.iter().filter(|each| each.has_audio_input());
    let slot = heard.position(|each| each.get(&NAME) == device.get(&NAME));
    slot.filter(|slot| *slot < MOST_INPUTS)
}

/// The port of the slot an audio input is heard in.
pub(crate) fn input_port(slot: usize) -> String {
    format!("{INPUT_PORT_PREFIX} {slot}")
}
