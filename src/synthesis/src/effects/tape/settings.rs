// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tape's settings as an object: its Drive, Speed and Bump, whether it is stereo, its service's Wow, Flutter, Asperity,
//! Hiss, Wear and Dropouts, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{Described, Entry, Layout};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::Word;
use llamatron_strings::synths;

use super::{
    constants, text, ASPERITY, BUMP, DRIVE, DROPOUTS, FLUTTER, HISS, MIX, SPEED, STEREO, WEAR, WOW,
};
use crate::settings::part_heading;

/// How fast the tape runs, in inches a second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapeSpeed {
    Slow,
    Middle,
    Fast,
}

impl Word for TapeSpeed {
    const ALL: &'static [TapeSpeed] = &[TapeSpeed::Slow, TapeSpeed::Middle, TapeSpeed::Fast];
    const WORDS: &'static [&'static str] =
        &[constants::IPS_7, constants::IPS_15, constants::IPS_30];
}

#[derive(Clone, Debug, PartialEq)]
pub struct TapeEffect {
    settings: Settings,
}

impl Described for TapeEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    fn of(settings: Settings) -> TapeEffect {
        TapeEffect { settings }
    }

    fn layout() -> Layout<TapeEffect> {
        let machine = vec![
            Entry::of(&DRIVE),
            Entry::of(&SPEED),
            Entry::of(&BUMP),
            Entry::of(&STEREO),
            Entry::of(&MIX),
        ];
        let service = vec![
            Entry::of(&WOW),
            Entry::of(&FLUTTER),
            Entry::of(&ASPERITY),
            Entry::of(&HISS),
            Entry::of(&WEAR),
            Entry::of(&DROPOUTS),
        ];
        Layout::columns(
            synths::MSG_FX_TAB,
            vec![(None, machine), (Some(text::MSG_SERVICE_HEADING), service)],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
