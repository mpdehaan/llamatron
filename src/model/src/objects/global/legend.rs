// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether the window shows its legend, as the global settings have it, so that it is the same the next time the program
//! starts, and the edit that shows or hides it.

use llamatron_core::editing::described::{HasSettings as _, ObjectSetting};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::Setting;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::window::ActionTitle;

use super::GlobalSettings;
use crate::addresses::scope::EditScope;
use crate::commands::operation::{Change, Operation, Request};
use crate::commands::outcome::Outcome;
use crate::file::constants::file_format::GlobalWords;

/// Whether the legend at the foot of the glass is shown. Its square button alone changes it: no row shows it, so its
/// label is its name in the file.
pub static LEGEND: Setting<FlagKind> =
    Setting::new(GlobalWords::LEGEND, GlobalWords::LEGEND, FlagKind).defaulting_to(true);

/// A click on the legend's square: the legend shown or hidden.
pub static TOGGLE_LEGEND: Operation =
    Operation::immediate(ActionTitle::LEGEND, Change::Edit(toggle_legend));

/// Whether the legend is shown, as the global settings' file has it.
pub(super) fn legend_entry() -> ObjectSetting<GlobalSettings, ()> {
    ObjectSetting::of(&LEGEND)
}

fn toggle_legend(
    scope: &mut EditScope<'_>,
    _: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let is_shown = scope.global.get(&LEGEND);
    scope.global.set(&LEGEND, Some(!is_shown))?;
    Ok(Outcome::default())
}
