// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What plays an instrument: its kind, whether it is normal or percussion, and its engine.

use llamatron_backend::parts::synth::oscillators as oscillator_types;
use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::schema::tables::file_format::{InstrumentSetting, FLUIDSYNTH_DEVICE};
use llamatron_names::file_format::{InstrumentKind, InstrumentRole, TrackSetting};
use llamatron_names::{page_names, spec};

use super::InstrumentEditor;
use crate::page_core::app::App;
use crate::playback::instrument_sound::Sound;

/// The engines the Engine tab offers, in order: off, an outside MIDI device, FluidSynth, the built-in synths.
pub(super) const ENGINES: &[&str] = &[
    spec::OFF,
    InstrumentKind::MIDI,
    page_names::FLUIDSYNTH,
    page_names::LLAMASYNTH,
];

impl InstrumentEditor {
    pub(super) fn kind(instrument: &Instrument) -> String {
        instrument
            .get_written(InstrumentSetting::KIND)
            .and_then(Data::as_str)
            .unwrap_or(InstrumentKind::MIDI)
            .to_string()
    }

    /// Whether the instrument is normal or percussion: as written, or as its tracks play it, or by its drum machine.
    pub(super) fn role(&self, app: &App, instrument: &Instrument, sound: &Sound) -> String {
        if let Some(role) = instrument
            .get_written(InstrumentSetting::ROLE)
            .and_then(Data::as_str)
        {
            return role.to_string();
        }
        let song = app.document.song();
        let tracks: Vec<bool> = song
            .tracks()
            .iter()
            .filter(|(_, track)| track.get_instrument_name().as_deref() == Some(self.name.as_str()))
            .map(|(_, track)| track.is_drum())
            .collect();
        if let Some(drum) = tracks.first() {
            return if *drum {
                spec::PERCUSSION
            } else {
                InstrumentRole::NORMAL
            }
            .to_string();
        }
        let plays = oscillator_types::plays(&sound.part_type(spec::OSCILLATORS));
        if Self::kind(instrument) == TrackSetting::BUILT_IN
            && plays == oscillator_types::Plays::Hits
        {
            return spec::PERCUSSION.to_string();
        }
        InstrumentRole::NORMAL.to_string()
    }

    /// The engine that plays an instrument, from its Kind and Device: off, an outside MIDI device, FluidSynth, or the
    /// built-in synths.
    pub(super) fn engine_of(instrument: &Instrument) -> &'static str {
        let device = instrument
            .get_written(InstrumentSetting::DEVICE)
            .and_then(Data::as_str);
        match Self::kind(instrument).as_str() {
            spec::OFF => spec::OFF,
            TrackSetting::BUILT_IN => page_names::LLAMASYNTH,
            _ if device == Some(FLUIDSYNTH_DEVICE) => page_names::FLUIDSYNTH,
            _ => InstrumentKind::MIDI,
        }
    }
}
