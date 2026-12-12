// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Cut Filter's settings as an object: its low cut's and its high cut's frequency and slope. It is heard whole, so
//! it has no Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;
use llamatron_strings::synths;

use super::{constants, text, HIGH_FREQ, HIGH_SLOPE, LOW_FREQ, LOW_SLOPE};
use crate::registry::part_heading;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CutFilterEffect {
    settings: Settings,
}

impl HasSettings for CutFilterEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for CutFilterEffect {
    fn of(settings: Settings) -> CutFilterEffect {
        CutFilterEffect { settings }
    }

    fn layout() -> ObjectLayout<CutFilterEffect> {
        ObjectLayout::columns(
            synths::MSG_FX_TAB,
            vec![
                (
                    Some(text::MSG_LOW_HEADING),
                    vec![ObjectSetting::of(&LOW_FREQ), ObjectSetting::of(&LOW_SLOPE)],
                ),
                (
                    Some(text::MSG_HIGH_HEADING),
                    vec![ObjectSetting::of(&HIGH_FREQ), ObjectSetting::of(&HIGH_SLOPE)],
                ),
            ],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
