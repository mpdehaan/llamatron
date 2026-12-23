// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Ultrasawrus's settings as an object: its Saws, their Spread and Width and the Low cut, and its layers, the octaves
//! up and down, the sub, the drive and the chorus.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{text, CHORUS, DRIVE, LOW_CUT, OCTAVE_DOWN, OCTAVE_UP, SAWS, SPREAD, SUB, WIDTH};
use crate::constants::{spec, tabs};
use crate::registry::part_heading;
use crate::synth::oscillators::{CompiledOscillators, OscillatorSettings};

/// How many saws the main stack holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Saws {
    Seven,
    Nine,
    Sixteen,
    ThirtyTwo,
    SixtyFour,
}

impl ClosedSet for Saws {
    const ALL: &'static [Saws] =
        &[Saws::Seven, Saws::Nine, Saws::Sixteen, Saws::ThirtyTwo, Saws::SixtyFour];
    const WORDS: &'static [&'static str] =
        &[spec::SEVEN, spec::NINE, spec::SIXTEEN, spec::THIRTY_TWO, spec::SIXTY_FOUR];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// How far the saws spread between the speakers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Width {
    Mono,
    Half,
    Wide,
}

impl ClosedSet for Width {
    const ALL: &'static [Width] = &[Width::Mono, Width::Half, Width::Wide];
    const WORDS: &'static [&'static str] = &[spec::MONO, spec::HALF, spec::WIDE];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// How deep a chorus the notes go through together, or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChorusAmount {
    Off,
    Light,
    Deep,
}

impl ClosedSet for ChorusAmount {
    const ALL: &'static [ChorusAmount] =
        &[ChorusAmount::Off, ChorusAmount::Light, ChorusAmount::Deep];
    const WORDS: &'static [&'static str] = &[spec::OFF, spec::LIGHT, spec::DEEP];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct UltrasawrusOscillators {
    settings: Settings,
}

impl HasSettings for UltrasawrusOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for UltrasawrusOscillators {
    fn of(settings: Settings) -> UltrasawrusOscillators {
        UltrasawrusOscillators { settings }
    }

    /// Two columns: the saws, and the layers over them.
    fn layout() -> ObjectLayout<UltrasawrusOscillators> {
        let saws = vec![
            ObjectSetting::of(&SAWS),
            ObjectSetting::of(&SPREAD),
            ObjectSetting::of(&WIDTH),
            ObjectSetting::of(&LOW_CUT),
        ];
        let layers = vec![
            ObjectSetting::of(&OCTAVE_UP),
            ObjectSetting::of(&OCTAVE_DOWN),
            ObjectSetting::of(&SUB),
            ObjectSetting::of(&DRIVE),
            ObjectSetting::of(&CHORUS),
        ];
        ObjectLayout::columns(
            tabs::OSCILLATORS,
            vec![(Some(text::MSG_SAWS_HEADING), saws), (Some(text::MSG_LAYERS_HEADING), layers)],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::ULTRASAWRUS)
    }
}

impl OscillatorSettings for UltrasawrusOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        super::compiled(self, rate)
    }
}
