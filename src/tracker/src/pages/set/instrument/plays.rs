// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds the engines an instrument cannot take now and the type of its track.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::track::TRACK_TYPE;
use llamatron_model::objects::track_type::TrackType;

use super::InstrumentEditor;
use crate::prelude::*;

impl InstrumentEditor {
    /// The choices of the Engine field that cannot be chosen: FluidSynth, when it has no channels for the tracks that
    /// play this instrument.
    pub(super) fn unavailable_engines(&self, app: &App) -> Vec<String> {
        if app.document.song().can_play_fluidsynth(self.label()) {
            return Vec::new();
        }
        vec![SoundEngine::Fluidsynth.word().to_string()]
    }

    /// The type of the instrument's track.
    pub(super) fn track_kind(&self, app: &App) -> TrackType {
        let track = app.document.song().track(self.label());
        track.map_or(TrackType::Normal, |track| track.get(&TRACK_TYPE))
    }
}
