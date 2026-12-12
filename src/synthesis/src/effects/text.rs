// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts every effect block shows: its labels, the short labels its tab shows beside them, and the names of its
//! choices.

pub const MSG_EFFECT_BLOCK_LABEL: &str = "FX {number}";
pub const MSG_EFFECT_MIX_LABEL: &str = "FX {number} mix";
/// A knob a block's effect offers the Mod Matrix, as the Moves picker names it, and the names of the knobs no setting's
/// short label names.
pub(crate) const MSG_BLOCK_KNOB: &str = "FX {number} / {name}";
pub(crate) const MSG_LOW_BOOST_KNOB: &str = "Low Boost";
pub(crate) const MSG_LOW_ATTEN_KNOB: &str = "Low Atten";
pub(crate) const MSG_HIGH_BOOST_KNOB: &str = "High Boost";
pub(crate) const MSG_HIGH_ATTEN_KNOB: &str = "High Atten";
pub(crate) const MSG_LOW_FREQ_KNOB: &str = "Low Freq";
pub(crate) const MSG_HIGH_FREQ_KNOB: &str = "High Freq";
pub(crate) const MSG_LOW_GAIN_KNOB: &str = "Low Gain";
pub(crate) const MSG_HIGH_GAIN_KNOB: &str = "High Gain";
/// The short labels the tab shows beside each setting.
pub(crate) const MSG_EFFECT_MIX_SHOWN: &str = "Mix";
/// An effect block holding no effect, as the effect picker shows it.
pub(crate) const MSG_NO_EFFECT_SHOWN: &str = "(empty)";
