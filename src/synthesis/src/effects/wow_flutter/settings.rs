// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Wow & Flutter's settings as an object: its Machine, how much each of its movements sways the tape, whether its two
//! sides sway apart, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{Described, Entry, Layout};
use llamatron_core::editing::kinds::whole::Whole;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::Word;
use llamatron_strings::synths;

use super::{constants, CATCHES, DRIFT, FLUTTER, MACHINE, MIX, SCRAPE, STEREO, UNEVEN, WOW};
use crate::dsp::tape_transport::{Machine, Movement, CASSETTE, HOME_REEL, PORTABLE, STUDIO_REEL};
use crate::settings::part_heading;
use crate::FULL_PERCENT;

/// The tape machine whose transport sways the sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapeMachine {
    StudioReel,
    HomeReel,
    Cassette,
    Portable,
}

impl Word for TapeMachine {
    const ALL: &'static [TapeMachine] = &[
        TapeMachine::StudioReel,
        TapeMachine::HomeReel,
        TapeMachine::Cassette,
        TapeMachine::Portable,
    ];
    const WORDS: &'static [&'static str] =
        &[constants::STUDIO_REEL, constants::HOME_REEL, constants::CASSETTE, constants::PORTABLE];
}

impl TapeMachine {
    /// How the machine's transport moves its tape.
    pub fn transport(self) -> &'static Machine {
        match self {
            TapeMachine::StudioReel => &STUDIO_REEL,
            TapeMachine::HomeReel => &HOME_REEL,
            TapeMachine::Cassette => &CASSETTE,
            TapeMachine::Portable => &PORTABLE,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WowFlutterEffect {
    settings: Settings,
}

impl WowFlutterEffect {
    /// How much each of its movements sways the tape, each a share from 0 to 1.
    pub fn movement(&self) -> Movement {
        let share = |key: &SettingDeclaration<Whole>| {
            (self.get(key) as f64 / FULL_PERCENT as f64).clamp(0.0, 1.0)
        };
        Movement {
            wow: share(&WOW),
            flutter: share(&FLUTTER),
            uneven: share(&UNEVEN),
            drift: share(&DRIFT),
            scrape: share(&SCRAPE),
            catches: share(&CATCHES),
        }
    }
}

impl Described for WowFlutterEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    fn of(settings: Settings) -> WowFlutterEffect {
        WowFlutterEffect { settings }
    }

    fn layout() -> Layout<WowFlutterEffect> {
        let entries = vec![
            Entry::of(&MACHINE),
            Entry::of(&WOW),
            Entry::of(&FLUTTER),
            Entry::of(&UNEVEN),
            Entry::of(&DRIFT),
            Entry::of(&SCRAPE),
            Entry::of(&CATCHES),
            Entry::of(&STEREO),
            Entry::of(&MIX),
        ];
        Layout::column(synths::MSG_FX_TAB, entries)
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
