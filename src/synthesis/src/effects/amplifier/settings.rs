// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Amplifier's settings as an object: its Model and Cabinet, the amplifier's own controls, the microphone's place,
//! and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::cabinets::{SpeakerCabinet, CABINET_WORDS};
use super::models::{AmplifierModel, MODEL_WORDS};
use super::{
    constants, BASS, BASS_DRIVE, CABINET, GAIN, MASTER, MIC_POSITION, MIDDLE, MIX, MODEL, PRESENCE,
    TREBLE,
};
use crate::constants::tabs;
use crate::registry::part_heading;

impl ClosedSet for AmplifierModel {
    const ALL: &'static [AmplifierModel] = &[AmplifierModel::British];
    const WORDS: &'static [&'static str] = MODEL_WORDS;
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl ClosedSet for SpeakerCabinet {
    const ALL: &'static [SpeakerCabinet] = &[SpeakerCabinet::ClosedVintage, SpeakerCabinet::Off];
    const WORDS: &'static [&'static str] = CABINET_WORDS;
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AmplifierEffect {
    settings: Settings,
}

impl HasSettings for AmplifierEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for AmplifierEffect {
    fn of(settings: Settings) -> AmplifierEffect {
        AmplifierEffect { settings }
    }

    fn layout() -> ObjectLayout<AmplifierEffect> {
        ObjectLayout::column(
            tabs::FX,
            vec![
                ObjectSetting::of(&MODEL),
                ObjectSetting::of(&CABINET),
                ObjectSetting::of(&GAIN),
                ObjectSetting::of(&BASS_DRIVE),
                ObjectSetting::of(&BASS),
                ObjectSetting::of(&MIDDLE),
                ObjectSetting::of(&TREBLE),
                ObjectSetting::of(&PRESENCE),
                ObjectSetting::of(&MASTER),
                ObjectSetting::of(&MIC_POSITION),
                ObjectSetting::of(&MIX),
            ],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
