// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Glitch Computer.

use super::tones::{DRIVER_COUNT, TONE_COUNT};

pub const MSG_GLITCH_COMPUTER_NAME: &str = "Glitch Computer";
pub const MSG_TONE: &str = "Tone";
pub const MSG_DRIVEN_BY: &str = "Driven by";
pub const MSG_DRIVEN_BY_OFF: &str = "Off";
pub const MSG_TONE_NAMES: [&str; TONE_COUNT] = [
    "A  Square",
    "B  Stumbling",
    "C  Broken",
    "D  Engine",
    "E  Gargle",
    "F  Coarse gargle",
    "G  Data",
    "H  Static",
    "I  Coarse static",
    "J  Noise",
];
pub static MSG_DRIVEN_BY_NAMES: [&str; DRIVER_COUNT] = with_off_first();

const fn with_off_first() -> [&'static str; DRIVER_COUNT] {
    let mut names = [MSG_DRIVEN_BY_OFF; DRIVER_COUNT];
    let mut index = 0;
    while index < TONE_COUNT {
        names[index + 1] = MSG_TONE_NAMES[index];
        index += 1;
    }
    names
}
