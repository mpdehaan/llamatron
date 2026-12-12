// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the Cut Filter shows: its labels, the short labels its tab shows beside them, its column headings and its
//! name.

pub(crate) const MSG_LOW_FREQ_LABEL: &str = "FX {number} low cut freq";
pub(crate) const MSG_LOW_SLOPE_LABEL: &str = "FX {number} low cut slope";
pub(crate) const MSG_HIGH_FREQ_LABEL: &str = "FX {number} high cut freq";
pub(crate) const MSG_HIGH_SLOPE_LABEL: &str = "FX {number} high cut slope";
/// The short labels the tab shows beside each setting.
pub(crate) const MSG_FREQ_SHOWN: &str = "Freq";
pub(crate) const MSG_SLOPE_SHOWN: &str = "Slope";
pub(crate) const MSG_LOW_HEADING: &str = "LOW CUT";
pub(crate) const MSG_HIGH_HEADING: &str = "HIGH CUT";
/// The effect's name as the effect picker shows it.
pub(crate) const MSG_NAME_SHOWN: &str = "Cut Filter";
