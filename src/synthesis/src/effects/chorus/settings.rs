// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chorus's settings as an object: its Circuit, its Speed and Depth against the circuit's own, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::synths;

use super::{constants, CIRCUIT, DEPTH, MIX, SPEED};
use crate::registry::part_heading;
use crate::FULL_PERCENT;

/// The circuit whose lines, sweeps and mixing the chorus follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChorusCircuit {
    StringEnsemble,
}

impl ClosedSet for ChorusCircuit {
    const ALL: &'static [ChorusCircuit] = &[ChorusCircuit::StringEnsemble];
    const WORDS: &'static [&'static str] = &[constants::STRING_ENSEMBLE];
}

/// How far Speed moves the circuit's rates either way from its middle, in octaves: from half to double.
const SPEED_OCTAVES: f64 = 1.0;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ChorusEffect {
    settings: Settings,
}

impl ChorusEffect {
    /// What the circuit's sweep rates are multiplied by: one at Speed's middle, half at its lowest, double at its
    /// highest.
    pub(crate) fn speed_factor(&self) -> f64 {
        let from_middle = self.share_of(&SPEED) * 2.0 - 1.0;
        (from_middle * SPEED_OCTAVES).exp2()
    }

    /// What the circuit's sweep sizes are multiplied by: one at Depth's middle, none at its lowest, double at its
    /// highest.
    pub(crate) fn depth_factor(&self) -> f64 {
        self.share_of(&DEPTH) * 2.0
    }

    /// A percent setting's value as a share from 0 to 1.
    fn share_of(&self, setting: &Setting<WholeKind>) -> f64 {
        (self.get(setting) as f64 / FULL_PERCENT as f64).clamp(0.0, 1.0)
    }
}

impl HasSettings for ChorusEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for ChorusEffect {
    fn of(settings: Settings) -> ChorusEffect {
        ChorusEffect { settings }
    }

    fn layout() -> ObjectLayout<ChorusEffect> {
        let entries = vec![
            ObjectSetting::of(&CIRCUIT),
            ObjectSetting::of(&SPEED),
            ObjectSetting::of(&DEPTH),
            ObjectSetting::of(&MIX),
        ];
        ObjectLayout::column(synths::MSG_FX_TAB, entries)
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
