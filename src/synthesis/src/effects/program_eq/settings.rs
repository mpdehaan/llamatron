// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Program EQ's settings as an object: its low band's frequency, boost and attenuation, its high band's frequency,
//! boost, bandwidth and attenuation, its shelf, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;

use super::{
    constants, text, BANDWIDTH, HIGH_ATTEN, HIGH_BOOST, HIGH_FREQ, LOW_ATTEN, LOW_BOOST, LOW_FREQ,
    MIX, SHELF,
};
use crate::constants::tabs;
use crate::registry::part_heading;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ProgramEqEffect {
    settings: Settings,
}

impl HasSettings for ProgramEqEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for ProgramEqEffect {
    fn of(settings: Settings) -> ProgramEqEffect {
        ProgramEqEffect { settings }
    }

    fn layout() -> ObjectLayout<ProgramEqEffect> {
        let low = vec![
            ObjectSetting::of(&LOW_FREQ),
            ObjectSetting::of(&LOW_BOOST),
            ObjectSetting::of(&LOW_ATTEN),
            ObjectSetting::of(&MIX),
        ];
        let high = vec![
            ObjectSetting::of(&HIGH_FREQ),
            ObjectSetting::of(&HIGH_BOOST),
            ObjectSetting::of(&BANDWIDTH),
            ObjectSetting::of(&HIGH_ATTEN),
            ObjectSetting::of(&SHELF),
        ];
        ObjectLayout::columns(
            tabs::FX,
            vec![(text::MSG_LOW_HEADING, low), (text::MSG_HIGH_HEADING, high)],
        )
        .with_first(&[HIGH_FREQ.id(), SHELF.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
