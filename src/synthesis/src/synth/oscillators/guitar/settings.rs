// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's settings as an object: the guitar and how it is played, its Electric mode's pickups and tone, and the
//! fretting hand that places hand-written notes.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::fingering::FrettingHand;
use super::{
    constants as words, text, BEND_AMOUNT, BEND_TIME, BODY, HARDNESS, LET_RING, MODE,
    PALM_MUTE_DEPTH, PICKUPS, PICKUP_TYPE, PICK_POSITION, PLAYED_WITH, POSITION, STRINGS, TONE,
    TUNING,
};
use crate::constants::tabs;
use crate::registry::part_heading;
use crate::synth::oscillators::{CompiledOscillators, OscillatorSettings};
use crate::FULL_PERCENT;

/// What the Guitar is: today only an electric guitar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GuitarMode {
    Electric,
}

impl ClosedSet for GuitarMode {
    const ALL: &'static [GuitarMode] = &[GuitarMode::Electric];
    const WORDS: &'static [&'static str] = &[words::ELECTRIC];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// What sets the strings moving.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlayedWith {
    Plectrum,
    Fingers,
    Tapping,
}

impl ClosedSet for PlayedWith {
    const ALL: &'static [PlayedWith] =
        &[PlayedWith::Plectrum, PlayedWith::Fingers, PlayedWith::Tapping];
    const WORDS: &'static [&'static str] = &[words::PLECTRUM, words::FINGERS, words::TAPPING];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// How far the Bend technique raises a note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BendAmount {
    HalfStep,
    WholeStep,
    StepAndAHalf,
}

impl ClosedSet for BendAmount {
    const ALL: &'static [BendAmount] =
        &[BendAmount::HalfStep, BendAmount::WholeStep, BendAmount::StepAndAHalf];
    const WORDS: &'static [&'static str] =
        &[words::HALF_STEP, words::WHOLE_STEP, words::STEP_AND_A_HALF];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// The semitones a half step, a whole step and a step and a half are.
const HALF_STEP_SEMITONES: f64 = 1.0;
const WHOLE_STEP_SEMITONES: f64 = 2.0;
const STEP_AND_A_HALF_SEMITONES: f64 = 3.0;

impl BendAmount {
    /// The semitones it raises a note by.
    pub(crate) fn semitones(self) -> f64 {
        match self {
            BendAmount::HalfStep => HALF_STEP_SEMITONES,
            BendAmount::WholeStep => WHOLE_STEP_SEMITONES,
            BendAmount::StepAndAHalf => STEP_AND_A_HALF_SEMITONES,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GuitarOscillators {
    settings: Settings,
}

impl GuitarOscillators {
    /// A percent setting's value as a share from 0 to 1.
    pub(super) fn share_of(&self, setting: &Setting<WholeKind>) -> f64 {
        (self.get(setting) as f64 / FULL_PERCENT as f64).clamp(0.0, 1.0)
    }

    /// The fretting hand its Fingering column sets, which places hand-written notes.
    pub(crate) fn fretting_hand(&self) -> FrettingHand {
        FrettingHand { tuning: self.get(&TUNING), capo: 0, position: self.get(&POSITION) }
    }
}

impl HasSettings for GuitarOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for GuitarOscillators {
    fn of(settings: Settings) -> GuitarOscillators {
        GuitarOscillators { settings }
    }

    /// Three columns: the guitar and how it is played, its Electric mode, and the fretting hand.
    fn layout() -> ObjectLayout<GuitarOscillators> {
        let guitar = vec![
            ObjectSetting::of(&MODE),
            ObjectSetting::of(&PLAYED_WITH),
            ObjectSetting::of(&PICK_POSITION),
            ObjectSetting::of(&HARDNESS),
            ObjectSetting::of(&STRINGS),
            ObjectSetting::of(&PALM_MUTE_DEPTH),
            ObjectSetting::of(&LET_RING),
            ObjectSetting::of(&BEND_AMOUNT),
            ObjectSetting::of(&BEND_TIME),
        ];
        let electric = vec![
            ObjectSetting::of(&PICKUPS),
            ObjectSetting::of(&PICKUP_TYPE),
            ObjectSetting::of(&TONE),
            ObjectSetting::of(&BODY),
        ];
        let fingering = vec![ObjectSetting::of(&TUNING), ObjectSetting::of(&POSITION)];
        ObjectLayout::columns(
            tabs::OSCILLATORS,
            vec![
                (text::MSG_GUITAR_HEADING, guitar),
                (text::MSG_ELECTRIC_HEADING, electric),
                (text::MSG_FINGERING_HEADING, fingering),
            ],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(words::NAME)
    }
}

impl OscillatorSettings for GuitarOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        CompiledOscillators::Guitar(Box::new(super::GuitarSound::compiled(self, rate)))
    }
}
