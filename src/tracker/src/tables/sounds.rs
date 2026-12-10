// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the instrument pages offer of a built-in sound: the engines each role may play, the engine a kit starts on,
//! the types each part of a voice offers, and the SID envelope's attack times.

use llamatron_model::file::constants::file_format::InstrumentRole;
use llamatron_synthesis::constants::file_format::SoundSetting;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::OSCILLATORS;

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

/// The types a part of a voice offers, each its name and its name on the picker, from its kind's registry: Env 1,
/// which opens the Amp, is never off.
pub fn offered_types(part: &str) -> Vec<(&'static str, &'static str)> {
    use llamatron_synthesis::synth::{amp, envelopes, filters, oscillators};
    match part {
        OSCILLATORS => oscillators::offered(),
        spec::AMP => amp::offered(),
        SoundSetting::FILTER => filters::offered(),
        spec::ENV1 => {
            envelopes::offered().into_iter().filter(|(name, _)| *name != envelopes::OFF).collect()
        }
        spec::ENV2 | spec::ENV3 => envelopes::offered(),
        _ => Vec::new(),
    }
}
pub static SID_ATTACK_MS: &[i64] =
    &[2, 8, 16, 24, 38, 56, 68, 80, 100, 250, 500, 800, 1000, 3000, 5000, 8000];
