// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Growl's settings as an object: the filters' shared settings, its Peak, its Mode and how Uneven it is.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;
use llamatron_core::units::share;

use super::{constants, MODE, PEAK, STARTS, UNEVEN};
use crate::registry::part_heading;
use crate::synth::filters::common::CompiledCommon;
use crate::synth::filters::{
    filter_layout, CompiledFilter, FilterBuild, FilterObject, FilterType, StartedSettings,
    TypeSettings, CUTOFF, ENV_AMOUNT, EVEN_PUSH, KEY_TRACK,
};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GrowlFilter {
    settings: Settings,
}

impl GrowlFilter {
    /// The filter as the voice plays it, at a sample rate.
    pub(crate) fn compiled(&self, rate: f64) -> CompiledFilter {
        let common = CompiledCommon::of(self);
        let own = TypeSettings {
            uneven: share(self.get(&UNEVEN)),
            peak: self.get(&PEAK),
            ..TypeSettings::of(&common)
        };
        let (kind, mode, push) = (FilterType::Growl, self.get(&MODE), EVEN_PUSH);
        CompiledFilter::of(FilterBuild { kind, mode, push, common, own, rate })
    }
}

impl HasSettings for GrowlFilter {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl FilterObject for GrowlFilter {
    const STARTS: &'static StartedSettings = &STARTS;
}

impl HasLayout for GrowlFilter {
    fn of(settings: Settings) -> GrowlFilter {
        GrowlFilter { settings }
    }

    fn layout() -> ObjectLayout<GrowlFilter> {
        filter_layout(vec![
            ObjectSetting::of(&CUTOFF),
            ObjectSetting::of(&Self::STARTS.resonance),
            ObjectSetting::of(&PEAK),
            ObjectSetting::of(&MODE),
            ObjectSetting::of(&ENV_AMOUNT),
            ObjectSetting::of(&KEY_TRACK),
            ObjectSetting::of(&Self::STARTS.drive),
            ObjectSetting::of(&UNEVEN),
        ])
        .with_first(&[PEAK.id(), MODE.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
