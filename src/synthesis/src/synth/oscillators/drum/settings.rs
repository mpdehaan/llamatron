// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MechaDrum on a drum track as an object: its one drum voice in place of the oscillators.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout};
use llamatron_core::editing::settings::Settings;
use llamatron_strings::synths;
use llamatron_strings::utils::pairs::lookup;

use crate::constants::spec;
use crate::settings::part_heading;
use crate::synth::oscillators::drum_voice;
use crate::synth::text::MSG_PART_HEADINGS;

#[derive(Clone, Debug, PartialEq)]
pub struct DrumOscillators {
    settings: Settings,
}

impl HasSettings for DrumOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for DrumOscillators {
    fn of(settings: Settings) -> DrumOscillators {
        DrumOscillators { settings }
    }

    /// One tab of its voice, in a column headed as the oscillators' part: its Machine and Model, its Choke and Overlap,
    /// then its knobs.
    fn layout() -> ObjectLayout<DrumOscillators> {
        let heading = lookup(MSG_PART_HEADINGS, &spec::OSCILLATORS).copied();
        ObjectLayout::columns(synths::MSG_OSCILLATORS_TAB, vec![(heading, drum_voice::entries())])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::DRUM)
    }
}
