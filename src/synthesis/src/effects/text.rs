// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts every effect block shows: its labels, the short labels its tab shows beside them, and the names of its
//! choices.

pub const MSG_EFFECT_BLOCK_LABEL: &str = "FX {number}";
pub const MSG_EFFECT_MIX_LABEL: &str = "FX {number} mix";
/// A knob a block's effect offers the Mod Matrix, as the Moves picker names it.
pub(crate) const MSG_BLOCK_KNOB: &str = "FX {number} / {name}";
/// The short labels the tab shows beside each setting.
pub(crate) const MSG_EFFECT_MIX_SHOWN: &str = "Mix";
/// An effect block holding no effect, as the effect picker shows it.
pub(crate) const MSG_NO_EFFECT_SHOWN: &str = "(empty)";
