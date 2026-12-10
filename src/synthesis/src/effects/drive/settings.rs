// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drive's settings as an object: its Curve and Amount, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{Described, Entry, Layout};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::Word;
use llamatron_strings::synths;

use super::{Curve, AMOUNT, CURVE, MIX};
use crate::constants::spec;
use crate::settings::part_heading;

impl Word for Curve {
    const ALL: &'static [Curve] =
        &[Curve::Soft, Curve::Warm, Curve::Hard, Curve::Fold, Curve::Wrap];
    const WORDS: &'static [&'static str] =
        &[spec::SOFT, spec::WARM, spec::HARD, spec::FOLD, spec::WRAP];
}

#[derive(Clone, Debug, PartialEq)]
pub struct DriveEffect {
    settings: Settings,
}

impl Described for DriveEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    fn of(settings: Settings) -> DriveEffect {
        DriveEffect { settings }
    }

    fn layout() -> Layout<DriveEffect> {
        Layout::column(
            synths::MSG_FX_TAB,
            vec![Entry::of(&CURVE), Entry::of(&AMOUNT), Entry::of(&MIX)],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::DRIVE_EFFECT)
    }
}
