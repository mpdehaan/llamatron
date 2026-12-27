// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reverb 2's settings as an object: its Program, each program's decay, pre-delay and position, the stereo room's
//! diffusion and its low and high roll-offs, and its block's Mix. Each program shows only the settings it has.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{
    constants, DECAY, DENSE_DECAY, DIFFUSION, HALL_DECAY, HALL_POSITION, HALL_PRE_DELAY,
    HIGH_FACTOR, HIGH_ROLLOFF, LOW_FACTOR, LOW_ROLLOFF, MIX, POSITION, PRE_DELAY, PROGRAM,
};
use crate::constants::tabs;
use crate::registry::part_heading;

/// Reverb 2's programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reverb2Program {
    StereoRoom,
    Room,
    Plate,
    DensePlate,
}

impl ClosedSet for Reverb2Program {
    const ALL: &'static [Reverb2Program] = &[
        Reverb2Program::StereoRoom,
        Reverb2Program::Room,
        Reverb2Program::Plate,
        Reverb2Program::DensePlate,
    ];
    const WORDS: &'static [&'static str] =
        &[constants::STEREO_ROOM, constants::ROOM, constants::PLATE, constants::DENSE_PLATE];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// How much a hall's input diffusers smear its echoes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HallDiffusion {
    Low,
    Medium,
    High,
}

impl ClosedSet for HallDiffusion {
    const ALL: &'static [HallDiffusion] =
        &[HallDiffusion::Low, HallDiffusion::Medium, HallDiffusion::High];
    const WORDS: &'static [&'static str] = &[constants::LOW, constants::MEDIUM, constants::HIGH];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Reverb2Effect {
    settings: Settings,
}

impl Reverb2Effect {
    fn is_stereo_room(&self) -> bool {
        self.get(&PROGRAM) == Reverb2Program::StereoRoom
    }

    fn is_room(&self) -> bool {
        self.get(&PROGRAM) == Reverb2Program::Room
    }

    fn is_room_or_plate(&self) -> bool {
        matches!(self.get(&PROGRAM), Reverb2Program::Room | Reverb2Program::Plate)
    }

    fn is_dense_plate(&self) -> bool {
        self.get(&PROGRAM) == Reverb2Program::DensePlate
    }

    fn is_not_stereo_room(&self) -> bool {
        !self.is_stereo_room()
    }
}

impl HasSettings for Reverb2Effect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for Reverb2Effect {
    fn of(settings: Settings) -> Reverb2Effect {
        Reverb2Effect { settings }
    }

    fn layout() -> ObjectLayout<Reverb2Effect> {
        let hall = Reverb2Effect::is_stereo_room;
        let entries = vec![
            ObjectSetting::of(&PROGRAM),
            ObjectSetting::of(&HALL_DECAY).when(hall),
            ObjectSetting::of(&DECAY).when(Reverb2Effect::is_room_or_plate),
            ObjectSetting::of(&DENSE_DECAY).when(Reverb2Effect::is_dense_plate),
            ObjectSetting::of(&HALL_PRE_DELAY).when(hall),
            ObjectSetting::of(&PRE_DELAY).when(Reverb2Effect::is_not_stereo_room),
            ObjectSetting::of(&HALL_POSITION).when(hall),
            ObjectSetting::of(&POSITION).when(Reverb2Effect::is_room),
            ObjectSetting::of(&DIFFUSION).when(hall),
            ObjectSetting::of(&LOW_FACTOR).when(hall),
            ObjectSetting::of(&LOW_ROLLOFF).when(hall),
            ObjectSetting::of(&HIGH_FACTOR).when(hall),
            ObjectSetting::of(&HIGH_ROLLOFF).when(hall),
            ObjectSetting::of(&MIX),
        ];
        ObjectLayout::column(tabs::FX, entries).with_first(&[PROGRAM.id(), DIFFUSION.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
