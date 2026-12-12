// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the Program EQ shows: its labels, the short labels its tab shows beside them, its column headings and its
//! knobs' values.

pub(crate) const MSG_LOW_FREQ_LABEL: &str = "FX {number} low freq";
pub(crate) const MSG_LOW_BOOST_LABEL: &str = "FX {number} low boost";
pub(crate) const MSG_LOW_ATTEN_LABEL: &str = "FX {number} low atten";
pub(crate) const MSG_HIGH_FREQ_LABEL: &str = "FX {number} high freq";
pub(crate) const MSG_HIGH_BOOST_LABEL: &str = "FX {number} high boost";
pub(crate) const MSG_BANDWIDTH_LABEL: &str = "FX {number} bandwidth";
pub(crate) const MSG_HIGH_ATTEN_LABEL: &str = "FX {number} high atten";
pub(crate) const MSG_SHELF_LABEL: &str = "FX {number} shelf";
/// The short labels the tab shows beside each setting.
pub const MSG_FREQ_SHOWN: &str = "Freq";
pub(crate) const MSG_BOOST_SHOWN: &str = "Boost";
pub(crate) const MSG_ATTEN_SHOWN: &str = "Atten";
pub(crate) const MSG_BANDWIDTH_SHOWN: &str = "Bandwidth";
pub(crate) const MSG_SHELF_SHOWN: &str = "Shelf";
pub const MSG_LOW_HEADING: &str = "LOW";
pub const MSG_HIGH_HEADING: &str = "HIGH";
/// A knob's value, from 0.0 to 10.0.
/// The effect's name as the effect picker shows it.
pub const MSG_NAME_SHOWN: &str = "Program EQ";
