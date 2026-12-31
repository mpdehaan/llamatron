// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chip steps' settings as an object: its length, which way it steps, and whether it loops.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::sound::Repeat;
use super::{ChipSteps, LENGTH, LENGTHS_A_SECOND, LEVEL_DIRECTION, LOOP};
use crate::constants::file_format::ChipDirection;
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::envelopes::{envelope_layout, CompiledEnvelope};

/// Which way the chip steps its level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChipStepDirection {
    Down,
    Up,
}

impl ClosedSet for ChipStepDirection {
    const ALL: &'static [ChipStepDirection] = &[ChipStepDirection::Down, ChipStepDirection::Up];
    const WORDS: &'static [&'static str] = &[ChipDirection::DOWN, ChipDirection::UP];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

fn seconds_of(length: i64) -> f64 {
    length as f64 / LENGTHS_A_SECOND as f64
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ChipStepsEnvelope {
    settings: Settings,
}

impl ChipStepsEnvelope {
    /// The envelope as the voice plays it.
    pub(crate) fn compiled(&self) -> CompiledEnvelope {
        CompiledEnvelope::ChipSteps(ChipSteps {
            seconds: seconds_of(self.get(&LENGTH)),
            up: self.get(&LEVEL_DIRECTION) == ChipStepDirection::Up,
            repeat: if self.get(&LOOP) { Repeat::Loop } else { Repeat::Once },
        })
    }
}

impl HasSettings for ChipStepsEnvelope {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for ChipStepsEnvelope {
    fn of(settings: Settings) -> ChipStepsEnvelope {
        ChipStepsEnvelope { settings }
    }

    fn layout() -> ObjectLayout<ChipStepsEnvelope> {
        envelope_layout(vec![
            ObjectSetting::of(&LENGTH).heard_by(|_, _, length| seconds_of(length)),
            ObjectSetting::of(&LEVEL_DIRECTION),
            ObjectSetting::of(&LOOP),
        ])
        .with_first(&[LEVEL_DIRECTION.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::CHIP_STEPS)
    }
}
