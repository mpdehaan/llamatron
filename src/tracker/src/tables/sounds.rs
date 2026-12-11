// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the instrument pages offer of a built-in sound: the engines each role may play, and the engine a kit starts
//! on.

use llamatron_model::file::constants::file_format::InstrumentRole;
use llamatron_synthesis::constants::spec;

use crate::constants::spec::PERCUSSION;

/// The engine a kit track's instrument starts on.
pub const KIT_ENGINE: &str = spec::KIT;

/// The first engine a role offers, which a new instrument of that role plays: Basic for a main track's, MechaDrum for a
/// drum track's.
pub fn first_engine(role: &str) -> &'static str {
    ENGINES_OF_ROLE
        .iter()
        .find(|(found, _)| *found == role)
        .and_then(|(_, engines)| engines.first().copied())
        .unwrap_or_default()
}

/// The engines an instrument of each role may play, the first the role's own.
pub static ENGINES_OF_ROLE: &[(&str, &[&str])] = &[
    (InstrumentRole::NORMAL, &[spec::BASIC, spec::ASHEVILLE, spec::SID, spec::POCKET, spec::OH3]),
    (PERCUSSION, &[spec::DRUM]),
];
