// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reverb 2's settings as an object: its Program, each program's decay, pre-delay and position, the stereo room's
//! diffusion and its low and high roll-offs, and its block's Mix. Each program shows only the settings it has.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::Row;
use llamatron_core::editing::shown::Shown;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::Word;

use super::{
    constants, DECAY, DENSE_DECAY, DIFFUSION, HALL_DECAY, HALL_POSITION, HALL_PRE_DELAY,
    HIGH_FACTOR, HIGH_ROLLOFF, LOW_FACTOR, LOW_ROLLOFF, POSITION, PRE_DELAY, PROGRAM, REVERB2,
};
use crate::effects::{effect_tab, MIX};
use crate::settings::{part_data, Chosen, Listed, Whole, Written};

/// Reverb 2's programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reverb2Program {
    StereoRoom,
    Room,
    Plate,
    DensePlate,
}

impl Word for Reverb2Program {
    const ALL: &'static [Reverb2Program] = &[
        Reverb2Program::StereoRoom,
        Reverb2Program::Room,
        Reverb2Program::Plate,
        Reverb2Program::DensePlate,
    ];
    const WORDS: &'static [&'static str] =
        &[constants::STEREO_ROOM, constants::ROOM, constants::PLATE, constants::DENSE_PLATE];
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reverb2Effect {
    program: Chosen<Reverb2Program>,
    hall_decay: Whole,
    decay: Whole,
    dense_decay: Whole,
    hall_pre_delay: Whole,
    pre_delay: Whole,
    hall_position: Whole,
    position: Whole,
    diffusion: Listed,
    low_factor: Whole,
    low_rolloff: Whole,
    high_factor: Whole,
    high_rolloff: Whole,
    mix: Whole,
}

impl Reverb2Effect {
    pub fn program(&self) -> Reverb2Program {
        self.program.played()
    }

    pub fn set_program(&mut self, program: Option<Reverb2Program>) -> Result<(), Refusal> {
        self.program.set(program)
    }

    /// The stereo room's decay, in tenths of a second.
    pub fn hall_decay(&self) -> i64 {
        self.hall_decay.played()
    }

    pub fn set_hall_decay(&mut self, tenths: Option<i64>) -> Result<(), Refusal> {
        self.hall_decay.set(tenths)
    }

    /// The room's and the plate's decay, in tenths of a second.
    pub fn decay(&self) -> i64 {
        self.decay.played()
    }

    pub fn set_decay(&mut self, tenths: Option<i64>) -> Result<(), Refusal> {
        self.decay.set(tenths)
    }

    /// The dense plate's decay, in tenths of a second.
    pub fn dense_decay(&self) -> i64 {
        self.dense_decay.played()
    }

    pub fn set_dense_decay(&mut self, tenths: Option<i64>) -> Result<(), Refusal> {
        self.dense_decay.set(tenths)
    }

    /// The stereo room's pre-delay, in milliseconds.
    pub fn hall_pre_delay(&self) -> i64 {
        self.hall_pre_delay.played()
    }

    pub fn set_hall_pre_delay(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.hall_pre_delay.set(milliseconds)
    }

    /// Every other program's pre-delay, in milliseconds.
    pub fn pre_delay(&self) -> i64 {
        self.pre_delay.played()
    }

    pub fn set_pre_delay(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.pre_delay.set(milliseconds)
    }

    /// Where the listener stands in the stereo room, from front to back.
    pub fn hall_position(&self) -> i64 {
        self.hall_position.played()
    }

    pub fn set_hall_position(&mut self, position: Option<i64>) -> Result<(), Refusal> {
        self.hall_position.set(position)
    }

    /// Where the listener stands in the room, from front to back.
    pub fn position(&self) -> i64 {
        self.position.played()
    }

    pub fn set_position(&mut self, position: Option<i64>) -> Result<(), Refusal> {
        self.position.set(position)
    }

    /// The word of the stereo room's diffusion.
    pub fn diffusion(&self) -> &'static str {
        self.diffusion.played()
    }

    pub fn set_diffusion(&mut self, diffusion: Option<&str>) -> Result<(), Refusal> {
        self.diffusion.set(diffusion)
    }

    /// How far the stereo room's bass falls faster or slower than its mids.
    pub fn low_factor(&self) -> i64 {
        self.low_factor.played()
    }

    pub fn set_low_factor(&mut self, factor: Option<i64>) -> Result<(), Refusal> {
        self.low_factor.set(factor)
    }

    /// Where the stereo room's bass starts, in hertz.
    pub fn low_rolloff(&self) -> i64 {
        self.low_rolloff.played()
    }

    pub fn set_low_rolloff(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.low_rolloff.set(hertz)
    }

    /// How far the stereo room's treble falls faster than its mids.
    pub fn high_factor(&self) -> i64 {
        self.high_factor.played()
    }

    pub fn set_high_factor(&mut self, factor: Option<i64>) -> Result<(), Refusal> {
        self.high_factor.set(factor)
    }

    /// Where the stereo room's treble starts, in hertz.
    pub fn high_rolloff(&self) -> i64 {
        self.high_rolloff.played()
    }

    pub fn set_high_rolloff(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.high_rolloff.set(hertz)
    }

    /// How much of it is mixed in, in percent.
    pub fn mix(&self) -> i64 {
        self.mix.played()
    }

    pub fn set_mix(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.mix.set(percent)
    }

    fn is_stereo_room(&self) -> bool {
        self.program() == Reverb2Program::StereoRoom
    }

    fn is_room(&self) -> bool {
        self.program() == Reverb2Program::Room
    }

    fn is_room_or_plate(&self) -> bool {
        matches!(self.program(), Reverb2Program::Room | Reverb2Program::Plate)
    }

    fn is_dense_plate(&self) -> bool {
        self.program() == Reverb2Program::DensePlate
    }

    fn is_not_stereo_room(&self) -> bool {
        !self.is_stereo_room()
    }

    /// Its numbers, in its description's order after its Program, but for its Diffusion.
    fn numbers(&self) -> Vec<Whole> {
        vec![
            self.hall_decay,
            self.decay,
            self.dense_decay,
            self.hall_pre_delay,
            self.pre_delay,
            self.hall_position,
            self.position,
        ]
    }

    /// Its roll-offs, in its description's order after its Diffusion.
    fn rolloffs(&self) -> Vec<Whole> {
        vec![self.low_factor, self.low_rolloff, self.high_factor, self.high_rolloff]
    }
}

/// A row shown only while the program is one of those it acts in.
fn shown_when(
    mut row: Row<Reverb2Effect, ()>,
    acts: fn(&Reverb2Effect) -> bool,
) -> Row<Reverb2Effect, ()> {
    row.shown = Shown::when(acts);
    row
}

impl Edited for Reverb2Effect {
    fn from_data(data: &Data) -> Reverb2Effect {
        Reverb2Effect {
            program: Chosen::read(&PROGRAM, data),
            hall_decay: Whole::read(&HALL_DECAY, data),
            decay: Whole::read(&DECAY, data),
            dense_decay: Whole::read(&DENSE_DECAY, data),
            hall_pre_delay: Whole::read(&HALL_PRE_DELAY, data),
            pre_delay: Whole::read(&PRE_DELAY, data),
            hall_position: Whole::read(&HALL_POSITION, data),
            position: Whole::read(&POSITION, data),
            diffusion: Listed::read(&DIFFUSION, data),
            low_factor: Whole::read(&LOW_FACTOR, data),
            low_rolloff: Whole::read(&LOW_ROLLOFF, data),
            high_factor: Whole::read(&HIGH_FACTOR, data),
            high_rolloff: Whole::read(&HIGH_ROLLOFF, data),
            mix: Whole::read_in(&REVERB2, &MIX, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.program.write(&mut written);
        for setting in self.numbers() {
            setting.write(&mut written);
        }
        self.diffusion.write(&mut written);
        for setting in self.rolloffs() {
            setting.write(&mut written);
        }
        self.mix.write(&mut written);
        part_data(constants::NAME, written)
    }

    fn tabs(&self) -> Vec<Tab<Reverb2Effect, ()>> {
        let stereo_room = Reverb2Effect::is_stereo_room;
        effect_tab(vec![
            self.program.row(|o: &Reverb2Effect| &o.program, |o, v| o.set_program(v)),
            shown_when(
                self.hall_decay.row(|o: &Reverb2Effect| &o.hall_decay, |o, v| o.set_hall_decay(v)),
                stereo_room,
            ),
            shown_when(
                self.decay.row(|o: &Reverb2Effect| &o.decay, |o, v| o.set_decay(v)),
                Reverb2Effect::is_room_or_plate,
            ),
            shown_when(
                self.dense_decay
                    .row(|o: &Reverb2Effect| &o.dense_decay, |o, v| o.set_dense_decay(v)),
                Reverb2Effect::is_dense_plate,
            ),
            shown_when(
                self.hall_pre_delay
                    .row(|o: &Reverb2Effect| &o.hall_pre_delay, |o, v| o.set_hall_pre_delay(v)),
                stereo_room,
            ),
            shown_when(
                self.pre_delay.row(|o: &Reverb2Effect| &o.pre_delay, |o, v| o.set_pre_delay(v)),
                Reverb2Effect::is_not_stereo_room,
            ),
            shown_when(
                self.hall_position
                    .row(|o: &Reverb2Effect| &o.hall_position, |o, v| o.set_hall_position(v)),
                stereo_room,
            ),
            shown_when(
                self.position.row(|o: &Reverb2Effect| &o.position, |o, v| o.set_position(v)),
                Reverb2Effect::is_room,
            ),
            shown_when(
                self.diffusion.row(|o: &Reverb2Effect| &o.diffusion, |o, v| o.set_diffusion(v)),
                stereo_room,
            ),
            shown_when(
                self.low_factor.row(|o: &Reverb2Effect| &o.low_factor, |o, v| o.set_low_factor(v)),
                stereo_room,
            ),
            shown_when(
                self.low_rolloff
                    .row(|o: &Reverb2Effect| &o.low_rolloff, |o, v| o.set_low_rolloff(v)),
                stereo_room,
            ),
            shown_when(
                self.high_factor
                    .row(|o: &Reverb2Effect| &o.high_factor, |o, v| o.set_high_factor(v)),
                stereo_room,
            ),
            shown_when(
                self.high_rolloff
                    .row(|o: &Reverb2Effect| &o.high_rolloff, |o, v| o.set_high_rolloff(v)),
                stereo_room,
            ),
            self.mix.row(|o: &Reverb2Effect| &o.mix, |o, v| o.set_mix(v)),
        ])
    }
}

#[cfg(test)]
mod settings_tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn reverb_twos_settings_come_back_from_their_data_with_defaults_left_out() {
        let long = 80;
        let set = part_of(
            constants::NAME,
            &[
                (constants::PROGRAM, Data::text(constants::PLATE)),
                (constants::DECAY, Data::whole(long)),
            ],
        );
        a_round_trip_keeps_what_is_set::<Reverb2Effect>(&set);
        let starting = Reverb2Effect::from_data(&part_of(constants::NAME, &[]));
        assert_eq!(starting.to_data(), part_of(constants::NAME, &[]));
    }

    #[test]
    fn reverb_twos_room_position_refuses_past_the_rooms_back() {
        let mut reverb = Reverb2Effect::from_data(&part_of(constants::NAME, &[]));
        let (back, past_it) = (7, 8);
        assert!(reverb.set_position(Some(back)).is_ok());
        assert!(reverb.set_position(Some(past_it)).is_err());
        assert_eq!(reverb.position(), back);
    }
}
