// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What makes an instrument's sound, as the Instrument page's Engine field offers it.

use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::file::constants::file_format;

/// What makes an instrument's sound: nothing, a MIDI port, the sampler, the built-in synth or another track's instrument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstrumentEngine {
    Off,
    Midi,
    Fluidsynth,
    Synth,
    OtherTrack,
}

impl ClosedSet for InstrumentEngine {
    const ALL: &'static [InstrumentEngine] = &[
        InstrumentEngine::Off,
        InstrumentEngine::Midi,
        InstrumentEngine::Fluidsynth,
        InstrumentEngine::Synth,
        InstrumentEngine::OtherTrack,
    ];
    const WORDS: &'static [&'static str] = &[
        file_format::InstrumentKind::OFF,
        file_format::InstrumentKind::MIDI,
        crate::objects::choices::constants::pages::FLUIDSYNTH,
        crate::objects::choices::constants::pages::BUILT_IN_SYNTH,
        file_format::InstrumentKind::OTHER_TRACK,
    ];
}

impl InstrumentEngine {
    /// The name a page shows the value by.
    pub fn shown_name(self) -> &'static str {
        match self {
            InstrumentEngine::Off => labels::MSG_OFF_ENGINE,
            InstrumentEngine::Midi => labels::MSG_MIDI_ENGINE,
            InstrumentEngine::Fluidsynth => labels::MSG_FLUIDSYNTH_ENGINE,
            InstrumentEngine::Synth => labels::MSG_BUILT_IN_SYNTH_ENGINE,
            InstrumentEngine::OtherTrack => labels::MSG_OTHER_TRACK_ENGINE,
        }
    }

    /// The heading over the settings the engine adds; None for an engine that adds none.
    pub fn heading(self) -> Option<&'static str> {
        match self {
            InstrumentEngine::Off => None,
            InstrumentEngine::Midi => Some(labels::MSG_MIDI_ENGINE_HEADING),
            InstrumentEngine::Fluidsynth => Some(labels::MSG_FLUIDSYNTH_ENGINE_HEADING),
            InstrumentEngine::Synth => Some(labels::MSG_BUILT_IN_SYNTH_ENGINE_HEADING),
            InstrumentEngine::OtherTrack => Some(labels::MSG_OTHER_TRACK_ENGINE_HEADING),
        }
    }
}
