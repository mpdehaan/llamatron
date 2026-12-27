// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shelf EQ's settings as an object: its low and its high shelf, each a frequency, a gain and a slope. It is heard
//! whole, so it has no Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;

use super::{constants, text, HIGH_BAND, LOW_BAND};
use crate::constants::tabs;
use crate::registry::part_heading;

/// One shelf's keys: where it starts, in hertz, how far it lifts or cuts, in half decibels, and its slope, in decibels
/// an octave.
#[derive(Clone, Copy)]
pub(crate) struct ShelfBand {
    pub(crate) frequency: &'static Setting<ListedNumberKind>,
    pub(crate) gain: &'static Setting<WholeKind>,
    pub(crate) slope: &'static Setting<ListedNumberKind>,
}

impl ShelfBand {
    /// The shelf's entries, in its file's order.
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
            tabs::FX,
            vec![
                (text::MSG_LOW_HEADING, LOW_BAND.entries()),
                (text::MSG_HIGH_HEADING, HIGH_BAND.entries()),
            ],
        )
        .with_last(&[LOW_BAND.gain.id(), HIGH_BAND.gain.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
