// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts a Mod Matrix slot shows: its heading and each setting's label, filled with its number, their short labels,
//! and the names of its polarities.

pub const MSG_SOURCE: &str = "Slot {number} source";
pub const MSG_SHORT_SOURCE: &str = "Source";
pub const MSG_VIA: &str = "Slot {number} via";
pub const MSG_SHORT_VIA: &str = "Via";
pub const MSG_DESTINATION: &str = "Slot {number} moves";
pub const MSG_SHORT_DESTINATION: &str = "Moves";
pub const MSG_POLARITY: &str = "Slot {number} polarity";
pub const MSG_SHORT_POLARITY: &str = "Polarity";
pub const MSG_POLARITY_NAMES: [&str; 2] = ["Bipolar", "Unipolar"];
pub const MSG_AMOUNT: &str = "Slot {number} amount";
pub const MSG_SHORT_AMOUNT: &str = "Amount";
