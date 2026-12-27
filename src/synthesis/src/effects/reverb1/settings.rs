// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reverb 1's settings as an object: its program, its decays, crossover, depth, pre-delay and diffusion, its two
//! switches, and its block's Mix. The chorus program does not reverberate, so it shows none of what only a reverb uses.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{
    constants, BASS, CROSSOVER, DECAY_OPTIMUM, DEPTH, DIFFUSION, MID, MIX, MODE_ENHANCE, PRE_DELAY,
    PROGRAM, TREBLE_DECAY,
};
use crate::constants::tabs;
use crate::registry::part_heading;

/// Reverb 1's programs: eight reverbs and a chorus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reverb1Program {
    SmallHall,
    VocalPlate,
    LargeHall,
    Chamber,
    PercussionPlate,
    SmallHall2,
    Room,
    ConstantPlate,
    Chorus,
}

impl ClosedSet for Reverb1Program {
    const ALL: &'static [Reverb1Program] = &[
        Reverb1Program::SmallHall,
        Reverb1Program::VocalPlate,
        Reverb1Program::LargeHall,
        Reverb1Program::Chamber,
        Reverb1Program::PercussionPlate,
        Reverb1Program::SmallHall2,
        Reverb1Program::Room,
        Reverb1Program::ConstantPlate,
        Reverb1Program::Chorus,
    ];
    const WORDS: &'static [&'static str] = &[
        constants::SMALL_HALL,
        constants::VOCAL_PLATE,
        constants::LARGE_HALL,
        constants::CHAMBER,
        constants::PERCUSSION_PLATE,
        constants::SMALL_HALL_2,
        constants::ROOM,
        constants::CONSTANT_PLATE,
        constants::CHORUS,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Reverb1Effect {
    settings: Settings,
}

impl Reverb1Effect {
    /// Whether its program reverberates, as every program but the chorus does.
    fn reverberates(&self) -> bool {
        self.get(&PROGRAM) != Reverb1Program::Chorus
    }
}

impl HasSettings for Reverb1Effect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for Reverb1Effect {
    fn of(settings: Settings) -> Reverb1Effect {
        Reverb1Effect { settings }
    }

    fn layout() -> ObjectLayout<Reverb1Effect> {
        let reverberating = Reverb1Effect::reverberates;
        let entries = vec![
            ObjectSetting::of(&PROGRAM),
            ObjectSetting::of(&BASS).when(reverberating),
            ObjectSetting::of(&MID).when(reverberating),
            ObjectSetting::of(&CROSSOVER).when(reverberating),
            ObjectSetting::of(&TREBLE_DECAY),
            ObjectSetting::of(&DEPTH),
            ObjectSetting::of(&PRE_DELAY),
            ObjectSetting::of(&DIFFUSION).when(reverberating),
            ObjectSetting::of(&MODE_ENHANCE).when(reverberating),
            ObjectSetting::of(&DECAY_OPTIMUM).when(reverberating),
            ObjectSetting::of(&MIX),
        ];
        ObjectLayout::column(tabs::FX, entries).with_last(&[MODE_ENHANCE.id(), DECAY_OPTIMUM.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
