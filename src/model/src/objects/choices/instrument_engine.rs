// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What makes an instrument's sound, as the Instrument page's Engine field offers it.

use llamatron_strings::labels;

use crate::file::constants::file_format;
use crate::objects::named_choice::NamedChoice;

/// What makes an instrument's sound: nothing, a MIDI port, the sampler, the built-in synth or another track's instrument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstrumentEngine {
    Off,
    Midi,
    Fluidsynth,
    Synth,
    OtherTrack,
}

impl NamedChoice for InstrumentEngine {
    fn every() -> &'static [InstrumentEngine] {
        &[
            InstrumentEngine::Off,
            InstrumentEngine::Midi,
            InstrumentEngine::Fluidsynth,
            InstrumentEngine::Synth,
            InstrumentEngine::OtherTrack,
        ]
    }

    fn word(self) -> &'static str {
        match self {
            InstrumentEngine::Off => file_format::InstrumentKind::OFF,
            InstrumentEngine::Midi => file_format::InstrumentKind::MIDI,
            InstrumentEngine::Fluidsynth => crate::objects::choices::constants::pages::FLUIDSYNTH,
            InstrumentEngine::Synth => crate::objects::choices::constants::pages::BUILT_IN_SYNTH,
            InstrumentEngine::OtherTrack => file_format::InstrumentKind::OTHER_TRACK,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            InstrumentEngine::Off => labels::MSG_OFF_ENGINE,
            InstrumentEngine::Midi => labels::MSG_MIDI_ENGINE,
            InstrumentEngine::Fluidsynth => labels::MSG_FLUIDSYNTH_ENGINE,
            InstrumentEngine::Synth => labels::MSG_BUILT_IN_SYNTH_ENGINE,
            InstrumentEngine::OtherTrack => labels::MSG_OTHER_TRACK_ENGINE,
        }
    }
}

impl InstrumentEngine {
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
