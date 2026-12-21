// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Diode's settings as an object: its Circuit, the filters' shared settings, and the Filter FM its Modded circuit
//! adds.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;
use llamatron_core::units::share;

use super::{envelope_mapping, CIRCUIT, DIODE_PUSH, ENV_MOD_DIP, FILTER_FM, FM_OCTAVES};
use crate::constants::spec;
use crate::dsp::OCTAVE;
use crate::registry::part_heading;
use crate::synth::circuit::CircuitRevision;
use crate::synth::filters::common::CompiledCommon;
use crate::synth::filters::{
    filter_layout, CompiledFilter, FilterBuild, FilterMode, FilterObject, FilterType,
    StartedSettings, TypeSettings, CUTOFF, ENVELOPE_OCTAVES, ENV_AMOUNT, KEY_TRACK, USUAL_STARTS,
};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DiodeFilter {
    settings: Settings,
}

impl DiodeFilter {
    /// The filter as the voice plays it, at a sample rate. The acid bass's measured mapping: the Env amount sets how
    /// far the envelope sweeps, and lowers where the sweep starts, by the cutoff's place in the circuit's range; an
    /// amount below zero closes the filter instead. Filter FM is heard only on the Modded circuit.
    pub(crate) fn compiled(&self, rate: f64) -> CompiledFilter {
        let common = CompiledCommon::of(self);
        let mut own = TypeSettings::of(&common);
        if own.amount >= 0.0 {
            let (scale, offset) = envelope_mapping(own.cutoff, own.amount);
            own.cutoff *= OCTAVE.powf(-scale * offset);
            own.amount = scale / ENVELOPE_OCTAVES;
        } else {
            own.cutoff *= OCTAVE.powf(-ENV_MOD_DIP * own.amount.abs());
        }
        if self.get(&CIRCUIT) == CircuitRevision::Modded {
            own.fm = share(self.get(&FILTER_FM)) * FM_OCTAVES;
        }
        let (kind, mode, push) = (FilterType::Diode, FilterMode::Low, DIODE_PUSH);
        CompiledFilter::of(FilterBuild { kind, mode, push, common, own, rate })
    }
}

impl HasSettings for DiodeFilter {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl FilterObject for DiodeFilter {
    const STARTS: &'static StartedSettings = &USUAL_STARTS;
}

impl HasLayout for DiodeFilter {
    fn of(settings: Settings) -> DiodeFilter {
        DiodeFilter { settings }
    }

    /// Its settings, the Filter FM showing only on the Modded circuit, since it is a modification.
    fn layout() -> ObjectLayout<DiodeFilter> {
        filter_layout(vec![
            ObjectSetting::of(&CIRCUIT),
            ObjectSetting::of(&CUTOFF),
            ObjectSetting::of(&Self::STARTS.resonance),
            ObjectSetting::of(&ENV_AMOUNT),
            ObjectSetting::of(&FILTER_FM)
                .when(|diode: &DiodeFilter| diode.get(&CIRCUIT) == CircuitRevision::Modded),
            ObjectSetting::of(&KEY_TRACK),
            ObjectSetting::of(&Self::STARTS.drive),
        ])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::DIODE)
    }
}
