// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Acid gate's settings as an object: its Circuit, its Accent and the velocity a step is accented from, and on its
//! Modded circuit the classic modifications' sweep, decays and soft attack.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::Row;
use llamatron_core::editing::shown::Shown;
use llamatron_core::editing::tab::Tab;

use super::{
    AcidGate, ACCENT, ACCENT_DECAY, ACCENT_SWEEP, ACCENT_THRESHOLD, AMP_DECAY, CIRCUIT, SOFT_ATTACK,
};
use crate::constants::spec;
use crate::settings::{part_data, Chosen, Whole, Written};
use crate::synth::circuit::Circuit;
use crate::synth::envelopes::{envelope_tab, EnvelopePart, SHORTEST_ATTACK, SHORTEST_TIME};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AcidGateEnvelope {
    circuit: Chosen<Circuit>,
    accent: Whole,
    accent_threshold: Whole,
    accent_sweep: Whole,
    accent_decay: Whole,
    amp_decay: Whole,
    soft_attack: Whole,
}

impl AcidGateEnvelope {
    pub fn circuit(&self) -> Circuit {
        self.circuit.played()
    }

    pub fn set_circuit(&mut self, circuit: Option<Circuit>) -> Result<(), Refusal> {
        self.circuit.set(circuit)
    }

    /// How much an accent swells the note, in percent.
    pub fn accent(&self) -> i64 {
        self.accent.played()
    }

    pub fn set_accent(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.accent.set(percent)
    }

    /// The velocity from which a step is accented.
    pub fn accent_threshold(&self) -> i64 {
        self.accent_threshold.played()
    }

    pub fn set_accent_threshold(&mut self, velocity: Option<i64>) -> Result<(), Refusal> {
        self.accent_threshold.set(velocity)
    }

    /// How far an accent sweeps the filter on the Modded circuit, in percent.
    pub fn accent_sweep(&self) -> i64 {
        self.accent_sweep.played()
    }

    pub fn set_accent_sweep(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.accent_sweep.set(percent)
    }

    /// How fast an accent decays on the Modded circuit, in milliseconds.
    pub fn accent_decay(&self) -> i64 {
        self.accent_decay.played()
    }

    pub fn set_accent_decay(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.accent_decay.set(milliseconds)
    }

    /// How fast the note decays on the Modded circuit, in milliseconds.
    pub fn amp_decay(&self) -> i64 {
        self.amp_decay.played()
    }

    pub fn set_amp_decay(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.amp_decay.set(milliseconds)
    }

    /// The soft attack of an unaccented note on the Modded circuit, in tenths of a millisecond.
    pub fn soft_attack(&self) -> i64 {
        self.soft_attack.played()
    }

    pub fn set_soft_attack(&mut self, tenths: Option<i64>) -> Result<(), Refusal> {
        self.soft_attack.set(tenths)
    }

    /// A classic modification's setting as the sound reads it: its own on the Modded circuit, and on Stock the
    /// circuit's own value, its default, whatever is written.
    fn modification(&self, setting: &Whole) -> f64 {
        match self.circuit() {
            Circuit::Modded => setting.as_read(),
            Circuit::Stock => setting.default_as_read(),
        }
    }

    /// The envelope as the voice plays it; resonance is the filter's, which its capacitor is fed through.
    pub fn compiled(&self, resonance: f64) -> EnvelopePart {
        EnvelopePart::AcidGate(AcidGate {
            accent: self.accent.as_read(),
            threshold: self.accent_threshold.as_read(),
            sweep: self.modification(&self.accent_sweep),
            accent_decay: self.modification(&self.accent_decay).max(SHORTEST_TIME),
            amp_decay: self.modification(&self.amp_decay).max(SHORTEST_TIME),
            soft_attack: self.modification(&self.soft_attack).max(SHORTEST_ATTACK),
            resonance,
        })
    }
}

/// A row that shows only on the Modded circuit, as the classic modifications do.
fn modded_only(mut row: Row<AcidGateEnvelope, ()>) -> Row<AcidGateEnvelope, ()> {
    row.shown = Shown::when(|o: &AcidGateEnvelope| o.circuit() == Circuit::Modded);
    row
}

impl Edited for AcidGateEnvelope {
    fn from_data(data: &Data) -> AcidGateEnvelope {
        AcidGateEnvelope {
            circuit: Chosen::read(&CIRCUIT, data),
            accent: Whole::read(&ACCENT, data),
            accent_threshold: Whole::read(&ACCENT_THRESHOLD, data),
            accent_sweep: Whole::read(&ACCENT_SWEEP, data),
            accent_decay: Whole::read(&ACCENT_DECAY, data),
            amp_decay: Whole::read(&AMP_DECAY, data),
            soft_attack: Whole::read(&SOFT_ATTACK, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.circuit.write(&mut written);
        let numbers = [
            self.accent,
            self.accent_threshold,
            self.accent_sweep,
            self.accent_decay,
            self.amp_decay,
            self.soft_attack,
        ];
        for setting in numbers {
            setting.write(&mut written);
        }
        part_data(spec::ACID_GATE, written)
    }

    fn tabs(&self) -> Vec<Tab<AcidGateEnvelope, ()>> {
        envelope_tab(vec![
            self.circuit.row(|o: &AcidGateEnvelope| &o.circuit, |o, v| o.set_circuit(v)),
            self.accent.row(|o: &AcidGateEnvelope| &o.accent, |o, v| o.set_accent(v)),
            self.accent_threshold
                .row(|o: &AcidGateEnvelope| &o.accent_threshold, |o, v| o.set_accent_threshold(v)),
            modded_only(
                self.accent_sweep
                    .row(|o: &AcidGateEnvelope| &o.accent_sweep, |o, v| o.set_accent_sweep(v)),
            ),
            modded_only(
                self.accent_decay
                    .row(|o: &AcidGateEnvelope| &o.accent_decay, |o, v| o.set_accent_decay(v)),
            ),
            modded_only(
                self.amp_decay.row(|o: &AcidGateEnvelope| &o.amp_decay, |o, v| o.set_amp_decay(v)),
            ),
            modded_only(
                self.soft_attack
                    .row(|o: &AcidGateEnvelope| &o.soft_attack, |o, v| o.set_soft_attack(v)),
            ),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::constants::part_values;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn an_acid_gates_settings_come_back_from_their_data_with_defaults_left_out() {
        let long_decay = 4000;
        let set = part_of(
            spec::ACID_GATE,
            &[
                (part_values::CIRCUIT, Data::text(part_values::MODDED)),
                (spec::AMP_DECAY, Data::whole(long_decay)),
            ],
        );
        a_round_trip_keeps_what_is_set::<AcidGateEnvelope>(&set);
        let starting = AcidGateEnvelope::from_data(&part_of(spec::ACID_GATE, &[]));
        assert_eq!(starting.to_data(), part_of(spec::ACID_GATE, &[]));
    }

    #[test]
    fn an_acid_gates_accent_threshold_refuses_a_velocity_midi_lacks() {
        let mut gate = AcidGateEnvelope::from_data(&part_of(spec::ACID_GATE, &[]));
        let (loudest, past_it) = (127, 128);
        assert!(gate.set_accent_threshold(Some(loudest)).is_ok());
        assert!(gate.set_accent_threshold(Some(past_it)).is_err());
        assert_eq!(gate.accent_threshold(), loudest);
    }
}
