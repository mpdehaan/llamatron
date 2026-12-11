// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds an instrument's kind, its role and the engine that plays it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::{
    InstrumentKind, InstrumentRole, TrackWords, FLUIDSYNTH_DEVICE,
};
use llamatron_model::objects::instrument::{Instrument, DEVICE, KIND, ROLE};
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_type::TrackType;
use llamatron_synthesis::constants::spec;

use super::InstrumentEditor;
use crate::constants::spec::PERCUSSION;
use crate::prelude::*;

/// The choices of the Engine field.
pub(super) const ENGINES: &[&str] = &[
    spec::OFF,
    InstrumentKind::MIDI,
    llamatron_model::objects::choices::constants::pages::FLUIDSYNTH,
    llamatron_model::objects::choices::constants::pages::BUILT_IN_SYNTH,
    InstrumentKind::OTHER_TRACK,
];

impl InstrumentEditor {
    /// The choices of the Engine field that cannot be chosen: FluidSynth, when it has no channels for the tracks that
    /// play this instrument.
    pub(super) fn unavailable_engines(&self, app: &App) -> Vec<String> {
        if app.document.song().can_play_fluidsynth(self.label()) {
            return Vec::new();
        }
        vec![llamatron_model::objects::choices::constants::pages::FLUIDSYNTH.to_string()]
    }

    /// The other tracks of the song whose instruments this one could be used from.
    pub(super) fn tracks_to_use(&self, app: &App) -> Vec<String> {
        let song = app.document.song();
        let mut names = Vec::new();
        for (track, _) in song.sounding_instruments() {
            if track != self.label() && song.can_use_instrument(self.label(), track) {
                names.push(track.to_string());
            }
        }
        names
    }

    /// A track that uses this instrument, which then cannot be used from another itself.
    pub(super) fn using_track(&self, app: &App) -> Option<String> {
        let song = app.document.song();
        let uses_this = |name: &&str| {
            *name != self.label() && song.instrument_owner(name).as_deref() == Some(self.label())
        };
        song.track_names().into_iter().find(uses_this).map(str::to_string)
    }

    /// Whether the instrument plays drums or notes: as it says, or else as its track does.
    pub(super) fn role(&self, app: &App, instrument: &Instrument) -> String {
        if let Some(role) = instrument.own(&ROLE) {
            return role.to_string();
        }
        let track = app.document.song().track(self.label());
        let role =
            if track.is_some_and(Track::is_drum) { PERCUSSION } else { InstrumentRole::NORMAL };
        role.to_string()
    }

    /// The kind of track the instrument is for: a kit's, or else as its role says.
    pub(super) fn track_kind(&self, app: &App, instrument: &Instrument) -> TrackType {
        let track = app.document.song().track(self.label());
        if track.map(Track::kind) == Some(TrackType::Kit) {
            return TrackType::Kit;
        }
        if self.role(app, instrument) == PERCUSSION {
            TrackType::Drum
        } else {
            TrackType::Normal
        }
    }

    pub(super) fn engine_of(instrument: &Instrument) -> &'static str {
        let device = instrument.own(&DEVICE);
        let device = device.as_deref();
        match instrument.get(&KIND) {
            spec::OFF => spec::OFF,
            InstrumentKind::OTHER_TRACK => InstrumentKind::OTHER_TRACK,
            TrackWords::BUILT_IN => {
                llamatron_model::objects::choices::constants::pages::BUILT_IN_SYNTH
            }
            _ if device == Some(FLUIDSYNTH_DEVICE) => {
                llamatron_model::objects::choices::constants::pages::FLUIDSYNTH
            }
            _ => InstrumentKind::MIDI,
        }
    }
}
