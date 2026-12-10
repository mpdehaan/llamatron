// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reverb 1's settings as an object: its program, its decays, crossover, depth, pre-delay and diffusion, its two
//! switches, and its block's Mix. The chorus program does not reverberate, so it shows none of what only a reverb uses.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{Described, Entry, Layout};
use llamatron_core::editing::settings::Settings;
use llamatron_strings::synths;

use super::{
    constants, BASS, CROSSOVER, DECAY_OPTIMUM, DEPTH, DIFFUSION, MID, MIX, MODE_ENHANCE, PRE_DELAY,
    PROGRAM, TREBLE_DECAY,
};
use crate::settings::part_heading;

#[derive(Clone, Debug, PartialEq)]
pub struct Reverb1Effect {
    settings: Settings,
}

impl Reverb1Effect {
    /// Whether its program reverberates, as every program but the chorus does.
    fn reverberates(&self) -> bool {
        self.get(&PROGRAM) != constants::CHORUS
    }
}

impl Described for Reverb1Effect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    fn of(settings: Settings) -> Reverb1Effect {
        Reverb1Effect { settings }
    }

    fn layout() -> Layout<Reverb1Effect> {
        let reverberating = Reverb1Effect::reverberates;
        let entries = vec![
            Entry::of(&PROGRAM),
            Entry::of(&BASS).when(reverberating),
            Entry::of(&MID).when(reverberating),
            Entry::of(&CROSSOVER).when(reverberating),
            Entry::of(&TREBLE_DECAY),
            Entry::of(&DEPTH),
            Entry::of(&PRE_DELAY),
            Entry::of(&DIFFUSION).when(reverberating),
            Entry::of(&MODE_ENHANCE).when(reverberating),
            Entry::of(&DECAY_OPTIMUM).when(reverberating),
            Entry::of(&MIX),
        ];
        Layout::column(synths::MSG_FX_TAB, entries)
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
