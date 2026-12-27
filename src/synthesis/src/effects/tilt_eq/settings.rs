// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Tilt EQ's settings as an object: how far it tips the spectrum, and around which frequency.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;

use super::{constants, PIVOT, TILT};
use crate::constants::tabs;
use crate::registry::part_heading;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TiltEqEffect {
    settings: Settings,
}

impl HasSettings for TiltEqEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for TiltEqEffect {
    fn of(settings: Settings) -> TiltEqEffect {
        TiltEqEffect { settings }
    }

    fn layout() -> ObjectLayout<TiltEqEffect> {
        let entries = vec![ObjectSetting::of(&TILT), ObjectSetting::of(&PIVOT)];
        ObjectLayout::column(tabs::FX, entries).with_first(&[PIVOT.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
