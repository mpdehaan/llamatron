// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ladder's settings as an object: the filters' shared settings, its Slope and its Bass compensation.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{Described, Entry, Layout};
use llamatron_core::editing::settings::Settings;
use llamatron_core::units::share;

use super::{BASS_COMPENSATION, SLOPE};
use crate::constants::spec;
use crate::dsp::four_stages::STAGES;
use crate::settings::part_heading;
use crate::synth::filters::common::CompiledCommon;
use crate::synth::filters::{
    filter_layout, FilterBuild, FilterKind, FilterMode, FilterPart, OwnSettings, CUTOFF, DRIVE,
    ENV_AMOUNT, EVEN_PUSH, KEY_TRACK, RESONANCE,
};

/// How steep a pole of the Ladder is, in decibels an octave.
const DB_A_POLE: i64 = 6;

#[derive(Clone, Debug, PartialEq)]
pub struct LadderFilter {
    settings: Settings,
}

impl LadderFilter {
    /// The filter as the voice plays it, at a sample rate: as many poles as its slope runs, and the bass it gives back.
    pub fn compiled(&self, rate: f64) -> FilterPart {
        let common = CompiledCommon::of(self);
        let poles = (self.get(&SLOPE) / DB_A_POLE).clamp(1, STAGES as i64) as usize;
        let own = OwnSettings {
            poles,
            bass_compensation: share(self.get(&BASS_COMPENSATION)),
            ..OwnSettings::of(&common)
        };
        let (kind, mode, push) = (FilterKind::Ladder, FilterMode::Low, EVEN_PUSH);
        FilterPart::of(FilterBuild { kind, mode, push, common, own, rate })
    }
}

impl Described for LadderFilter {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    fn of(settings: Settings) -> LadderFilter {
        LadderFilter { settings }
    }

    fn layout() -> Layout<LadderFilter> {
        filter_layout(vec![
            Entry::of(&CUTOFF),
            Entry::of(&RESONANCE),
            Entry::of(&SLOPE),
            Entry::of(&ENV_AMOUNT),
            Entry::of(&KEY_TRACK),
            Entry::of(&DRIVE),
            Entry::of(&BASS_COMPENSATION),
        ])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::LADDER)
    }
}
