// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ladder's settings as an object: the filters' shared settings, its Slope and its Bass compensation.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;
use llamatron_core::units::share;

use super::{BASS_COMPENSATION, SLOPE};
use crate::constants::spec;
use crate::dsp::four_stages::STAGES;
use crate::registry::part_heading;
use crate::synth::filters::common::CompiledCommon;
use crate::synth::filters::{
    filter_layout, CompiledFilter, FilterBuild, FilterMode, FilterObject, FilterType,
    StartedSettings, TypeSettings, CUTOFF, ENV_AMOUNT, EVEN_PUSH, KEY_TRACK, USUAL_STARTS,
};

/// How steep a pole of the Ladder is, in decibels an octave.
const DB_A_POLE: i64 = 6;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LadderFilter {
    settings: Settings,
}

impl LadderFilter {
    /// The filter as the voice plays it, at a sample rate: as many poles as its slope runs, and the bass it gives back.
    pub(crate) fn compiled(&self, rate: f64) -> CompiledFilter {
        let common = CompiledCommon::of(self);
        let poles = (self.get(&SLOPE) / DB_A_POLE).clamp(1, STAGES as i64) as usize;
        let own = TypeSettings {
            poles,
            bass_compensation: share(self.get(&BASS_COMPENSATION)),
            ..TypeSettings::of(&common)
        };
        let (kind, mode, push) = (FilterType::Ladder, FilterMode::Low, EVEN_PUSH);
        CompiledFilter::of(FilterBuild { kind, mode, push, common, own, rate })
    }
}

impl HasSettings for LadderFilter {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl FilterObject for LadderFilter {
    const STARTS: &'static StartedSettings = &USUAL_STARTS;
}

impl HasLayout for LadderFilter {
    fn of(settings: Settings) -> LadderFilter {
        LadderFilter { settings }
    }

    fn layout() -> ObjectLayout<LadderFilter> {
        filter_layout(vec![
            ObjectSetting::of(&CUTOFF),
            ObjectSetting::of(&Self::STARTS.resonance),
            ObjectSetting::of(&SLOPE),
            ObjectSetting::of(&ENV_AMOUNT),
            ObjectSetting::of(&KEY_TRACK),
            ObjectSetting::of(&Self::STARTS.drive),
            ObjectSetting::of(&BASS_COMPENSATION),
        ])
        .with_first(&[SLOPE.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::LADDER)
    }
}
