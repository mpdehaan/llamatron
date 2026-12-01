// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How each owner's settings are shown: one table an owner's kind, an entry a setting.

pub mod clip;

use crate::fields::owner::Owner;
use crate::fields::presentation::Presentation;

/// How one of an owner's settings is shown; a setting no table holds is shown by its name in the file.
pub fn of(owner: &Owner, setting: &'static str) -> Presentation {
    let table: &[Presentation] = match owner {
        Owner::Clip(..) => clip::SETTINGS,
        Owner::Track(_) | Owner::Scene(_) => &[],
    };
    let found = table.iter().find(|each| each.setting == setting);
    found.copied().unwrap_or(Presentation::of(setting, setting))
}
