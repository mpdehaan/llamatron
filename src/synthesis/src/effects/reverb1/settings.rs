// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reverb 1's settings as an object: its Program, its bass and mid decays and the crossover between them, its treble
//! decay, its depth and pre-delay, its diffusion, its two switches, and its block's Mix. The chorus program has no
//! decays, crossover, diffusion or switches of its own, so their rows hide while it is chosen.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::Row;
use llamatron_core::editing::shown::Shown;
use llamatron_core::editing::tab::Tab;

use super::{
    constants, BASS, CROSSOVER, DECAY_OPTIMUM, DEPTH, DIFFUSION, MID, MODE_ENHANCE, PRE_DELAY,
    PROGRAM, REVERB1, TREBLE_DECAY,
};
use crate::effects::{effect_tab, MIX};
use crate::settings::{part_data, Flag, Listed, Whole, Written};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reverb1Effect {
    program: Listed,
    bass: Whole,
    mid: Whole,
    crossover: Whole,
    treble_decay: Whole,
    depth: Whole,
    pre_delay: Whole,
    diffusion: Whole,
    mode_enhance: Flag,
    decay_optimum: Flag,
    mix: Whole,
}

impl Reverb1Effect {
    /// The word of its Program.
    pub fn program(&self) -> &'static str {
        self.program.played()
    }

    pub fn set_program(&mut self, program: Option<&str>) -> Result<(), Refusal> {
        self.program.set(program)
    }

    /// How long its bass takes to fall, in tenths of a second.
    pub fn bass(&self) -> i64 {
        self.bass.played()
    }

    pub fn set_bass(&mut self, tenths: Option<i64>) -> Result<(), Refusal> {
        self.bass.set(tenths)
    }

    /// How long its mids take to fall, in tenths of a second.
    pub fn mid(&self) -> i64 {
        self.mid.played()
    }

    pub fn set_mid(&mut self, tenths: Option<i64>) -> Result<(), Refusal> {
        self.mid.set(tenths)
    }

    /// Where its bass decay gives way to its mid decay, in hertz.
    pub fn crossover(&self) -> i64 {
        self.crossover.played()
    }

    pub fn set_crossover(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.crossover.set(hertz)
    }

    /// Where its treble starts falling faster, in hertz.
    pub fn treble_decay(&self) -> i64 {
        self.treble_decay.played()
    }

    pub fn set_treble_decay(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.treble_decay.set(hertz)
    }

    /// How far away it sounds, from near to far.
    pub fn depth(&self) -> i64 {
        self.depth.played()
    }

    pub fn set_depth(&mut self, depth: Option<i64>) -> Result<(), Refusal> {
        self.depth.set(depth)
    }

    /// How long before it starts, in milliseconds.
    pub fn pre_delay(&self) -> i64 {
        self.pre_delay.played()
    }

    pub fn set_pre_delay(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.pre_delay.set(milliseconds)
    }

    /// How dense its echoes are.
    pub fn diffusion(&self) -> i64 {
        self.diffusion.played()
    }

    pub fn set_diffusion(&mut self, diffusion: Option<i64>) -> Result<(), Refusal> {
        self.diffusion.set(diffusion)
    }

    /// Whether it lifts its room's modes.
    pub fn mode_enhance(&self) -> bool {
        self.mode_enhance.played()
    }

    pub fn set_mode_enhance(&mut self, on: Option<bool>) {
        self.mode_enhance.set(on);
    }

    /// Whether its decay follows the level it is fed.
    pub fn decay_optimum(&self) -> bool {
        self.decay_optimum.played()
    }

    pub fn set_decay_optimum(&mut self, on: Option<bool>) {
        self.decay_optimum.set(on);
    }

    /// How much of it is mixed in, in percent.
    pub fn mix(&self) -> i64 {
        self.mix.played()
    }

    pub fn set_mix(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.mix.set(percent)
    }

    /// Whether its program reverberates, as every program but the chorus does.
    fn reverberates(&self) -> bool {
        self.program() != constants::CHORUS
    }
}

/// A row shown only while the program reverberates.
fn reverberating(mut row: Row<Reverb1Effect, ()>) -> Row<Reverb1Effect, ()> {
    row.shown = Shown::when(Reverb1Effect::reverberates);
    row
}

impl Edited for Reverb1Effect {
    fn from_data(data: &Data) -> Reverb1Effect {
        Reverb1Effect {
            program: Listed::read(&PROGRAM, data),
            bass: Whole::read(&BASS, data),
            mid: Whole::read(&MID, data),
            crossover: Whole::read(&CROSSOVER, data),
            treble_decay: Whole::read(&TREBLE_DECAY, data),
            depth: Whole::read(&DEPTH, data),
            pre_delay: Whole::read(&PRE_DELAY, data),
            diffusion: Whole::read(&DIFFUSION, data),
            mode_enhance: Flag::read(&MODE_ENHANCE, data),
            decay_optimum: Flag::read(&DECAY_OPTIMUM, data),
            mix: Whole::read_in(&REVERB1, &MIX, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.program.write(&mut written);
        let numbers = [
            self.bass,
            self.mid,
            self.crossover,
            self.treble_decay,
            self.depth,
            self.pre_delay,
            self.diffusion,
        ];
        for setting in numbers {
            setting.write(&mut written);
        }
        self.mode_enhance.write(&mut written);
        self.decay_optimum.write(&mut written);
        self.mix.write(&mut written);
        part_data(constants::NAME, written)
    }

    fn tabs(&self) -> Vec<Tab<Reverb1Effect, ()>> {
        effect_tab(vec![
            self.program.row(|o: &Reverb1Effect| &o.program, |o, v| o.set_program(v)),
            reverberating(self.bass.row(|o: &Reverb1Effect| &o.bass, |o, v| o.set_bass(v))),
            reverberating(self.mid.row(|o: &Reverb1Effect| &o.mid, |o, v| o.set_mid(v))),
            reverberating(
                self.crossover.row(|o: &Reverb1Effect| &o.crossover, |o, v| o.set_crossover(v)),
            ),
            self.treble_decay
                .row(|o: &Reverb1Effect| &o.treble_decay, |o, v| o.set_treble_decay(v)),
            self.depth.row(|o: &Reverb1Effect| &o.depth, |o, v| o.set_depth(v)),
            self.pre_delay.row(|o: &Reverb1Effect| &o.pre_delay, |o, v| o.set_pre_delay(v)),
            reverberating(
                self.diffusion.row(|o: &Reverb1Effect| &o.diffusion, |o, v| o.set_diffusion(v)),
            ),
            reverberating(
                self.mode_enhance
                    .row(|o: &Reverb1Effect| &o.mode_enhance, |o, v| o.set_mode_enhance(v)),
            ),
            reverberating(
                self.decay_optimum
                    .row(|o: &Reverb1Effect| &o.decay_optimum, |o, v| o.set_decay_optimum(v)),
            ),
            self.mix.row(|o: &Reverb1Effect| &o.mix, |o, v| o.set_mix(v)),
        ])
    }
}

#[cfg(test)]
mod settings_tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn reverb_ones_settings_come_back_from_their_data_with_defaults_left_out() {
        let long_bass = 120;
        let set = part_of(
            constants::NAME,
            &[
                (constants::PROGRAM, Data::text(constants::CHORUS)),
                (constants::BASS, Data::whole(long_bass)),
            ],
        );
        a_round_trip_keeps_what_is_set::<Reverb1Effect>(&set);
        let starting = Reverb1Effect::from_data(&part_of(constants::NAME, &[]));
        assert_eq!(starting.to_data(), part_of(constants::NAME, &[]));
    }

    #[test]
    fn reverb_ones_program_refuses_one_it_does_not_offer() {
        let mut reverb = Reverb1Effect::from_data(&part_of(constants::NAME, &[]));
        let no_such_program = "cathedral_of_doom";
        assert!(reverb.set_program(Some(constants::CHORUS)).is_ok());
        assert!(reverb.set_program(Some(no_such_program)).is_err());
        assert_eq!(reverb.program(), constants::CHORUS);
    }
}
