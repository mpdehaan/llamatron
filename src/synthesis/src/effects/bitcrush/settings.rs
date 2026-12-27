// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Bitcrush's settings as an object: its Bits, Dither and Rate, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;

use super::{constants, BITS, DITHER, MIX, RATE};
use crate::constants::tabs;
use crate::registry::part_heading;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BitcrushEffect {
    settings: Settings,
}

impl HasSettings for BitcrushEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for BitcrushEffect {
    fn of(settings: Settings) -> BitcrushEffect {
        BitcrushEffect { settings }
    }

    fn layout() -> ObjectLayout<BitcrushEffect> {
        let entries = vec![
            ObjectSetting::of(&BITS),
            ObjectSetting::of(&DITHER),
            ObjectSetting::of(&RATE),
            ObjectSetting::of(&MIX),
        ];
        ObjectLayout::column(tabs::FX, entries).with_first(&[RATE.id()]).with_last(&[DITHER.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
