// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A saturating Amp's settings as an object, written once for the Transistor and the OTA: its Response and its Drive,
//! set only in the file, so that it draws no rows of its own. Each type says its name and its circuit.

use std::marker::PhantomData;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;

use crate::constants::spec;
use crate::settings::{part_data, Whole, Written};
use crate::synth::amp::{amp_tab, AmpKind, AmpPart, DRIVE, RESPONSE};

/// What makes a saturating Amp the Transistor or the OTA: its type's name and the circuit it is.
pub trait SaturatingCircuit: Clone + Copy + std::fmt::Debug + PartialEq + 'static {
    const NAME: &'static str;
    const KIND: AmpKind;
}

/// The Transistor amp, the classic monosynths' discrete VCA.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transistor;

impl SaturatingCircuit for Transistor {
    const NAME: &'static str = spec::TRANSISTOR;
    const KIND: AmpKind = AmpKind::Transistor;
}

/// The OTA amp, the chip VCA of the polysynths and modulars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ota;

impl SaturatingCircuit for Ota {
    const NAME: &'static str = spec::OTA_VCA;
    const KIND: AmpKind = AmpKind::Ota;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SaturatingAmp<C: SaturatingCircuit> {
    response: Whole,
    drive: Whole,
    circuit: PhantomData<C>,
}

/// The Transistor's and the OTA's objects.
pub type TransistorAmp = SaturatingAmp<Transistor>;
pub type OtaAmp = SaturatingAmp<Ota>;

impl<C: SaturatingCircuit> SaturatingAmp<C> {
    /// How Env 1 opens it, in percent from linear to exponential.
    pub fn response(&self) -> i64 {
        self.response.played()
    }

    pub fn set_response(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.response.set(percent)
    }

    /// How hard its loudest notes saturate, in percent.
    pub fn drive(&self) -> i64 {
        self.drive.played()
    }

    pub fn set_drive(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.drive.set(percent)
    }

    /// The Amp as the voice, or a mixer holding it open, plays it.
    pub fn compiled(&self) -> AmpPart {
        AmpPart::of(C::KIND, self.response.as_read(), self.drive.as_read(), 0.0)
    }
}

impl<C: SaturatingCircuit> Edited for SaturatingAmp<C> {
    fn from_data(data: &Data) -> SaturatingAmp<C> {
        SaturatingAmp {
            response: Whole::read(&RESPONSE, data),
            drive: Whole::read(&DRIVE, data),
            circuit: PhantomData,
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.response.write(&mut written);
        self.drive.write(&mut written);
        part_data(C::NAME, written)
    }

    fn tabs(&self) -> Vec<Tab<SaturatingAmp<C>, ()>> {
        amp_tab()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::spectrum::stray_decibels_under;
    use crate::dsp::testing::{sine, SECOND, TWO_SECONDS};
    use crate::synth::amp::testing::{amp, FULL, LINEAR};
    use crate::synth::amp::{AmpState, Opening};
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_saturating_amps_settings_come_back_from_their_data_with_defaults_left_out() {
        let hard = 80;
        let set = part_of(spec::TRANSISTOR, &[(spec::DRIVE, Data::whole(hard))]);
        a_round_trip_keeps_what_is_set::<TransistorAmp>(&set);
        let starting = OtaAmp::from_data(&part_of(spec::OTA_VCA, &[]));
        assert_eq!(starting.to_data(), part_of(spec::OTA_VCA, &[]));
    }

    #[test]
    fn a_saturating_amps_drive_refuses_more_than_full() {
        let mut amp = OtaAmp::from_data(&part_of(spec::OTA_VCA, &[]));
        let (full, past_it) = (100, 101);
        assert!(amp.set_drive(Some(full)).is_ok());
        assert!(amp.set_drive(Some(past_it)).is_err());
        assert_eq!(amp.drive(), full);
    }

    #[test]
    fn a_saturating_amp_folds_little_back_on_a_high_note() {
        let (hertz, heard_under, middle) = (5_003, 20_000, 25);
        let (clean, driven) = (-75.0, -65.0);
        for kind in [spec::TRANSISTOR, spec::OTA_VCA] {
            for (drive, most_stray) in [(middle, clean), (FULL, driven)] {
                let amp = amp(kind, LINEAR, drive);
                let mut state = AmpState::default();
                let opening = Opening { level: 1.0, moved: 1.0 };
                let out: Vec<f32> = (0..TWO_SECONDS)
                    .map(|place| {
                        amp.process(&mut state, sine(hertz as f64, 1.0, place), opening) as f32
                    })
                    .collect();
                let stray = stray_decibels_under(&out, SECOND, hertz, heard_under);
                assert!(stray < most_stray, "{kind} at {drive}: {stray:.1} dB");
            }
        }
    }
}
