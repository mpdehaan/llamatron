// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The color of the display's light, as the global settings have it, so that it is the same the next time the program
//! starts, and the edit that steps it.

use llamatron_core::editing::described::{HasSettings as _, ObjectSetting};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::window::ActionTitle;

use super::GlobalSettings;
use crate::addresses::scope::EditScope;
use crate::commands::operation::{Change, Operation, Request};
use crate::commands::outcome::Outcome;
use crate::file::constants::file_format::{GlassColorWords, GlobalWords};

#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlassColor {
    Green,
    Blue,
}

/// The colors in the order that the paint roller steps through them.
impl ClosedSet for GlassColor {
    const ALL: &'static [GlassColor] = &[GlassColor::Green, GlassColor::Blue];
    const WORDS: &'static [&'static str] = &[GlassColorWords::GREEN, GlassColorWords::BLUE];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// The paint roller and its key alone change it: no row shows it, so its label is its name in the file.
pub static GLASS_COLOR: Setting<ChoiceKind<GlassColor>> =
    Setting::new(GlobalWords::GLASS_COLOR, GlobalWords::GLASS_COLOR, ChoiceKind::as_written())
        .defaulting_to(GlassColor::Green);

/// A press of the paint roller.
pub static NEXT_GLASS_COLOR: Operation =
    Operation::immediate(ActionTitle::GLASS_COLOR, Change::Edit(step_glass_color));

pub(super) fn glass_color_entry() -> ObjectSetting<GlobalSettings, ()> {
    ObjectSetting::of(&GLASS_COLOR)
}

fn step_glass_color(
    scope: &mut EditScope<'_>,
    _: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let next = scope.global.get(&GLASS_COLOR).cycle(1);
    scope.global.set(&GLASS_COLOR, Some(next))?;
    Ok(Outcome::default())
}
