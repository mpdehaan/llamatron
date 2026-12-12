// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chip fall's settings as an object: its pace, and whether it loops.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;

use super::sound::Repeat;
use super::{ChipFall, LOOP, PACE};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::envelopes::{envelope_layout, CompiledEnvelope};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ChipFallEnvelope {
    settings: Settings,
}

impl ChipFallEnvelope {
    /// The envelope as the voice plays it.
    pub(crate) fn compiled(&self) -> CompiledEnvelope {
        let repeat = if self.get(&LOOP) { Repeat::Loop } else { Repeat::Once };
        CompiledEnvelope::ChipFall(ChipFall { pace: self.get(&PACE) as f64, repeat })
    }
}

impl HasSettings for ChipFallEnvelope {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for ChipFallEnvelope {
    fn of(settings: Settings) -> ChipFallEnvelope {
        ChipFallEnvelope { settings }
    }

    fn layout() -> ObjectLayout<ChipFallEnvelope> {
        envelope_layout(vec![ObjectSetting::of(&PACE), ObjectSetting::of(&LOOP)])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::CHIP_FALL)
    }
}
