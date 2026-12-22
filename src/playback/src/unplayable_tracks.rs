// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tracks of a set that cannot play on this computer, counted for each reason: FluidSynth not installed, or a MIDI
//! device not connected.

use std::collections::BTreeMap;

use llamatron_document::Document;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::setlist::uses::counted;
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::{errors, fill, named};

use crate::offline::fluidsynth_installed;
use crate::realtime::backend::output_port_names;
use crate::realtime::transport::device_of;

/// A line for each reason that tracks of any song of the set cannot play, saying how many: FluidSynth's first, then
/// each device's by its name (3693, 3695, 3696 A, 3697 A); none where each track can.
pub fn unplayable_tracks(document: &Document) -> Vec<String> {
    let instruments = every_tracks_instrument(document.setlist());
    let on_fluidsynth = instruments.iter().filter(|held| held.uses_fluidsynth()).count();
    let mut lines = Vec::new();
    if on_fluidsynth > 0 && !fluidsynth_installed() {
        lines.push(counted(on_fluidsynth, errors::ERR_TRACKS_NEED_FLUIDSYNTH));
    }
    lines.extend(missing_device_counts(&instruments).into_iter().map(|(device, count)| {
        let line = counted(count, errors::ERR_TRACKS_NEED_DEVICE);
        named(&line, &[(fill::DEVICE, device.as_str().into())])
    }));
    lines
}

/// The instrument each track of each song plays through, one that several tracks share given for each of them.
fn every_tracks_instrument(setlist: &Setlist) -> Vec<&Instrument> {
    let songs = setlist.song_names().into_iter().filter_map(|name| setlist.song(name));
    let instruments = songs.flat_map(|song| {
        song.tracks().iter().filter_map(|track| song.track_instrument(track.id()))
    });
    instruments.collect()
}

/// How many of some tracks' instruments play through each MIDI device this computer does not list, by the device's name.
fn missing_device_counts(instruments: &[&Instrument]) -> BTreeMap<String, usize> {
    let connected = output_port_names();
    let devices = instruments.iter().filter_map(|held| device_of(held));
    let mut counts = BTreeMap::new();
    for device in devices.filter(|device| !connected.contains(device)) {
        *counts.entry(device).or_default() += 1;
    }
    counts
}
