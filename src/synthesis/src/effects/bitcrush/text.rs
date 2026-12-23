// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the bitcrush shows: its labels, the short labels its tab shows beside them, and the names of its
//! choices.

pub(crate) const MSG_EFFECT_BITS_LABEL: &str = "FX {number} bits";
pub(crate) const MSG_EFFECT_DITHER_LABEL: &str = "FX {number} dither";
pub(crate) const MSG_EFFECT_RATE_LABEL: &str = "FX {number} rate";
/// The short labels the tab shows beside each setting.
pub(crate) const MSG_EFFECT_BITS_SHOWN: &str = "Bits";
pub(crate) const MSG_EFFECT_DITHER_SHOWN: &str = "Dither";
pub(crate) const MSG_EFFECT_RATE_SHOWN: &str = "Rate";
/// The effect's name as the effect picker shows it.
pub(crate) const MSG_NAME_SHOWN: &str = "Bitcrush";
/// Its pictures: what each level is rounded to, and a sine through it.
pub(crate) const MSG_STEPS_PICTURE: &str = "Level in, level out";
pub(crate) const MSG_SINE_PICTURE: &str = "Sine through effect";
