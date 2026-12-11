// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch Computer's settings as an object: its Tone, the tone it is Driven by, and its Grain.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::ClosedSet;

use super::tones::{DRIVERS, LETTERS};
use super::{DRIVEN_BY, TONE};
use crate::constants::spec;
use crate::settings::{part_data, Chosen, Whole, Written};
use crate::synth::oscillators::grain::GRAIN;
use crate::synth::oscillators::{column, oscillators_tab, CompiledOscillators, OscillatorSettings};

/// The tones, from a square to noise, by their letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlitchTone {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
}

impl ClosedSet for GlitchTone {
    const ALL: &'static [GlitchTone] = &[
        GlitchTone::A,
        GlitchTone::B,
        GlitchTone::C,
        GlitchTone::D,
        GlitchTone::E,
        GlitchTone::F,
        GlitchTone::G,
        GlitchTone::H,
        GlitchTone::I,
        GlitchTone::J,
    ];
    const WORDS: &'static [&'static str] = &LETTERS;
}

/// The tone that drives the register, by its letter, or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Driver {
    Off,
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
}

impl ClosedSet for Driver {
    const ALL: &'static [Driver] = &[
        Driver::Off,
        Driver::A,
        Driver::B,
        Driver::C,
        Driver::D,
        Driver::E,
        Driver::F,
        Driver::G,
        Driver::H,
        Driver::I,
        Driver::J,
    ];
    const WORDS: &'static [&'static str] = &DRIVERS;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GlitchComputerOscillators {
    tone: Chosen<GlitchTone>,
    driven_by: Chosen<Driver>,
    grain: Whole,
}

impl GlitchComputerOscillators {
    pub fn tone(&self) -> GlitchTone {
        self.tone.played()
    }

    pub fn set_tone(&mut self, tone: Option<GlitchTone>) -> Result<(), Refusal> {
        self.tone.set(tone)
    }

    pub fn driven_by(&self) -> Driver {
        self.driven_by.played()
    }

    pub fn set_driven_by(&mut self, driver: Option<Driver>) -> Result<(), Refusal> {
        self.driven_by.set(driver)
    }

    /// The Grain's steps a cycle, 0 for none.
    pub fn grain(&self) -> i64 {
        self.grain.played()
    }

    pub fn set_grain(&mut self, steps: Option<i64>) -> Result<(), Refusal> {
        self.grain.set(steps)
    }
}

impl SavedObject for GlitchComputerOscillators {
    fn from_data(data: &Data) -> GlitchComputerOscillators {
        GlitchComputerOscillators {
            tone: Chosen::read(&TONE, data),
            driven_by: Chosen::read(&DRIVEN_BY, data),
            grain: Whole::read(&GRAIN, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.tone.write(&mut written);
        self.driven_by.write(&mut written);
        self.grain.write(&mut written);
        part_data(spec::GLITCH_COMPUTER, written)
    }

    fn tabs(&self) -> Vec<Tab<GlitchComputerOscillators, ()>> {
        type Computer = GlitchComputerOscillators;
        let rows = vec![
            self.tone.row(|computer: &Computer| &computer.tone, Computer::set_tone),
            self.driven_by.row(|computer: &Computer| &computer.driven_by, Computer::set_driven_by),
            self.grain.row(|computer: &Computer| &computer.grain, Computer::set_grain),
        ];
        oscillators_tab(vec![column(None, rows)])
    }
}

impl OscillatorSettings for GlitchComputerOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        super::compiled(self, rate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn glitch_computers_settings_come_back_from_their_data_with_defaults_left_out() {
        let coarse = 32;
        let driven = part_of(
            spec::GLITCH_COMPUTER,
            &[
                (spec::TONE, Data::text(spec::TONE_A)),
                (spec::DRIVEN_BY, Data::text(spec::TONE_J)),
                (spec::GRAIN, Data::whole(coarse)),
            ],
        );
        a_round_trip_keeps_what_is_set::<GlitchComputerOscillators>(&driven);
        let defaults = part_of(spec::GLITCH_COMPUTER, &[(spec::TONE, Data::text(spec::TONE_D))]);
        assert_eq!(
            GlitchComputerOscillators::from_data(&defaults).to_data(),
            part_of(spec::GLITCH_COMPUTER, &[])
        );
    }

    #[test]
    fn glitch_computers_grain_refuses_a_number_it_does_not_offer() {
        let mut computer =
            GlitchComputerOscillators::from_data(&part_of(spec::GLITCH_COMPUTER, &[]));
        let (offered, not_offered) = (64, 65);
        assert!(computer.set_grain(Some(offered)).is_ok());
        assert!(computer.set_grain(Some(not_offered)).is_err());
        assert_eq!(computer.grain(), offered);
    }
}
