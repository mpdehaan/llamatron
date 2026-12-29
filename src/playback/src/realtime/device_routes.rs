// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The MIDI device of the computer's that an instrument plays through, and the route its notes take to it.

use std::borrow::Cow;

use llamatron_backend::input::MOST_INPUTS;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_midi::MIN_CHANNEL;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::midi_devices::settings::{LATENCY, MIDI_CHANNEL, MIDI_DEVICE, NAME};
use llamatron_model::objects::midi_devices::MidiDevice;
use llamatron_synthesis::constants::systems::HAS_EXTERNAL_MIDI;
use llamatron_synthesis::dsp::MILLISECONDS_A_SECOND;

use crate::constants::ports::INPUT_PORT_PREFIX;
use crate::realtime::timeline::TrackOutput;

/// The MIDI device that an instrument plays through, as its track plays it; none where its engine is another one, the
/// device has no MIDI port on this computer, or the system has no external MIDI, so that the track is silent.
pub(crate) fn midi_device_of<'a>(
    document: &'a Document,
    instrument: &Instrument,
) -> Option<Cow<'a, MidiDevice>> {
    let plays_one = HAS_EXTERNAL_MIDI && instrument.plays_midi_device();
    let device = plays_one.then(|| instrument.midi_device(document.global().midi_devices()));
    device.filter(|device| device.own(&MIDI_DEVICE).is_some())
}

/// The MIDI output port of the MIDI device that an instrument plays through, by the port's name.
pub(crate) fn port_of(document: &Document, instrument: &Instrument) -> Option<String> {
    midi_device_of(document, instrument)?.own(&MIDI_DEVICE)
}

/// The route to the MIDI device that an instrument plays through: its port and channel, its latency, and the slot its
/// audio input is heard in; none where it plays through none.
pub(crate) fn device_route(document: &Document, instrument: &Instrument) -> Option<TrackOutput> {
    let device = midi_device_of(document, instrument)?;
    let port = device.own(&MIDI_DEVICE)?;
    Some(TrackOutput {
        latency: latency_of(&device),
        input: input_slot(document, instrument),
        ..TrackOutput::new(port, device.get(&MIDI_CHANNEL) - MIN_CHANNEL)
    })
}

/// How many seconds after a note is sent to a device it is heard.
pub(crate) fn latency_of(device: &MidiDevice) -> f64 {
    device.get(&LATENCY) as f64 / MILLISECONDS_A_SECOND
}

/// The slot of the engine that an instrument's audio input is heard in: its device's place among the computer's devices
/// that have one, so that no edit of a song moves it, then among those of the current song that have one only by their
/// track's changes; none for an instrument without one, and past the engine's slots.
pub(crate) fn input_slot(document: &Document, instrument: &Instrument) -> Option<usize> {
    let shown = heard_device(document, instrument)?;
    let devices = document.global().midi_devices().devices();
    let mut heard: Vec<HeardDevice<'_>> = devices
        .iter()
        .filter(|device| device.has_audio_input())
        .map(|device| HeardDevice::Named(device.get(&NAME)))
        .collect();
    let tracks = document.song().tracks();
    for device in tracks.iter().filter_map(|track| heard_device(document, track.own_instrument())) {
        if !heard.contains(&device) {
            heard.push(device);
        }
    }
    let slot = heard.iter().position(|device| *device == shown);
    slot.filter(|slot| *slot < MOST_INPUTS)
}

/// A device heard through an audio input, as it is told from the others: by the name its track names, or, where that
/// names none, by its settings, two tracks of the same settings playing one device.
#[derive(PartialEq)]
enum HeardDevice<'a> {
    Named(String),
    Unnamed(Cow<'a, MidiDevice>),
}

/// The device that an instrument is heard from through an audio input; none where it is heard from none.
fn heard_device<'a>(document: &'a Document, instrument: &Instrument) -> Option<HeardDevice<'a>> {
    let device = midi_device_of(document, instrument).filter(|device| device.has_audio_input())?;
    let named = instrument.played_device().map(HeardDevice::Named);
    Some(named.unwrap_or(HeardDevice::Unnamed(device)))
}

/// The port of the slot an audio input is heard in.
pub(crate) fn input_port(slot: usize) -> String {
    format!("{INPUT_PORT_PREFIX} {slot}")
}
