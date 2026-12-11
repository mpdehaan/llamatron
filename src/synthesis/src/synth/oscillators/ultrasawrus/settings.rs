// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Ultrasawrus's settings as an object: its Saws, their Spread and Width and the Low cut, and its layers, the octaves
//! up and down, the sub, the drive and the chorus.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::ClosedSet;

use super::{text, CHORUS, DRIVE, LOW_CUT, OCTAVE_DOWN, OCTAVE_UP, SAWS, SPREAD, SUB, WIDTH};
use crate::constants::spec;
use crate::settings::{part_data, Chosen, Flag, Whole, Written};
use crate::synth::oscillators::{column, oscillators_tab, CompiledOscillators, OscillatorSettings};

/// How many saws the main stack holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saws {
    Seven,
    Nine,
    Sixteen,
    ThirtyTwo,
    SixtyFour,
}

impl ClosedSet for Saws {
    const ALL: &'static [Saws] =
        &[Saws::Seven, Saws::Nine, Saws::Sixteen, Saws::ThirtyTwo, Saws::SixtyFour];
    const WORDS: &'static [&'static str] =
        &[spec::SEVEN, spec::NINE, spec::SIXTEEN, spec::THIRTY_TWO, spec::SIXTY_FOUR];
}

/// How far the saws spread between the speakers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Width {
    Mono,
    Half,
    Wide,
}

impl ClosedSet for Width {
    const ALL: &'static [Width] = &[Width::Mono, Width::Half, Width::Wide];
    const WORDS: &'static [&'static str] = &[spec::MONO, spec::HALF, spec::WIDE];
}

/// How deep a chorus the notes go through together, or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChorusAmount {
    Off,
    Light,
    Deep,
}

impl ClosedSet for ChorusAmount {
    const ALL: &'static [ChorusAmount] =
        &[ChorusAmount::Off, ChorusAmount::Light, ChorusAmount::Deep];
    const WORDS: &'static [&'static str] = &[spec::OFF, spec::LIGHT, spec::DEEP];
}

#[derive(Clone, Debug, PartialEq)]
pub struct UltrasawrusOscillators {
    saws: Chosen<Saws>,
    spread: Whole,
    width: Chosen<Width>,
    low_cut: Flag,
    octave_up: Whole,
    octave_down: Whole,
    sub: Whole,
    drive: Whole,
    chorus: Chosen<ChorusAmount>,
}

impl UltrasawrusOscillators {
    pub fn saws(&self) -> Saws {
        self.saws.played()
    }

    pub fn set_saws(&mut self, saws: Option<Saws>) -> Result<(), Refusal> {
        self.saws.set(saws)
    }

    /// How far the saws are detuned from one another, in percent.
    pub fn spread(&self) -> i64 {
        self.spread.played()
    }

    pub fn set_spread(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.spread.set(percent)
    }

    pub fn width(&self) -> Width {
        self.width.played()
    }

    pub fn set_width(&mut self, width: Option<Width>) -> Result<(), Refusal> {
        self.width.set(width)
    }

    pub fn is_low_cut_on(&self) -> bool {
        self.low_cut.played()
    }

    pub fn set_low_cut_on(&mut self, on: Option<bool>) {
        self.low_cut.set(on);
    }

    /// How loud the stack an octave up is, in percent.
    pub fn octave_up(&self) -> i64 {
        self.octave_up.played()
    }

    pub fn set_octave_up(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.octave_up.set(percent)
    }

    /// How loud the stack an octave down is, in percent.
    pub fn octave_down(&self) -> i64 {
        self.octave_down.played()
    }

    pub fn set_octave_down(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.octave_down.set(percent)
    }

    /// How loud the sub is, in percent.
    pub fn sub(&self) -> i64 {
        self.sub.played()
    }

    pub fn set_sub(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.sub.set(percent)
    }

    /// How hard the saws are driven, in percent.
    pub fn drive(&self) -> i64 {
        self.drive.played()
    }

    pub fn set_drive(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.drive.set(percent)
    }

    pub fn chorus(&self) -> ChorusAmount {
        self.chorus.played()
    }

    pub fn set_chorus(&mut self, chorus: Option<ChorusAmount>) -> Result<(), Refusal> {
        self.chorus.set(chorus)
    }
}

impl SavedObject for UltrasawrusOscillators {
    fn from_data(data: &Data) -> UltrasawrusOscillators {
        UltrasawrusOscillators {
            saws: Chosen::read(&SAWS, data),
            spread: Whole::read(&SPREAD, data),
            width: Chosen::read(&WIDTH, data),
            low_cut: Flag::read(&LOW_CUT, data),
            octave_up: Whole::read(&OCTAVE_UP, data),
            octave_down: Whole::read(&OCTAVE_DOWN, data),
            sub: Whole::read(&SUB, data),
            drive: Whole::read(&DRIVE, data),
            chorus: Chosen::read(&CHORUS, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.saws.write(&mut written);
        self.spread.write(&mut written);
        self.width.write(&mut written);
        self.low_cut.write(&mut written);
        self.octave_up.write(&mut written);
        self.octave_down.write(&mut written);
        self.sub.write(&mut written);
        self.drive.write(&mut written);
        self.chorus.write(&mut written);
        part_data(spec::ULTRASAWRUS, written)
    }

    fn tabs(&self) -> Vec<Tab<UltrasawrusOscillators, ()>> {
        type Stack = UltrasawrusOscillators;
        let saws = vec![
            self.saws.row(|stack: &Stack| &stack.saws, Stack::set_saws),
            self.spread.row(|stack: &Stack| &stack.spread, Stack::set_spread),
            self.width.row(|stack: &Stack| &stack.width, Stack::set_width),
            self.low_cut.row(|stack: &Stack| &stack.low_cut, Stack::set_low_cut_on),
        ];
        let layers = vec![
            self.octave_up.row(|stack: &Stack| &stack.octave_up, Stack::set_octave_up),
            self.octave_down.row(|stack: &Stack| &stack.octave_down, Stack::set_octave_down),
            self.sub.row(|stack: &Stack| &stack.sub, Stack::set_sub),
            self.drive.row(|stack: &Stack| &stack.drive, Stack::set_drive),
            self.chorus.row(|stack: &Stack| &stack.chorus, Stack::set_chorus),
        ];
        oscillators_tab(vec![
            column(Some(text::MSG_SAWS_HEADING), saws),
            column(Some(text::MSG_LAYERS_HEADING), layers),
        ])
    }
}

impl OscillatorSettings for UltrasawrusOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        super::compiled(self, rate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn ultrasawruss_settings_come_back_from_their_data_with_defaults_left_out() {
        let (spread, sub) = (80, 40);
        let layered = part_of(
            spec::ULTRASAWRUS,
            &[
                (spec::SAWS, Data::text(spec::SIXTEEN)),
                (spec::SPREAD, Data::whole(spread)),
                (spec::STEREO_WIDTH, Data::text(spec::HALF)),
                (spec::SUB, Data::whole(sub)),
                (spec::CHORUS, Data::text(spec::DEEP)),
            ],
        );
        a_round_trip_keeps_what_is_set::<UltrasawrusOscillators>(&layered);
        let defaults = part_of(spec::ULTRASAWRUS, &[(spec::SAWS, Data::text(spec::SIXTY_FOUR))]);
        assert_eq!(
            UltrasawrusOscillators::from_data(&defaults).to_data(),
            part_of(spec::ULTRASAWRUS, &[])
        );
    }

    #[test]
    fn ultrasawruss_drive_refuses_more_than_all() {
        let mut stack = UltrasawrusOscillators::from_data(&part_of(spec::ULTRASAWRUS, &[]));
        let (all, past_it) = (100, 101);
        assert!(stack.set_drive(Some(all)).is_ok());
        assert!(stack.set_drive(Some(past_it)).is_err());
        assert_eq!(stack.drive(), all);
    }
}
