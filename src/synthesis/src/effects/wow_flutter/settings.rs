// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Wow & Flutter's settings as an object: its Machine, how much each of its movements sways the tape, whether its two
//! sides sway apart, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{constants, CATCHES, DRIFT, FLUTTER, MACHINE, MIX, SCRAPE, STEREO, UNEVEN, WOW};
use crate::constants::tabs;
use crate::dsp::tape_transport::{
    MotionAmounts, TransportRates, CASSETTE, HOME_REEL, PORTABLE, STUDIO_REEL,
};
use crate::registry::part_heading;
use crate::FULL_PERCENT;

/// The tape machine whose transport sways the sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TapeMachine {
    StudioReel,
    HomeReel,
    Cassette,
    Portable,
}

impl ClosedSet for TapeMachine {
    const ALL: &'static [TapeMachine] = &[
        TapeMachine::StudioReel,
        TapeMachine::HomeReel,
        TapeMachine::Cassette,
        TapeMachine::Portable,
    ];
    const WORDS: &'static [&'static str] =
        &[constants::STUDIO_REEL, constants::HOME_REEL, constants::CASSETTE, constants::PORTABLE];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl TapeMachine {
    /// How the machine's transport moves its tape.
    pub(crate) fn transport(self) -> &'static TransportRates {
        match self {
            TapeMachine::StudioReel => &STUDIO_REEL,
            TapeMachine::HomeReel => &HOME_REEL,
            TapeMachine::Cassette => &CASSETTE,
            TapeMachine::Portable => &PORTABLE,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct WowFlutterEffect {
    settings: Settings,
}

impl WowFlutterEffect {
    /// How much each of its movements sways the tape, each a share from 0 to 1.
    pub(crate) fn movement(&self) -> MotionAmounts {
        let share =
            |key: &Setting<WholeKind>| (self.get(key) as f64 / FULL_PERCENT as f64).clamp(0.0, 1.0);
        MotionAmounts {
            wow: share(&WOW),
            flutter: share(&FLUTTER),
            uneven: share(&UNEVEN),
            drift: share(&DRIFT),
            scrape: share(&SCRAPE),
            catches: share(&CATCHES),
        }
    }
}

impl HasSettings for WowFlutterEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for WowFlutterEffect {
    fn of(settings: Settings) -> WowFlutterEffect {
        WowFlutterEffect { settings }
    }

    fn layout() -> ObjectLayout<WowFlutterEffect> {
        let entries = vec![
            ObjectSetting::of(&MACHINE),
            ObjectSetting::of(&WOW),
            ObjectSetting::of(&FLUTTER),
            ObjectSetting::of(&UNEVEN),
            ObjectSetting::of(&DRIFT),
            ObjectSetting::of(&SCRAPE),
            ObjectSetting::of(&CATCHES),
            ObjectSetting::of(&STEREO),
            ObjectSetting::of(&MIX),
        ];
        ObjectLayout::column(tabs::FX, entries).with_last(&[STEREO.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
