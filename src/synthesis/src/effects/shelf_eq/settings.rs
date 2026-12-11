// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shelf EQ's settings as an object: its low and its high shelf, each a frequency, a gain and a slope. It is heard
//! whole, so it has no Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{Described, Entry, Layout};
use llamatron_core::editing::kinds::step::Step;
use llamatron_core::editing::kinds::whole::Whole;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_strings::synths;

use super::{constants, text, HIGH_BAND, LOW_BAND};
use crate::settings::part_heading;

/// One shelf's keys: where it starts, in hertz, how far it lifts or cuts, in half decibels, and its slope, in decibels
/// an octave.
#[derive(Clone, Copy)]
pub struct ShelfBand {
    pub frequency: &'static SettingDeclaration<Step>,
    pub gain: &'static SettingDeclaration<Whole>,
    pub slope: &'static SettingDeclaration<Step>,
}

impl ShelfBand {
    /// The shelf's entries, in its column's order.
    fn entries(self) -> Vec<Entry<ShelfEqEffect>> {
        vec![Entry::of(self.frequency), Entry::of(self.gain), Entry::of(self.slope)]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShelfEqEffect {
    settings: Settings,
}

impl Described for ShelfEqEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    fn of(settings: Settings) -> ShelfEqEffect {
        ShelfEqEffect { settings }
    }

    fn layout() -> Layout<ShelfEqEffect> {
        Layout::columns(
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
