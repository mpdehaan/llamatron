// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the Shelf EQ shows: its labels, the short labels its tab shows beside them, its column headings and its
//! name.

pub(crate) const MSG_LOW_FREQ_LABEL: &str = "FX {number} low shelf freq";
pub(crate) const MSG_LOW_GAIN_LABEL: &str = "FX {number} low shelf gain";
pub(crate) const MSG_LOW_SLOPE_LABEL: &str = "FX {number} low shelf slope";
pub(crate) const MSG_HIGH_FREQ_LABEL: &str = "FX {number} high shelf freq";
pub(crate) const MSG_HIGH_GAIN_LABEL: &str = "FX {number} high shelf gain";
pub(crate) const MSG_HIGH_SLOPE_LABEL: &str = "FX {number} high shelf slope";
/// The short labels the tab shows beside each setting.
pub(crate) const MSG_FREQ_SHOWN: &str = "Freq";
pub(crate) const MSG_GAIN_SHOWN: &str = "Gain";
pub(crate) const MSG_SLOPE_SHOWN: &str = "Slope";
pub(crate) const MSG_LOW_HEADING: &str = "LOW SHELF";
pub(crate) const MSG_HIGH_HEADING: &str = "HIGH SHELF";
/// The effect's name as the effect picker shows it.
pub(crate) const MSG_NAME_SHOWN: &str = "Shelf EQ";
