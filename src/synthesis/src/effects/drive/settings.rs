// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drive's settings as an object: its Curve and Amount, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{DriveCurve, AMOUNT, CURVE, MIX};
use crate::constants::{spec, tabs};
use crate::registry::part_heading;

impl ClosedSet for DriveCurve {
    const ALL: &'static [DriveCurve] =
        &[DriveCurve::Soft, DriveCurve::Warm, DriveCurve::Hard, DriveCurve::Fold, DriveCurve::Wrap];
    const WORDS: &'static [&'static str] =
        &[spec::SOFT, spec::WARM, spec::HARD, spec::FOLD, spec::WRAP];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DriveEffect {
    settings: Settings,
}

impl HasSettings for DriveEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for DriveEffect {
    fn of(settings: Settings) -> DriveEffect {
        DriveEffect { settings }
    }

    fn layout() -> ObjectLayout<DriveEffect> {
        ObjectLayout::column(
            tabs::FX,
            vec![ObjectSetting::of(&CURVE), ObjectSetting::of(&AMOUNT), ObjectSetting::of(&MIX)],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::DRIVE_EFFECT)
    }
}
