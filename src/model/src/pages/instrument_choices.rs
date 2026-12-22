// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What is chosen on an instrument's page and stored in no set: the kit's voice whose settings it shows, and the
//! preset its Presets tab offers to load.

use crate::objects::instrument::preset_choice::PresetChoice;

/// The kit's voice an instrument's page shows the settings of as it opens, the first, as voices are numbered from 1.
pub const FIRST_VOICE: usize = 1;

/// The choices of an instrument's page: a kit's voice, by its number from 1, and a preset.
#[derive(Clone, Debug, PartialEq)]
pub struct InstrumentChoices {
    pub kit_voice: usize,
    pub preset: PresetChoice,
}

/// The page as it opens: on the kit's first voice, and on the synth's first preset.
impl Default for InstrumentChoices {
    fn default() -> InstrumentChoices {
        InstrumentChoices { kit_voice: FIRST_VOICE, preset: PresetChoice::default() }
    }
}
