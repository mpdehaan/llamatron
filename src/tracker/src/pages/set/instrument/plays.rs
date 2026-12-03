// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds an instrument's kind, its role and the engine that plays it.

use llamatron_backend::parts::synth::oscillators as oscillator_types;
use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::instrument_keys::HoldingTrack;
use llamatron_model::objects::song::Track;
use llamatron_names::file_format::{
    InstrumentKind, InstrumentRole, InstrumentSetting, TrackSetting, FLUIDSYNTH_DEVICE,
};
use llamatron_names::{page_names, spec};

use super::InstrumentEditor;
use crate::page_core::app::App;
use crate::playback::instrument_sound::Sound;

const ENGINES: &[&str] = &[
    spec::OFF,
    InstrumentKind::MIDI,
    page_names::FLUIDSYNTH,
    page_names::BUILT_IN_SYNTH,
];

const ENGINES_OF_A_TRACK: &[&str] = &[
    spec::OFF,
    InstrumentKind::MIDI,
    page_names::FLUIDSYNTH,
    page_names::BUILT_IN_SYNTH,
    InstrumentKind::OTHER_TRACK,
];

impl InstrumentEditor {
    /// The choices of the Engine field.
    pub(super) fn engines(&self) -> &'static [&'static str] {
        if self.is_held_by_a_track() {
            ENGINES_OF_A_TRACK
        } else {
            ENGINES
        }
    }

    /// The choices of the Engine field that cannot be chosen: FluidSynth, when it has no channels for the tracks that
    /// play this instrument.
    pub(super) fn unavailable_engines(&self, app: &App) -> Vec<String> {
        let song = app.document.song();
        let setlist = app.document.setlist();
        if !self.is_held_by_a_track() || song.can_play_fluidsynth(self.label(), setlist) {
            return Vec::new();
        }
        vec![page_names::FLUIDSYNTH.to_string()]
    }

    /// The other tracks of the song whose instruments this one could be used from.
    pub(super) fn tracks_to_use(&self, app: &App) -> Vec<String> {
        let song = app.document.song();
        let setlist = app.document.setlist();
        let mut names = Vec::new();
        for (track, _) in song.sounding_instruments() {
            if track != self.label() && song.can_use_instrument(self.label(), track, setlist) {
                names.push(track.to_string());
            }
        }
        names
    }

    /// A track that uses this instrument, which then cannot be used from another itself.
    pub(super) fn using_track(&self, app: &App) -> Option<String> {
        let song = app.document.song();
        let uses_this = |name: &&str| {
            *name != self.label() && song.instrument_owner(name) == Some(self.label())
        };
        song.track_names()
            .into_iter()
            .find(uses_this)
            .map(str::to_string)
    }

    pub(super) fn kind(instrument: &Instrument) -> String {
        instrument
            .stored_value(InstrumentSetting::KIND)
            .and_then(Data::as_str)
            .unwrap_or(InstrumentKind::MIDI)
            .to_string()
    }

    pub(super) fn role(&self, app: &App, instrument: &Instrument, sound: &Sound) -> String {
        if let Some(role) = instrument
            .stored_value(InstrumentSetting::ROLE)
            .and_then(Data::as_str)
        {
            return role.to_string();
        }
        let song = app.document.song();
        if let Some(held) = HoldingTrack::of_key(&self.name) {
            let role = if song.track(held.track).is_some_and(Track::is_drum) {
                spec::PERCUSSION
            } else {
                InstrumentRole::NORMAL
            };
            return role.to_string();
        }
        let tracks: Vec<bool> = song
            .tracks()
            .iter()
            .filter(|(_, track)| track.instrument_name().as_deref() == Some(self.name.as_str()))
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

    pub(super) fn engine_of(instrument: &Instrument) -> &'static str {
        let device = instrument
            .stored_value(InstrumentSetting::DEVICE)
            .and_then(Data::as_str);
        match Self::kind(instrument).as_str() {
            spec::OFF => spec::OFF,
            InstrumentKind::OTHER_TRACK => InstrumentKind::OTHER_TRACK,
            TrackSetting::BUILT_IN => page_names::BUILT_IN_SYNTH,
            _ if device == Some(FLUIDSYNTH_DEVICE) => page_names::FLUIDSYNTH,
            _ => InstrumentKind::MIDI,
        }
    }
}
