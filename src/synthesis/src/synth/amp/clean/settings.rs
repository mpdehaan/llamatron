// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Clean amp's settings as an object: its Response and its Character, set only in the file, so that it draws no
//! rows of its own.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;
use llamatron_core::units::share;

use super::{AMP_CHARACTER, RESPONSE};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::amp::{amp_layout, AmpCircuit, CompiledAmp};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CleanAmp {
    settings: Settings,
}

impl CleanAmp {
    /// The Amp as the voice, or a mixer holding it open, plays it.
    pub(crate) fn compiled(&self) -> CompiledAmp {
        CompiledAmp::of(
            AmpCircuit::Clean,
            share(self.get(&RESPONSE)),
            0.0,
            share(self.get(&AMP_CHARACTER)),
        )
    }
}

impl HasSettings for CleanAmp {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for CleanAmp {
    fn of(settings: Settings) -> CleanAmp {
        CleanAmp { settings }
    }

    fn layout() -> ObjectLayout<CleanAmp> {
        amp_layout(vec![ObjectSetting::of(&RESPONSE), ObjectSetting::of(&AMP_CHARACTER)])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::CLEAN)
    }
}
