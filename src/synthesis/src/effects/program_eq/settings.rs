// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Program EQ's settings as an object: its low band's frequency, boost and attenuation, its high band's frequency,
//! boost, bandwidth and attenuation, its shelf, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{Described, Entry, Layout};
use llamatron_core::editing::settings::Settings;
use llamatron_strings::synths;

use super::{
    constants, text, BANDWIDTH, HIGH_ATTEN, HIGH_BOOST, HIGH_FREQ, LOW_ATTEN, LOW_BOOST, LOW_FREQ,
    MIX, SHELF,
};
use crate::settings::part_heading;

#[derive(Clone, Debug, PartialEq)]
pub struct ProgramEqEffect {
    settings: Settings,
}

impl Described for ProgramEqEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    fn of(settings: Settings) -> ProgramEqEffect {
        ProgramEqEffect { settings }
    }

    fn layout() -> Layout<ProgramEqEffect> {
        let low = vec![
            Entry::of(&LOW_FREQ),
            Entry::of(&LOW_BOOST),
            Entry::of(&LOW_ATTEN),
            Entry::of(&MIX),
        ];
        let high = vec![
            Entry::of(&HIGH_FREQ),
            Entry::of(&HIGH_BOOST),
            Entry::of(&BANDWIDTH),
            Entry::of(&HIGH_ATTEN),
            Entry::of(&SHELF),
        ];
        Layout::columns(
            synths::MSG_FX_TAB,
            vec![(Some(text::MSG_LOW_HEADING), low), (Some(text::MSG_HIGH_HEADING), high)],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
