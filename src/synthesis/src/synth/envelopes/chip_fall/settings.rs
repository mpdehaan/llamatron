// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chip fall's settings as an object: its pace, and whether it loops.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;

use super::sound::Repeat;
use super::{ChipFall, LOOP, PACE};
use crate::constants::spec;
use crate::settings::{part_data, Flag, Whole, Written};
use crate::synth::envelopes::{envelope_tab, EnvelopePart};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChipFallEnvelope {
    pace: Whole,
    looped: Flag,
}

impl ChipFallEnvelope {
    /// How slowly it falls, from 0 (fastest) to 15.
    pub fn pace(&self) -> i64 {
        self.pace.played()
    }

    pub fn set_pace(&mut self, pace: Option<i64>) -> Result<(), Refusal> {
        self.pace.set(pace)
    }

    /// Whether it falls again and again rather than once.
    pub fn looped(&self) -> bool {
        self.looped.played()
    }

    pub fn set_looped(&mut self, looped: Option<bool>) {
        self.looped.set(looped);
    }

    /// The envelope as the voice plays it.
    pub fn compiled(&self) -> EnvelopePart {
        let repeat = if self.looped() { Repeat::Loop } else { Repeat::Once };
        EnvelopePart::ChipFall(ChipFall { pace: self.pace.as_read(), repeat })
    }
}

impl Edited for ChipFallEnvelope {
    fn from_data(data: &Data) -> ChipFallEnvelope {
        ChipFallEnvelope { pace: Whole::read(&PACE, data), looped: Flag::read(&LOOP, data) }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.pace.write(&mut written);
        self.looped.write(&mut written);
        part_data(spec::CHIP_FALL, written)
    }

    fn tabs(&self) -> Vec<Tab<ChipFallEnvelope, ()>> {
        envelope_tab(vec![
            self.pace.row(|o: &ChipFallEnvelope| &o.pace, |o, v| o.set_pace(v)),
            self.looped.row(|o: &ChipFallEnvelope| &o.looped, |o, v| o.set_looped(v)),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_chip_falls_settings_come_back_from_their_data_with_defaults_left_out() {
        let quick = 3;
        let set = part_of(
            spec::CHIP_FALL,
            &[(spec::LEVEL_PACE, Data::whole(quick)), (spec::LOOP, Data::Bool(true))],
        );
        a_round_trip_keeps_what_is_set::<ChipFallEnvelope>(&set);
        let starting = ChipFallEnvelope::from_data(&part_of(spec::CHIP_FALL, &[]));
        assert_eq!(starting.to_data(), part_of(spec::CHIP_FALL, &[]));
    }

    #[test]
    fn a_chip_falls_pace_refuses_more_than_its_slowest() {
        let mut fall = ChipFallEnvelope::from_data(&part_of(spec::CHIP_FALL, &[]));
        let (slowest, past_it) = (15, 16);
        assert!(fall.set_pace(Some(slowest)).is_ok());
        assert!(fall.set_pace(Some(past_it)).is_err());
        assert_eq!(fall.pace(), slowest);
    }
}
