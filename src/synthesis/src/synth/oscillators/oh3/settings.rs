// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Oh3's settings as an object: its Wave, its Tuning in half steps, and its Detune and Fine.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::ClosedSet;

use super::{ACID_WAVE, TUNING};
use crate::constants::spec;
use crate::settings::{part_data, Chosen, Whole, Written};
use crate::synth::oscillators::detuning::DetuneAndFine;
use crate::synth::oscillators::{column, oscillators_tab, CompiledOscillators, OscillatorSettings};

/// Oh3's waves: the saw, or the square shaped from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcidWave {
    Saw,
    Square,
}

impl ClosedSet for AcidWave {
    const ALL: &'static [AcidWave] = &[AcidWave::Saw, AcidWave::Square];
    const WORDS: &'static [&'static str] = &[spec::SAW, spec::SQUARE];
}

#[derive(Clone, Debug, PartialEq)]
pub struct Oh3Oscillators {
    wave: Chosen<AcidWave>,
    tuning: Whole,
    detuning: DetuneAndFine,
}

impl Oh3Oscillators {
    pub fn wave(&self) -> AcidWave {
        self.wave.played()
    }

    pub fn set_wave(&mut self, wave: Option<AcidWave>) -> Result<(), Refusal> {
        self.wave.set(wave)
    }

    /// The half steps the oscillator is tuned by.
    pub fn tuning(&self) -> i64 {
        self.tuning.played()
    }

    pub fn set_tuning(&mut self, half_steps: Option<i64>) -> Result<(), Refusal> {
        self.tuning.set(half_steps)
    }

    pub fn detuning(&self) -> &DetuneAndFine {
        &self.detuning
    }

    pub fn detuning_mut(&mut self) -> &mut DetuneAndFine {
        &mut self.detuning
    }
}

impl SavedObject for Oh3Oscillators {
    fn from_data(data: &Data) -> Oh3Oscillators {
        Oh3Oscillators {
            wave: Chosen::read(&ACID_WAVE, data),
            tuning: Whole::read(&TUNING, data),
            detuning: DetuneAndFine::read(data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.wave.write(&mut written);
        self.tuning.write(&mut written);
        self.detuning.write(&mut written);
        part_data(spec::OH3, written)
    }

    fn tabs(&self) -> Vec<Tab<Oh3Oscillators, ()>> {
        let mut rows = vec![
            self.wave.row(|oh3: &Oh3Oscillators| &oh3.wave, Oh3Oscillators::set_wave),
            self.tuning.row(|oh3: &Oh3Oscillators| &oh3.tuning, Oh3Oscillators::set_tuning),
        ];
        rows.extend(self.detuning.rows(Oh3Oscillators::detuning, Oh3Oscillators::detuning_mut));
        oscillators_tab(vec![column(None, rows)])
    }
}

impl OscillatorSettings for Oh3Oscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        super::compiled(self, rate)
    }

    fn tuning_cents(&self) -> f64 {
        self.detuning.cents()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn oh3s_settings_come_back_from_their_data_with_defaults_left_out() {
        let a_fifth = 7;
        let square_a_fifth_up = part_of(
            spec::OH3,
            &[(spec::ACID_WAVE, Data::text(spec::SQUARE)), (spec::TUNING, Data::whole(a_fifth))],
        );
        a_round_trip_keeps_what_is_set::<Oh3Oscillators>(&square_a_fifth_up);
        let defaults = part_of(spec::OH3, &[(spec::ACID_WAVE, Data::text(spec::SAW))]);
        assert_eq!(Oh3Oscillators::from_data(&defaults).to_data(), part_of(spec::OH3, &[]));
    }

    #[test]
    fn oh3s_tuning_refuses_more_than_an_octave() {
        let mut oh3 = Oh3Oscillators::from_data(&part_of(spec::OH3, &[]));
        let (an_octave, past_it) = (12, 13);
        assert!(oh3.set_tuning(Some(an_octave)).is_ok());
        assert!(oh3.set_tuning(Some(past_it)).is_err());
        assert_eq!(oh3.tuning(), an_octave);
    }
}
