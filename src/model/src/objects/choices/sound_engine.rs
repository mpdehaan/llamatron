// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What makes an instrument's sound, as the Instrument page's Engine field offers it.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;
use llamatron_synthesis::pictures::PicturePlan;

use crate::file::constants::file_format::SoundEngineWords;

/// What makes an instrument's sound: nothing, a MIDI port, the sampler, the built-in synth, another track's instrument
/// or a VST3 synth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundEngine {
    Off,
    Midi,
    Fluidsynth,
    Synth,
    OtherTrack,
    Plugin,
}

impl ClosedSet for SoundEngine {
    const ALL: &'static [SoundEngine] = &[
        SoundEngine::Off,
        SoundEngine::Midi,
        SoundEngine::Fluidsynth,
        SoundEngine::Synth,
        SoundEngine::OtherTrack,
        SoundEngine::Plugin,
    ];
    const WORDS: &'static [&'static str] = &[
        SoundEngineWords::OFF,
        SoundEngineWords::MIDI,
        SoundEngineWords::FLUIDSYNTH,
        SoundEngineWords::BUILT_IN,
        SoundEngineWords::OTHER_TRACK,
        SoundEngineWords::PLUGIN,
    ];
    const ORDER: PickerOrder = PickerOrder::ByNameAfter(SoundEngineWords::OFF);
}

/// Each engine's word and the name a page shows it by.
pub static SOUND_ENGINE_NAMES: &[(&str, &str)] = &[
    (SoundEngineWords::OFF, labels::MSG_OFF_ENGINE),
    (SoundEngineWords::MIDI, labels::MSG_MIDI_ENGINE),
    (SoundEngineWords::FLUIDSYNTH, labels::MSG_FLUIDSYNTH_ENGINE),
    (SoundEngineWords::BUILT_IN, labels::MSG_BUILT_IN_SYNTH_ENGINE),
    (SoundEngineWords::OTHER_TRACK, labels::MSG_OTHER_TRACK_ENGINE),
    (SoundEngineWords::PLUGIN, labels::MSG_PLUGIN_ENGINE),
];

impl SoundEngine {
    /// How the engine itself is drawn; the built-in synth by the pictures of its parts.
    pub const fn picture_plan(self) -> PicturePlan {
        match self {
            SoundEngine::Off => PicturePlan::Nothing(labels::MSG_OFF_ENGINE_NOT_DRAWN),
            SoundEngine::Midi => PicturePlan::Values(labels::MSG_MIDI_ENGINE_AS_VALUES),
            SoundEngine::Fluidsynth => PicturePlan::Values(labels::MSG_FLUIDSYNTH_ENGINE_AS_VALUES),
            SoundEngine::Synth => PicturePlan::Nothing(labels::MSG_BUILT_IN_SYNTH_ENGINE_NOT_DRAWN),
            SoundEngine::OtherTrack => {
                PicturePlan::Values(labels::MSG_OTHER_TRACK_ENGINE_AS_VALUES)
            }
            SoundEngine::Plugin => PicturePlan::Values(labels::MSG_PLUGIN_ENGINE_AS_VALUES),
        }
    }

    /// The heading over the settings the engine adds; None for an engine that adds none.
    pub fn heading(self) -> Option<&'static str> {
        match self {
            SoundEngine::Off => None,
            SoundEngine::Midi => Some(labels::MSG_MIDI_ENGINE_HEADING),
            SoundEngine::Fluidsynth => Some(labels::MSG_FLUIDSYNTH_ENGINE_HEADING),
            SoundEngine::Synth => Some(labels::MSG_BUILT_IN_SYNTH_ENGINE_HEADING),
            SoundEngine::OtherTrack => Some(labels::MSG_OTHER_TRACK_ENGINE_HEADING),
            SoundEngine::Plugin => Some(labels::MSG_PLUGIN_ENGINE_HEADING),
        }
    }
}
