// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chorus's settings as an object: its Circuit; its Speed, Depth, Tone, Age and Width against the circuit's own;
//! and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{constants, AGE, CIRCUIT, DEPTH, MIX, SPEED, TONE, WIDTH};
use crate::constants::tabs;
use crate::registry::part_heading;
use crate::FULL_PERCENT;

/// The circuit whose lines, sweeps and mixing the chorus follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChorusCircuit {
    Ensemble1,
    Slow,
}

impl ClosedSet for ChorusCircuit {
    const ALL: &'static [ChorusCircuit] = &[ChorusCircuit::Ensemble1, ChorusCircuit::Slow];
    const WORDS: &'static [&'static str] = constants::CIRCUITS;
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// How far Speed moves the circuit's rates either way from its middle, in octaves: from half to double.
const SPEED_OCTAVES: f64 = 1.0;
/// What Tone multiplies every corner of the circuit's filters by at its lowest and at its highest, the circuit's own
/// in the middle: a corner of 10 kHz goes from 4 to 14 kHz.
const DARKEST: f64 = 0.4;
const BRIGHTEST: f64 = 1.4;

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

    /// What every corner of the circuit's filters is multiplied by: one at Tone's middle, gliding by equal ratios to
    /// the darkest at its lowest and the brightest at its highest.
    pub(crate) fn tone_factor(&self) -> f64 {
        let from_middle = self.share_of(&TONE) * 2.0 - 1.0;
        if from_middle < 0.0 {
            DARKEST.powf(-from_middle)
        } else {
            BRIGHTEST.powf(from_middle)
        }
    }

    /// What the circuit's hiss, the spread between its lines and its clocks' wander are multiplied by: one at Age's
    /// middle, none at its lowest, double at its highest.
    pub(crate) fn age_factor(&self) -> f64 {
        self.share_of(&AGE) * 2.0
    }

    /// Width as a share from 0, the copies alike on both sides, through a half, the circuit's own network, to 1,
    /// copies that leave the mono sum.
    pub(crate) fn width_share(&self) -> f64 {
        self.share_of(&WIDTH)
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
            ObjectSetting::of(&TONE),
            ObjectSetting::of(&AGE),
            ObjectSetting::of(&WIDTH),
            ObjectSetting::of(&MIX),
        ];
        ObjectLayout::column(tabs::FX, entries)
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
