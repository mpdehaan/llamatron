// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shelf EQ's settings as an object: its low and its high shelf, each a frequency, a gain and a slope. It is heard
//! whole, so it has no Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::step::ListedNumber;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_strings::synths;

use super::{constants, text, HIGH_BAND, LOW_BAND};
use crate::registry::part_heading;

/// One shelf's keys: where it starts, in hertz, how far it lifts or cuts, in half decibels, and its slope, in decibels
/// an octave.
#[derive(Clone, Copy)]
pub(crate) struct ShelfBand {
    pub(crate) frequency: &'static SettingDeclaration<ListedNumber>,
    pub(crate) gain: &'static SettingDeclaration<WholeKind>,
    pub(crate) slope: &'static SettingDeclaration<ListedNumber>,
}

impl ShelfBand {
    /// The shelf's entries, in its column's order.
    fn entries(self) -> Vec<ObjectSetting<ShelfEqEffect>> {
        vec![
            ObjectSetting::of(self.frequency),
            ObjectSetting::of(self.gain),
            ObjectSetting::of(self.slope),
        ]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ShelfEqEffect {
    settings: Settings,
}

impl HasSettings for ShelfEqEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for ShelfEqEffect {
    fn of(settings: Settings) -> ShelfEqEffect {
        ShelfEqEffect { settings }
    }

    fn layout() -> ObjectLayout<ShelfEqEffect> {
        ObjectLayout::columns(
            synths::MSG_FX_TAB,
            vec![
                (Some(text::MSG_LOW_HEADING), LOW_BAND.entries()),
                (Some(text::MSG_HIGH_HEADING), HIGH_BAND.entries()),
            ],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
