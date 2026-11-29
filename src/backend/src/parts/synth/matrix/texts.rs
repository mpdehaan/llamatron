// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts a Mod Matrix slot shows: each setting's label, filled with its number, their short labels, the names and
//! marks of its polarities, and its row of the table.

pub const MSG_SOURCE: &str = "Slot {number} source";
pub const MSG_SHORT_SOURCE: &str = "Source";
pub const MSG_VIA: &str = "Slot {number} via";
pub const MSG_SHORT_VIA: &str = "Via";
pub const MSG_DESTINATION: &str = "Slot {number} moves";
pub const MSG_SHORT_DESTINATION: &str = "Moves";
pub const MSG_POLARITY: &str = "Slot {number} polarity";
pub const MSG_SHORT_POLARITY: &str = "Polarity";
pub const MSG_POLARITY_NAMES: [&str; 2] = ["Bipolar", "Unipolar"];
/// Each polarity as its one-mark cell in the Mod Matrix's table shows it, in the order of their names, and the heading
/// of that column.
pub const MSG_POLARITY_MARKS: [&str; 2] = ["±", "+"];
pub const MSG_POLARITY_HEADING: &str = "±";
/// A lane's row heading in the table, its number.
pub const MSG_LANE_LABEL: &str = "{number}";
/// A Source or Via that reads a MIDI CC, as its cell shows it.
pub const MSG_CC_SHOWN: &str = "CC {number}";
/// The line under the table saying what the cursor's lane does: what it reads, what it moves, and over what range.
pub const MSG_ROUTE_REMARK: &str = "{source} to {destination}: {range}";
pub const MSG_AMOUNT: &str = "Slot {number} amount";
pub const MSG_SHORT_AMOUNT: &str = "Amount";
