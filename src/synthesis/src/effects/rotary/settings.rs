// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Rotary's settings as an object: its Speed and the drum's, how fast it changes speed, its amplifier's Drive, its
//! microphones' Distance and Width, the horn against the drum, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{
    constants, DrumSpeed, ACCELERATION, BALANCE, DISTANCE, DRIVE, DRUM_SPEED, MIX, SPEED, WIDTH,
};
use crate::constants::{spec, tabs};
use crate::registry::part_heading;

impl ClosedSet for DrumSpeed {
    const ALL: &'static [DrumSpeed] = &[DrumSpeed::WithHorn, DrumSpeed::Slow, DrumSpeed::Stopped];
    const WORDS: &'static [&'static str] =
        &[constants::WITH_HORN, constants::DRUM_SLOW, constants::DRUM_STOPPED];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RotaryEffect {
    settings: Settings,
}

impl HasSettings for RotaryEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for RotaryEffect {
    fn of(settings: Settings) -> RotaryEffect {
        RotaryEffect { settings }
    }

    fn layout() -> ObjectLayout<RotaryEffect> {
        let entries = vec![
            ObjectSetting::of(&SPEED),
            ObjectSetting::of(&DRUM_SPEED),
            ObjectSetting::of(&ACCELERATION),
            ObjectSetting::of(&DRIVE),
            ObjectSetting::of(&DISTANCE),
            ObjectSetting::of(&WIDTH),
            ObjectSetting::of(&BALANCE),
            ObjectSetting::of(&MIX),
        ];
        ObjectLayout::column(tabs::FX, entries).with_first(&[DRUM_SPEED.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::ROTARY)
    }
}
