// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tracks of a set that cannot play or be heard on this computer, counted for each reason: FluidSynth not installed,
//! a MIDI device not set up, or one not connected, or its audio input not.

use std::collections::{BTreeMap, BTreeSet};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::objects::computer_devices::ConnectedSoundDevice;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::midi_devices::settings::AUDIO_INPUT;
use llamatron_model::objects::midi_devices::MidiDevice;
use llamatron_model::objects::setlist::uses::counted;
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::{errors, fill, midi_devices, named};

use crate::offline::fluidsynth_installed;
use crate::realtime::backend::output_port_names;
use crate::realtime::device_routes::{midi_device_of, port_of};
use crate::realtime::heard_inputs::device_input;
use crate::realtime::sound_devices::connected_inputs;

/// A line for each reason that tracks of any song of the set cannot play, saying how many: FluidSynth's first, then
/// each device's that is not set up and each device's that is not connected, by its name (3693, 3695, 3696 A, 3697 A);
/// none where each track can.
pub fn unplayable_tracks(document: &Document) -> Vec<String> {
    let instruments = every_tracks_instrument(document.setlist());
    let on_fluidsynth = instruments.iter().filter(|held| held.uses_fluidsynth()).count();
    let mut lines = Vec::new();
    if on_fluidsynth > 0 && !fluidsynth_installed() {
        lines.push(counted(on_fluidsynth, errors::ERR_TRACKS_NEED_FLUIDSYNTH));
    }
    let not_set_up = instruments
        .iter()
        .filter(|held| midi_device_of(document, held).is_none())
        .filter_map(|held| held.played_device());
    lines.extend(device_lines(not_set_up, errors::ERR_TRACKS_NEED_SETUP));
    let connected = output_port_names();
    let not_connected = instruments
        .iter()
        .filter_map(|held| port_of(document, held))
        .filter(|port| !connected.contains(port));
    lines.extend(device_lines(not_connected, errors::ERR_TRACKS_NEED_DEVICE));
    let interfaces = connected_inputs();
    let not_heard = instruments
        .iter()
        .filter_map(|held| missing_input(&*midi_device_of(document, held)?, &interfaces));
    lines.extend(device_lines(not_heard, midi_devices::ERR_TRACKS_NEED_AUDIO_INPUT));
    lines
}

/// The audio input of a device that is not connected, or that lacks the inputs the device plays into, by its name; none
/// where the device is heard, or has none.
fn missing_input(device: &MidiDevice, connected: &[ConnectedSoundDevice]) -> Option<String> {
    device.own(&AUDIO_INPUT).filter(|_| device_input(device, connected).is_none())
}

/// The audio inputs of a document's current song that are missing, a line for each device that plays into one.
pub fn missing_inputs(document: &Document) -> Vec<String> {
    let connected = connected_inputs();
    let song = document.song();
    let missing: BTreeSet<String> = song
        .track_ids()
        .into_iter()
        .filter_map(|track| {
            let device = midi_device_of(document, song.track_instrument(track)?)?;
            missing_input(&device, &connected)
        })
        .collect();
    let line = |interface: String| {
        named(midi_devices::ERR_INPUT_NOT_CONNECTED, &[(fill::DEVICE, interface.into())])
    };
    missing.into_iter().map(line).collect()
}

/// The instrument each track of each song plays through, one that several tracks share given for each of them.
fn every_tracks_instrument(setlist: &Setlist) -> Vec<&Instrument> {
    let songs = setlist.song_names().into_iter().filter_map(|name| setlist.song(name));
    let instruments = songs.flat_map(|song| {
        song.tracks().iter().filter_map(|track| song.track_instrument(track.id()))
    });
    instruments.collect()
}

/// A line for each of the devices that tracks cannot play through, given once a track, by its name: how many tracks it
/// is, in the words for one and for more.
fn device_lines(
    devices: impl Iterator<Item = String>,
    words: &'static [&'static str],
) -> Vec<String> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for device in devices {
        *counts.entry(device).or_default() += 1;
    }
    let line = |(device, count): (String, usize)| {
        named(&counted(count, words), &[(fill::DEVICE, device.as_str().into())])
    };
    counts.into_iter().map(line).collect()
}
