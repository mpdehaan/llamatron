// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Stringy's settings as an object: its six sections, each a level in percent, and its tone: the keys' Crescendo and
//! Sustain, the formants' Brightness, the second master's Detune and the Age of its parts.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_strings::synths;

use super::{
    constants, text, AGE, BASS, BRIGHTNESS, CELLO, CRESCENDO, DETUNE, HORN, SUSTAIN, TRUMPET,
    VIOLA, VIOLIN,
};
use crate::registry::part_heading;
use crate::synth::oscillators::{CompiledOscillators, OscillatorSettings};
use crate::FULL_PERCENT;

/// The sections, in the order the page shows them.
pub(super) static SECTIONS: [&Setting<WholeKind>; super::sound::SECTION_COUNT] =
    [&VIOLIN, &VIOLA, &CELLO, &BASS, &HORN, &TRUMPET];

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StringyOscillators {
    settings: Settings,
}

impl StringyOscillators {
    /// A percent setting's value as a share from 0 to 1.
    pub(super) fn share_of(&self, setting: &Setting<WholeKind>) -> f64 {
        (self.get(setting) as f64 / FULL_PERCENT as f64).clamp(0.0, 1.0)
    }
}

impl HasSettings for StringyOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for StringyOscillators {
    fn of(settings: Settings) -> StringyOscillators {
        StringyOscillators { settings }
    }

    /// Two columns: the sections, and the tone they share.
    fn layout() -> ObjectLayout<StringyOscillators> {
        let sections = SECTIONS.iter().map(|section| ObjectSetting::of(*section)).collect();
        let tone = vec![
            ObjectSetting::of(&CRESCENDO),
            ObjectSetting::of(&SUSTAIN),
            ObjectSetting::of(&BRIGHTNESS),
            ObjectSetting::of(&DETUNE),
            ObjectSetting::of(&AGE),
        ];
        ObjectLayout::columns(
            synths::MSG_OSCILLATORS_TAB,
            vec![
                (Some(text::MSG_SECTIONS_HEADING), sections),
                (Some(text::MSG_TONE_HEADING), tone),
            ],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}

impl OscillatorSettings for StringyOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        CompiledOscillators::Stringy(Box::new(super::Stringy::compiled(self, rate)))
    }
}
