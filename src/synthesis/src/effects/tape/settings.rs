// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tape's settings as an object: its Drive, Speed and Bump, whether it is stereo, its service's Wow, Flutter, Asperity,
//! Hiss, Wear and Dropouts, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{
    constants, text, ASPERITY, BUMP, DRIVE, DROPOUTS, FLUTTER, HISS, MIX, SPEED, STEREO, WEAR, WOW,
};
use crate::constants::tabs;
use crate::registry::part_heading;

/// How fast the tape runs, in inches a second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TapeSpeed {
    Slow,
    Middle,
    Fast,
}

impl ClosedSet for TapeSpeed {
    const ALL: &'static [TapeSpeed] = &[TapeSpeed::Slow, TapeSpeed::Middle, TapeSpeed::Fast];
    const WORDS: &'static [&'static str] =
        &[constants::IPS_7, constants::IPS_15, constants::IPS_30];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TapeEffect {
    settings: Settings,
}

impl HasSettings for TapeEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for TapeEffect {
    fn of(settings: Settings) -> TapeEffect {
        TapeEffect { settings }
    }

    fn layout() -> ObjectLayout<TapeEffect> {
        let machine = vec![
            ObjectSetting::of(&DRIVE),
            ObjectSetting::of(&SPEED),
            ObjectSetting::of(&BUMP),
            ObjectSetting::of(&STEREO),
            ObjectSetting::of(&MIX),
        ];
        let service = vec![
            ObjectSetting::of(&WOW),
            ObjectSetting::of(&FLUTTER),
            ObjectSetting::of(&ASPERITY),
            ObjectSetting::of(&HISS),
            ObjectSetting::of(&WEAR),
            ObjectSetting::of(&DROPOUTS),
        ];
        ObjectLayout::columns(
            tabs::FX,
            vec![(text::MSG_MACHINE_HEADING, machine), (text::MSG_SERVICE_HEADING, service)],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
