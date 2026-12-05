// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words the set file writes for divisions of the beat that a synced time takes: a note value, `t` for a triplet
//! and `d` for a dotted one.

pub const THIRTY_SECOND: &str = "1/32";
pub const SIXTEENTH_TRIPLET: &str = "1/16t";
pub const SIXTEENTH: &str = "1/16";
pub const EIGHTH_TRIPLET: &str = "1/8t";
pub const EIGHTH: &str = "1/8";
pub const QUARTER: &str = "1/4";
