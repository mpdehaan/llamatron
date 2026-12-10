// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Rotary's settings as an object: its Speed and the drum's, how fast it changes speed, its amplifier's Drive, its
//! microphones' Distance and Width, the horn against the drum, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{Described, Entry, Layout};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::Word;
use llamatron_strings::synths;

use super::{
    constants, DrumSpeed, ACCELERATION, BALANCE, DISTANCE, DRIVE, DRUM_SPEED, MIX, SPEED, WIDTH,
};
use crate::constants::spec;
use crate::settings::part_heading;

impl Word for DrumSpeed {
    const ALL: &'static [DrumSpeed] = &[DrumSpeed::WithHorn, DrumSpeed::Slow, DrumSpeed::Stopped];
    const WORDS: &'static [&'static str] =
        &[constants::WITH_HORN, constants::DRUM_SLOW, constants::DRUM_STOPPED];
}

#[derive(Clone, Debug, PartialEq)]
pub struct RotaryEffect {
    settings: Settings,
}

impl Described for RotaryEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    fn of(settings: Settings) -> RotaryEffect {
        RotaryEffect { settings }
    }

    fn layout() -> Layout<RotaryEffect> {
        let entries = vec![
            Entry::of(&SPEED),
            Entry::of(&DRUM_SPEED),
            Entry::of(&ACCELERATION),
            Entry::of(&DRIVE),
            Entry::of(&DISTANCE),
            Entry::of(&WIDTH),
            Entry::of(&BALANCE),
            Entry::of(&MIX),
        ];
        Layout::column(synths::MSG_FX_TAB, entries)
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::ROTARY)
    }
}
