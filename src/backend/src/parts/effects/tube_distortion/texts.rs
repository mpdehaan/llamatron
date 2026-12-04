// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts Tube Distortion shows.

use super::names;

pub const MSG_NAME_SHOWN: &str = "Tube Distortion";
pub const MSG_TUBE_HEADING: &str = "TUBE";
pub const MSG_DRIVE_LABEL: &str = "FX {number} drive";
pub const MSG_RANGE_LABEL: &str = "FX {number} range";
pub const MSG_TOP_CUT_LABEL: &str = "FX {number} top cut";
pub const MSG_MODE_LABEL: &str = "FX {number} mode";
pub const MSG_BIAS_LABEL: &str = "FX {number} bias";
pub const MSG_SAG_LABEL: &str = "FX {number} sag";
pub const MSG_DRIVE_SHOWN: &str = "Drive";
pub const MSG_RANGE_SHOWN: &str = "Range";
pub const MSG_TOP_CUT_SHOWN: &str = "Top cut";
pub const MSG_MODE_SHOWN: &str = "Mode";
pub const MSG_BIAS_SHOWN: &str = "Bias";
pub const MSG_SAG_SHOWN: &str = "Sag";
pub static MSG_RANGE_NAMES: &[(&str, &str)] = &[
    (names::NORMAL, "Normal"),
    (names::BRIGHT, "Bright"),
    (names::HOT, "Hot"),
];
pub static MSG_MODE_NAMES: &[(&str, &str)] = &[
    (names::TRIODE, "Triode"),
    (names::PENTODE, "Pentode"),
    (names::BREAKAWAY, "Breakaway"),
    (names::RECTIFIER, "Rectifier"),
];
