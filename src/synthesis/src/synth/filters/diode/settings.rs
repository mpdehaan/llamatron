// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Diode's settings as an object: its Circuit, the filters' shared settings, and the Filter FM its Modded circuit
//! adds.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::shown::Shown;
use llamatron_core::editing::tab::Tab;

use super::{envelope_mapping, CIRCUIT, DIODE_PUSH, ENV_MOD_DIP, FILTER_FM, FM_OCTAVES};
use crate::constants::spec;
use crate::dsp::OCTAVE;
use crate::settings::{part_data, Chosen, Whole, Word, Written};
use crate::synth::constants::part_values;
use crate::synth::filters::common::{share, FilterCommon};
use crate::synth::filters::{
    filter_tab, FilterBuild, FilterKind, FilterMode, FilterPart, OwnSettings, ENVELOPE_OCTAVES,
};

/// The Diode's circuit: as it left the factory, or modified so that the oscillator moves its cutoff.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Circuit {
    Stock,
    Modded,
}

impl Word for Circuit {
    const ALL: &'static [Circuit] = &[Circuit::Stock, Circuit::Modded];
    const WORDS: &'static [&'static str] = &[spec::STOCK, part_values::MODDED];
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiodeFilter {
    circuit: Chosen<Circuit>,
    common: FilterCommon,
    filter_fm: Whole,
}

impl DiodeFilter {
    pub fn common(&self) -> &FilterCommon {
        &self.common
    }

    pub fn circuit(&self) -> Circuit {
        self.circuit.played()
    }

    pub fn set_circuit(&mut self, circuit: Option<Circuit>) -> Result<(), Refusal> {
        self.circuit.set(circuit)
    }

    /// How far the oscillator moves the cutoff on the Modded circuit, in percent.
    pub fn filter_fm(&self) -> i64 {
        self.filter_fm.played()
    }

    pub fn set_filter_fm(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.filter_fm.set(percent)
    }

    /// The filter as the voice plays it, at a sample rate. The acid bass's measured mapping: the Env amount sets how
    /// far the envelope sweeps, and lowers where the sweep starts, by the cutoff's place in the circuit's range; an
    /// amount below zero closes the filter instead. Filter FM is heard only on the Modded circuit.
    pub fn compiled(&self, rate: f64) -> FilterPart {
        let common = self.common.compiled();
        let mut own = OwnSettings::of(&common);
        if own.amount >= 0.0 {
            let (scale, offset) = envelope_mapping(own.cutoff, own.amount);
            own.cutoff *= OCTAVE.powf(-scale * offset);
            own.amount = scale / ENVELOPE_OCTAVES;
        } else {
            own.cutoff *= OCTAVE.powf(-ENV_MOD_DIP * own.amount.abs());
        }
        if self.circuit() == Circuit::Modded {
            own.fm = share(self.filter_fm()) * FM_OCTAVES;
        }
        let (kind, mode, push) = (FilterKind::Diode, FilterMode::Low, DIODE_PUSH);
        FilterPart::of(FilterBuild { kind, mode, push, common, own, rate })
    }
}

impl Edited for DiodeFilter {
    fn from_data(data: &Data) -> DiodeFilter {
        DiodeFilter {
            circuit: Chosen::read(&CIRCUIT, data),
            common: FilterCommon::read(data),
            filter_fm: Whole::read(&FILTER_FM, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.circuit.write(&mut written);
        self.common.cutoff.write(&mut written);
        self.common.resonance.write(&mut written);
        self.common.env_amount.write(&mut written);
        self.filter_fm.write(&mut written);
        self.common.key_track.write(&mut written);
        self.common.drive.write(&mut written);
        part_data(spec::DIODE, written)
    }

    fn tabs(&self) -> Vec<Tab<DiodeFilter, ()>> {
        let common = &self.common;
        let mut filter_fm =
            self.filter_fm.row(|o: &DiodeFilter| &o.filter_fm, |o, v| o.set_filter_fm(v));
        // The Filter FM is a modification: it shows only with the Circuit set to Modded.
        filter_fm.shown = Shown::when(|o: &DiodeFilter| o.circuit() == Circuit::Modded);
        filter_tab(vec![
            self.circuit.row(|o: &DiodeFilter| &o.circuit, |o, v| o.set_circuit(v)),
            common.cutoff.row(|o: &DiodeFilter| &o.common.cutoff, |o, v| o.common.set_cutoff(v)),
            common
                .resonance
                .row(|o: &DiodeFilter| &o.common.resonance, |o, v| o.common.set_resonance(v)),
            common
                .env_amount
                .row(|o: &DiodeFilter| &o.common.env_amount, |o, v| o.common.set_env_amount(v)),
            filter_fm,
            common
                .key_track
                .row(|o: &DiodeFilter| &o.common.key_track, |o, v| o.common.set_key_track(v)),
            common.drive.row(|o: &DiodeFilter| &o.common.drive, |o, v| o.common.set_drive(v)),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_diodes_settings_come_back_from_their_data_with_defaults_left_out() {
        let growl = 40;
        let set = part_of(
            spec::DIODE,
            &[
                (part_values::CIRCUIT, Data::text(part_values::MODDED)),
                (spec::FILTER_FM, Data::whole(growl)),
            ],
        );
        a_round_trip_keeps_what_is_set::<DiodeFilter>(&set);
        let starting = DiodeFilter::from_data(&part_of(spec::DIODE, &[]));
        assert_eq!(starting.to_data(), part_of(spec::DIODE, &[]));
    }

    #[test]
    fn a_diodes_filter_fm_refuses_more_than_full() {
        let mut diode = DiodeFilter::from_data(&part_of(spec::DIODE, &[]));
        let (full, past_it) = (100, 101);
        assert!(diode.set_filter_fm(Some(full)).is_ok());
        assert!(diode.set_filter_fm(Some(past_it)).is_err());
        assert_eq!(diode.filter_fm(), full);
    }
}
