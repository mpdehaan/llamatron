// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts every effect block shows: its labels, the short labels its tab shows beside them, and the names of its
//! choices.

use llamatron_names::file_format;

pub const MSG_EFFECT_BLOCK_LABEL: &str = "FX {number}";
pub const MSG_EFFECT_MIX_LABEL: &str = "FX {number} mix";
/// The short labels the tab shows beside each setting.
pub const MSG_EFFECT_MIX_SHOWN: &str = "Mix";
pub static MSG_EFFECT_NAMES: &[(&str, &str)] = &[
    (file_format::MatrixSource::NONE, "(empty)"),
    (file_format::Effect::BAX, "Bax"),
    (file_format::Effect::BITCRUSH, "Bitcrush"),
    (file_format::PartSetting::DRIVE, "Drive"),
    (file_format::Effect::MULTITAP, "MultiTap"),
];
