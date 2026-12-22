// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Glitch Computer.

use super::tones::{DRIVER_COUNT, TONE_COUNT};
use crate::constants::spec;

pub(crate) const MSG_GLITCH_COMPUTER_NAME: &str = "Glitch Computer";
pub(crate) const MSG_TONE: &str = "Tone";
pub(crate) const MSG_DRIVEN_BY: &str = "Driven by";
pub(crate) const MSG_DRIVEN_BY_OFF: &str = "Off";
/// The tones' names beside the words the file writes, and the drivers', Off first and then the tones.
pub(crate) const MSG_TONE_NAMES: [(&str, &str); TONE_COUNT] = [
    (spec::TONE_A, "A  Square"),
    (spec::TONE_B, "B  Stumbling"),
    (spec::TONE_C, "C  Broken"),
    (spec::TONE_D, "D  Engine"),
    (spec::TONE_E, "E  Gargle"),
    (spec::TONE_F, "F  Coarse gargle"),
    (spec::TONE_G, "G  Data"),
    (spec::TONE_H, "H  Static"),
    (spec::TONE_I, "I  Coarse static"),
    (spec::TONE_J, "J  Noise"),
];
pub(crate) static MSG_DRIVEN_BY_NAMES: [(&str, &str); DRIVER_COUNT] = with_off_first();

const fn with_off_first() -> [(&'static str, &'static str); DRIVER_COUNT] {
    let mut names = [(spec::OFF, MSG_DRIVEN_BY_OFF); DRIVER_COUNT];
    let mut index = 0;
    while index < TONE_COUNT {
        names[index + 1] = MSG_TONE_NAMES[index];
        index += 1;
    }
    names
}
/// What the type offers the Mod Matrix to move, as its Moves picker names it.
pub(crate) const MSG_TONE_OFFER: &str = "Osc / Tone";
pub(crate) const MSG_DRIVEN_BY_OFFER: &str = "Osc / Driven by";

/// The presets' names.
pub(crate) const MSG_ENGINE_PRESET: &str = "Engine";
pub(crate) const MSG_SQUARE_PRESET: &str = "Square";
pub(crate) const MSG_BROKEN_PRESET: &str = "Broken";
pub(crate) const MSG_GARGLE_PRESET: &str = "Gargle";
pub(crate) const MSG_DATA_PRESET: &str = "Data";
pub(crate) const MSG_STATIC_PRESET: &str = "Static";
pub(crate) const MSG_NOISE_PRESET: &str = "Noise";
