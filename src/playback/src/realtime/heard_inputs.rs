// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The audio inputs that a song's MIDI devices come back through: which are heard now, each in the slot of the engine its
//! device has, and at what level.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use llamatron_backend::protocol::answers::InputProblem;
use llamatron_backend::protocol::live::{PlayedDevice, PlayedInput};
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::objects::computer_devices::ConnectedSoundDevice;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::{Instrument, PAN};
use llamatron_model::objects::midi_devices::settings::{
    FIRST_INPUT, GAIN, INPUTS, MIDI_DEVICE, NAME,
};
use llamatron_model::objects::midi_devices::MidiDevice;
use llamatron_strings::{fill, midi_devices, named};
use llamatron_synthesis::dsp::{DECIBELS_A_DECADE, DECIBEL_BASE, PERCENT};
use llamatron_synthesis::instrument_spec::CENTER_PAN;

use crate::engine_setup::instrument_key;
use crate::realtime::device_routes::{input_slot, latency_of, midi_device_of};
use crate::realtime::sound_devices::connected_inputs;

/// How often the computer is asked which interfaces are connected while the song has a device with an audio input, so
/// that one plugged in again is heard again.
const LOOK_EVERY: Duration = Duration::from_secs(1);

/// An audio input that is heard: the slot of the engine it plays in, how many seconds after a note is sent it is heard,
/// and the input itself.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HeardInput {
    pub(crate) slot: usize,
    pub(crate) latency: f64,
    pub(crate) input: PlayedInput,
}

/// The interfaces connected, as last looked at.
#[derive(Default)]
pub(crate) struct InterfaceList {
    looked: Option<Instant>,
    connected: Vec<ConnectedSoundDevice>,
}

impl InterfaceList {
    /// The interfaces connected, looked at again where the last look was a while ago, and whether it was.
    pub(crate) fn look(&mut self) -> (&[ConnectedSoundDevice], bool) {
        let is_due = self.looked.is_none_or(|looked| looked.elapsed() >= LOOK_EVERY);
        if is_due {
            self.looked = Some(Instant::now());
            self.connected = connected_inputs();
        }
        (&self.connected, is_due)
    }

    /// Look at the interfaces again the next time they are asked for, as when one has gone.
    pub(crate) fn forget(&mut self) {
        self.looked = None;
    }
}

/// A track heard through an audio input: the track, the instrument it plays through, and the instrument's MIDI device.
struct HeardTrack<'a> {
    track: TrackId,
    instrument: &'a Instrument,
    device: Cow<'a, MidiDevice>,
}

/// The tracks of a document's current song that are heard through an audio input, in their order.
fn heard_tracks(document: &Document) -> Vec<HeardTrack<'_>> {
    let song = document.song();
    let heard = |track| {
        let instrument = song.track_instrument(track)?;
        let device = midi_device_of(document, instrument).filter(|each| each.has_audio_input())?;
        Some(HeardTrack { track, instrument, device })
    };
    song.track_ids().into_iter().filter_map(heard).collect()
}

/// Whether some track of a document's current song is heard through an audio input.
pub fn has_heard_inputs(document: &Document) -> bool {
    !heard_tracks(document).is_empty()
}

/// The names of the devices that a document's current song is heard from through an audio input, in the tracks' order,
/// one with no name by its MIDI port's.
pub fn heard_device_names(document: &Document) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for HeardTrack { device, .. } in heard_tracks(document) {
        let name = device.own(&NAME).or_else(|| device.own(&MIDI_DEVICE)).unwrap_or_default();
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// The audio inputs of a document's current song that are connected, in the order of their slots, each silent where every
/// track that plays through its device is heard as muted and none plays the instrument listened to, by its key.
pub(crate) fn heard_inputs(
    document: &Document,
    connected: &[ConnectedSoundDevice],
    listened: Option<&str>,
) -> Vec<HeardInput> {
    let mut inputs: BTreeMap<usize, HeardInput> = BTreeMap::new();
    for HeardTrack { track, instrument, device } in heard_tracks(document) {
        let Some(slot) = input_slot(document, instrument) else { continue };
        let Some(input) = device_input(&device, connected) else { continue };
        let is_listened_to =
            listened.is_some() && instrument_key(document, track).as_deref() == listened;
        let is_silent = document.song().is_heard_as_muted(track) && !is_listened_to;
        let level = if is_silent { 0.0 } else { input.level };
        let pan = instrument.get(&PAN) as f64 / PERCENT;
        let input = PlayedInput { level, pan, ..input };
        let latency = latency_of(&device);
        let heard = inputs.entry(slot).or_insert(HeardInput { slot, latency, input });
        heard.input.level = heard.input.level.max(level);
    }
    inputs.into_values().collect()
}

/// What is wrong with an audio input, in the words a person is told.
pub(crate) fn input_problem_text(problem: InputProblem) -> String {
    match problem {
        InputProblem::NotOpened(text) | InputProblem::Silent(text) => text,
        InputProblem::Lost(interface) => {
            named(midi_devices::ERR_INPUT_LOST, &[(fill::DEVICE, interface.as_str().into())])
        }
    }
}

/// The audio input of a device at its Gain, in the center; none where its interface is not connected or does not have
/// the inputs chosen.
pub(crate) fn device_input(
    device: &MidiDevice,
    connected: &[ConnectedSoundDevice],
) -> Option<PlayedInput> {
    let interface = device.interface_among(connected)?;
    let first = usize::try_from(device.get(&FIRST_INPUT) - 1).ok()?;
    device.fits_inputs(interface.channels).then(|| PlayedInput {
        device: PlayedDevice { id: interface.id.clone(), name: interface.name.clone() },
        first,
        count: device.get(&INPUTS).channels(),
        level: DECIBEL_BASE.powf(device.get(&GAIN) as f64 / DECIBELS_A_DECADE),
        pan: CENTER_PAN as f64 / PERCENT,
    })
}
