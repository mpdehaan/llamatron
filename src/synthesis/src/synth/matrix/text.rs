// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts a Mod Matrix slot shows: each setting's label, filled with its number, their short labels, the names and
//! marks of its polarities, and its row of the table.

use crate::constants::spec;

pub const MSG_SOURCE: &str = "Slot {number} source";
pub(crate) const MSG_SHORT_SOURCE: &str = "Source";
pub const MSG_VIA: &str = "Slot {number} via";
pub(crate) const MSG_SHORT_VIA: &str = "Via";
pub const MSG_DESTINATION: &str = "Slot {number} moves";
pub(crate) const MSG_SHORT_DESTINATION: &str = "Moves";
pub(crate) const MSG_POLARITY: &str = "Slot {number} polarity";
pub(crate) const MSG_SHORT_POLARITY: &str = "Polarity";
pub(crate) static MSG_POLARITY_NAMES: &[(&str, &str)] =
    &[(spec::BIPOLAR, "Bipolar"), (spec::UNIPOLAR, "Unipolar")];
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
pub(crate) const MSG_AMOUNT: &str = "Slot {number} amount";
pub(crate) const MSG_SHORT_AMOUNT: &str = "Amount";
/// A Source or Moves holding nothing.
pub(crate) const MSG_NONE: &str = "(none)";
/// What a Modulators slot's type offers, after the slot's name, such as Mod 1 / Rate.
pub(crate) const MSG_SLOT_OFFER: &str = "Mod {number} / {name}";
/// What every instrument offers to read and to move.
pub(crate) const MSG_ENV1: &str = "Env 1";
pub(crate) const MSG_ENV2: &str = "Env 2";
pub(crate) const MSG_ENV3: &str = "Env 3";
pub(crate) const MSG_VELOCITY: &str = "Velocity";
pub(crate) const MSG_RANDOM: &str = "Per Note S&H";
pub(crate) const MSG_CUTOFF: &str = "Filter / Cutoff";
pub(crate) const MSG_RESONANCE: &str = "Filter / Resonance";
pub(crate) const MSG_AMP: &str = "Amp / Level";
