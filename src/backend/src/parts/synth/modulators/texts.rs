// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the Modulators slots show: each setting's label, filled with its slot's number, its short label beside
//! it, the names of the choices and the units, and each type's name.

pub const MSG_ON: &str = "LFO {number} on";
pub const MSG_SHORT_ON: &str = "On";
pub const MSG_LFO_NAME: &str = "LFO";
pub const MSG_SNAIL_NAME: &str = "Snail";
pub const MSG_SHAPE: &str = "LFO {number} shape";
pub const MSG_SHORT_SHAPE: &str = "Shape";
pub const MSG_SHAPE_NAMES: [&str; 7] = [
    "Sine",
    "Triangle",
    "Saw up",
    "Saw down",
    "Square",
    "Sample & Hold",
    "Smooth random",
];
pub const MSG_SYNC: &str = "LFO {number} sync";
pub const MSG_SHORT_SYNC: &str = "Sync";
pub const MSG_SPEED: &str = "LFO {number} speed";
pub const MSG_SHORT_SPEED: &str = "Speed";
pub const MSG_SPEED_NAMES: [&str; 4] = ["Low", "Medium", "High", "Very High"];
pub const MSG_DIVISION: &str = "LFO {number} division";
pub const MSG_RATE: &str = "LFO {number} rate";
pub const MSG_RATIO: &str = "LFO {number} ratio";
/// The short label a Rate, a Ratio and a Division all show, standing in one place.
pub const MSG_SHORT_RATE: &str = "Rate";
pub const MSG_DIVISION_NAMES: [&str; 23] = [
    "16 bars",
    "8 bars",
    "4 bars",
    "2 bars",
    "1 bar",
    "1/2",
    "1/2 dotted",
    "1/2 triplet",
    "1/4",
    "1/4 dotted",
    "1/4 triplet",
    "1/8",
    "1/8 dotted",
    "1/8 triplet",
    "1/16",
    "1/16 dotted",
    "1/16 triplet",
    "1/32",
    "1/32 dotted",
    "1/32 triplet",
    "1/64",
    "1/64 dotted",
    "1/64 triplet",
];
pub const MSG_RATIO_NAMES: [&str; 11] = [
    "1:4", "1:2", "1:1", "3:2", "2:1", "3:1", "4:1", "5:1", "6:1", "7:1", "8:1",
];
pub const MSG_KEY: &str = "LFO {number} key";
pub const MSG_SHORT_KEY: &str = "Key";
pub const MSG_FADE_IN: &str = "LFO {number} fade in";
pub const MSG_SHORT_FADE_IN: &str = "Fade in";
pub const MSG_FADE_IN_OFF: &str = "off";
pub const MSG_RESTART: &str = "LFO {number} restart";
pub const MSG_SHORT_RESTART: &str = "Restart";
pub const MSG_RESTART_NAMES: [&str; 4] = ["Each note", "Each scene", "On play", "Never"];
pub const MSG_SLOW: &str = "LFO {number} slow";
pub const MSG_SHORT_SLOW: &str = "A";
pub const MSG_SLOWER: &str = "LFO {number} slower";
pub const MSG_SHORT_SLOWER: &str = "B";
pub const MSG_SIGNED_PERCENT: &str = "{number:+}%";
pub const MSG_SLOW_SPEED: &str = "LFO {number} slow speed";
pub const MSG_SHORT_SLOW_SPEED: &str = "Slow speed";
pub const MSG_SLOWER_SPEED: &str = "LFO {number} slower speed";
pub const MSG_SHORT_SLOWER_SPEED: &str = "Slower speed";
pub const MSG_SLOWEST_SPEED: &str = "LFO {number} slowest speed";
pub const MSG_SHORT_SLOWEST_SPEED: &str = "Slowest speed";
pub const MSG_SECONDS: &str = "{number} s";
pub const MSG_TENTH_MINUTES: &str = "{number:.1f} min";
pub const MSG_MINUTES: &str = "{number} min";
