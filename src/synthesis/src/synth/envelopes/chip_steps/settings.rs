// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chip steps' settings as an object: the level it starts at, its pace, and which way it steps.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{ChipSteps, LEVEL_DIRECTION, LEVEL_PACE, START_LEVEL};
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

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ChipStepsEnvelope {
    settings: Settings,
}

impl ChipStepsEnvelope {
    /// The envelope as the voice plays it.
    pub(crate) fn compiled(&self) -> CompiledEnvelope {
        CompiledEnvelope::ChipSteps(ChipSteps {
            start_level: self.get(&START_LEVEL) as f64,
            pace: self.get(&LEVEL_PACE) as f64,
            up: self.get(&LEVEL_DIRECTION) == ChipStepDirection::Up,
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
            ObjectSetting::of(&START_LEVEL),
            ObjectSetting::of(&LEVEL_PACE),
            ObjectSetting::of(&LEVEL_DIRECTION),
        ])
        .with_first(&[LEVEL_DIRECTION.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::CHIP_STEPS)
    }
}
