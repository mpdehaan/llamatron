// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The effects: every effect a block of the Effects tab may hold, registered in one list, and the settings every
//! block has whatever its effect, its type and its mix.

mod bax;
mod bitcrush;
mod drive;
pub mod multitap;

use llamatron_names::{file_format, spec};
use llamatron_strings::{labels, synths};

use super::{Control, Part, Read, Setting};
use crate::tables::sounds::Preset;

/// How many effect blocks an instrument has, side by side on its Effects tab.
pub const EFFECT_BLOCKS: i64 = 2;

/// Every effect, in the order its settings stand in an effect's spec.
pub static EFFECTS: &[&Part] = &[
    &bitcrush::BITCRUSH,
    &drive::DRIVE,
    &bax::BAX,
    &multitap::MULTITAP,
];

/// The setting every block has first, its effect.
pub static EFFECT: Setting = Setting {
    key: spec::EFFECT,
    label: synths::MSG_EFFECT_BLOCK_LABEL,
    control: Control::Named {
        choices: file_format::EFFECTS,
        shown: labels::MSG_EFFECT_NAMES,
    },
    default: Preset::Text(spec::NONE),
    read: Read::AsWritten,
};

/// The setting every effect has last, how much of it is mixed in.
pub static MIX: Setting = Setting {
    key: spec::MIX,
    label: synths::MSG_EFFECT_MIX_LABEL,
    control: Control::Percent,
    default: Preset::Whole(100),
    read: Read::Fraction,
};

/// The effect of a name, where one is registered.
pub fn effect(name: &str) -> Option<&'static Part> {
    EFFECTS.iter().copied().find(|part| part.name == name)
}

/// Every setting an effect's block may hold, once each: its effect, every effect's own settings in their order, then
/// its mix.
pub fn every_setting() -> Vec<&'static Setting> {
    let mut every: Vec<&'static Setting> = vec![&EFFECT];
    for part in EFFECTS {
        for setting in part.settings {
            if every.iter().all(|kept| kept.key != setting.key) {
                every.push(setting);
            }
        }
    }
    every.push(&MIX);
    every
}

/// The default of one setting of a block holding an effect: what that effect starts on, else the setting's default
/// wherever an effect has it.
pub fn default_of(effect_name: &str, key: &str) -> Option<Preset> {
    let own =
        effect(effect_name).and_then(|part| part.starts_on.iter().find(|(name, _)| *name == key));
    if let Some((_, preset)) = own {
        return Some(*preset);
    }
    every_setting()
        .into_iter()
        .find(|setting| setting.key == key)
        .map(|setting| setting.default)
}
