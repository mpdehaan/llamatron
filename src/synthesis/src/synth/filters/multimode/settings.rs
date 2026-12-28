// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Multimode's settings as an object: the filters' shared settings and its Mode.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::MODE;
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::filters::common::CompiledCommon;
use crate::synth::filters::{
    filter_layout, CompiledFilter, FilterBuild, FilterMode, FilterObject, FilterType,
    StartedSettings, TypeSettings, CUTOFF, ENV_AMOUNT, EVEN_PUSH, KEY_TRACK, USUAL_STARTS,
};

impl ClosedSet for FilterMode {
    const ALL: &'static [FilterMode] =
        &[FilterMode::Band, FilterMode::High, FilterMode::Low, FilterMode::Notch];
    const WORDS: &'static [&'static str] = &[spec::BAND, spec::HIGH, spec::LOW, spec::NOTCH];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MultimodeFilter {
    settings: Settings,
}

impl MultimodeFilter {
    /// The filter as the voice plays it, at a sample rate.
    pub(crate) fn compiled(&self, rate: f64) -> CompiledFilter {
        let common = CompiledCommon::of(self);
        let own = TypeSettings::of(&common);
        let (kind, mode, push) = (FilterType::Multimode, self.get(&MODE), EVEN_PUSH);
        CompiledFilter::of(FilterBuild { kind, mode, push, common, own, rate })
    }
}

impl HasSettings for MultimodeFilter {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl FilterObject for MultimodeFilter {
    const STARTS: &'static StartedSettings = &USUAL_STARTS;
}

impl HasLayout for MultimodeFilter {
    fn of(settings: Settings) -> MultimodeFilter {
        MultimodeFilter { settings }
    }

    fn layout() -> ObjectLayout<MultimodeFilter> {
        filter_layout(vec![
            ObjectSetting::of(&CUTOFF),
            ObjectSetting::of(&Self::STARTS.resonance),
            ObjectSetting::of(&MODE),
            ObjectSetting::of(&ENV_AMOUNT),
            ObjectSetting::of(&KEY_TRACK),
            ObjectSetting::of(&Self::STARTS.drive),
        ])
        .with_first(&[MODE.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::MULTIMODE)
    }
}
