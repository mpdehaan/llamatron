// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chip steps' settings as an object: the level it starts at, its pace, and which way it steps.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::Word;

use super::{ChipSteps, LEVEL_DIRECTION, LEVEL_PACE, START_LEVEL};
use crate::constants::file_format::ChipDirection;
use crate::constants::spec;
use crate::settings::{part_data, Chosen, Whole, Written};
use crate::synth::envelopes::{envelope_tab, EnvelopePart};

/// Which way the chip steps its level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepDirection {
    Down,
    Up,
}

impl Word for StepDirection {
    const ALL: &'static [StepDirection] = &[StepDirection::Down, StepDirection::Up];
    const WORDS: &'static [&'static str] = &[ChipDirection::DOWN, ChipDirection::UP];
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChipStepsEnvelope {
    start_level: Whole,
    level_pace: Whole,
    level_direction: Chosen<StepDirection>,
}

impl ChipStepsEnvelope {
    /// The level it starts at, of the chip's sixteen, from 0 to 15.
    pub fn start_level(&self) -> i64 {
        self.start_level.played()
    }

    pub fn set_start_level(&mut self, level: Option<i64>) -> Result<(), Refusal> {
        self.start_level.set(level)
    }

    /// How many ticks each step takes, from 1 to 7; 0 holds its level.
    pub fn level_pace(&self) -> i64 {
        self.level_pace.played()
    }

    pub fn set_level_pace(&mut self, pace: Option<i64>) -> Result<(), Refusal> {
        self.level_pace.set(pace)
    }

    pub fn level_direction(&self) -> StepDirection {
        self.level_direction.played()
    }

    pub fn set_level_direction(&mut self, direction: Option<StepDirection>) -> Result<(), Refusal> {
        self.level_direction.set(direction)
    }

    /// The envelope as the voice plays it.
    pub fn compiled(&self) -> EnvelopePart {
        EnvelopePart::ChipSteps(ChipSteps {
            start_level: self.start_level.as_read(),
            pace: self.level_pace.as_read(),
            up: self.level_direction() == StepDirection::Up,
        })
    }
}

impl Edited for ChipStepsEnvelope {
    fn from_data(data: &Data) -> ChipStepsEnvelope {
        ChipStepsEnvelope {
            start_level: Whole::read(&START_LEVEL, data),
            level_pace: Whole::read(&LEVEL_PACE, data),
            level_direction: Chosen::read(&LEVEL_DIRECTION, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.start_level.write(&mut written);
        self.level_pace.write(&mut written);
        self.level_direction.write(&mut written);
        part_data(spec::CHIP_STEPS, written)
    }

    fn tabs(&self) -> Vec<Tab<ChipStepsEnvelope, ()>> {
        envelope_tab(vec![
            self.start_level
                .row(|o: &ChipStepsEnvelope| &o.start_level, |o, v| o.set_start_level(v)),
            self.level_pace.row(|o: &ChipStepsEnvelope| &o.level_pace, |o, v| o.set_level_pace(v)),
            self.level_direction
                .row(|o: &ChipStepsEnvelope| &o.level_direction, |o, v| o.set_level_direction(v)),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn chip_steps_settings_come_back_from_their_data_with_defaults_left_out() {
        let (quiet, quick) = (4, 2);
        let set = part_of(
            spec::CHIP_STEPS,
            &[
                (spec::START_LEVEL, Data::whole(quiet)),
                (spec::LEVEL_PACE, Data::whole(quick)),
                (spec::LEVEL_DIRECTION, Data::text(ChipDirection::UP)),
            ],
        );
        a_round_trip_keeps_what_is_set::<ChipStepsEnvelope>(&set);
        let starting = ChipStepsEnvelope::from_data(&part_of(spec::CHIP_STEPS, &[]));
        assert_eq!(starting.to_data(), part_of(spec::CHIP_STEPS, &[]));
    }

    #[test]
    fn chip_steps_pace_refuses_more_than_seven_ticks() {
        let mut steps = ChipStepsEnvelope::from_data(&part_of(spec::CHIP_STEPS, &[]));
        let (slowest, past_it) = (7, 8);
        assert!(steps.set_level_pace(Some(slowest)).is_ok());
        assert!(steps.set_level_pace(Some(past_it)).is_err());
        assert_eq!(steps.level_pace(), slowest);
    }
}
