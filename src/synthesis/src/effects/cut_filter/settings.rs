// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Cut Filter's settings as an object: its low cut's and its high cut's frequency and slope. It is heard whole, so
//! it has no Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{Described, Entry, Layout};
use llamatron_core::editing::settings::Settings;
use llamatron_strings::synths;

use super::{constants, text, HIGH_FREQ, HIGH_SLOPE, LOW_FREQ, LOW_SLOPE};
use crate::settings::part_heading;

#[derive(Clone, Debug, PartialEq)]
pub struct CutFilterEffect {
    settings: Settings,
}

impl Described for CutFilterEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    fn of(settings: Settings) -> CutFilterEffect {
        CutFilterEffect { settings }
    }

    fn layout() -> Layout<CutFilterEffect> {
        Layout::columns(
            synths::MSG_FX_TAB,
            vec![
                (Some(text::MSG_LOW_HEADING), vec![Entry::of(&LOW_FREQ), Entry::of(&LOW_SLOPE)]),
                (Some(text::MSG_HIGH_HEADING), vec![Entry::of(&HIGH_FREQ), Entry::of(&HIGH_SLOPE)]),
            ],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
