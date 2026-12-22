// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A preset: a name and the whole sound it stands for, declared in its synth's own folder; and the parts many presets
//! share.

use llamatron_core::data::Data;

use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::synth::sound::SynthSound;
use crate::PartConfig;

/// A part that is not there, and the settings of a sound many presets hold: no envelopes, no filter and a clean Amp.
pub(crate) const NO_PART: PartConfig =
    PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::NONE))]);
pub(crate) const NO_ENVELOPES: (&str, PartConfig) =
    (spec::ENVELOPES, PartConfig::List(&[NO_PART, NO_PART, NO_PART]));
pub(crate) const NO_FILTER: (&str, PartConfig) = (SoundWords::FILTER, NO_PART);
pub(crate) const CLEAN_AMP: (&str, PartConfig) =
    (spec::AMP, PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::CLEAN))]));

/// A named sound of a synth: its name, the heading its picker lists it under where the synth's presets stand in
/// groups, and its whole sound as the set's file writes one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundPreset {
    name: &'static str,
    heading: Option<&'static str>,
    sound: PartConfig,
}

impl SoundPreset {
    /// A preset by its name and its sound.
    pub(crate) const fn new(name: &'static str, sound: PartConfig) -> SoundPreset {
        SoundPreset { name, heading: None, sound }
    }

    /// The preset, listed under a heading.
    pub(crate) const fn under(self, heading: &'static str) -> SoundPreset {
        SoundPreset { heading: Some(heading), ..self }
    }

    /// Its name.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The heading its picker lists it under.
    pub fn heading(&self) -> Option<&'static str> {
        self.heading
    }

    /// Its sound as data, as a set's file writes one.
    pub fn to_data(&self) -> Data {
        self.sound.to_data()
    }

    /// Its sound.
    pub fn sound(&self) -> SynthSound {
        SynthSound::from_data(&self.to_data())
    }
}
