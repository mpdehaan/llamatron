// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's boot, as it turns on: dark; its power light lit, its red display testing every segment; the circuit
//! board seen through every unlit glass while its status lights blink a self-test and its display counts; the glass's
//! backlight rising like phosphor; the glow settling into the window. Each stage's time is named once, in
//! `BOOT_TIMES`. The power button is only a cosmetic simulation (3402 A): its shutdown leaves the glass dark with the
//! program running and nothing lost, and a person's key or click plays the boot again.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Each stage's length and the board's own rates, in milliseconds: how long the window stays dark; how long the board
/// shows by its power light alone, its display lit whole; the status lights' self-test; the backlight's rise; the
/// glow's settling; how often a status light blinks in its self-test; and how often the board's red display counts up.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiBootTimes {
    pub dark: u32,
    pub power: u32,
    pub self_test: u32,
    pub phosphor: u32,
    pub settle: u32,
    pub blink: u32,
    pub digits: u32,
}

/// The boot's times, the one place each is set: four and about four fifths seconds in all, of which the board's
/// self-test is 2 and about a half.
pub const BOOT_TIMES: UiBootTimes = UiBootTimes {
    dark: 250,
    power: 450,
    self_test: 2480,
    phosphor: 700,
    settle: 900,
    blink: 160,
    digits: 45,
};

/// The shutdown's times, in milliseconds, as the power button switches the box off: how long some status lights
/// flicker; how long apart the lights then go out one by one, the glass's backlight fading as they die; and how long
/// the program's name then takes to settle into its glow.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiShutdownTimes {
    pub flicker: u32,
    pub light_out: u32,
    pub glow: u32,
}

/// The shutdown's times, the one place each is set.
pub const SHUTDOWN_TIMES: UiShutdownTimes =
    UiShutdownTimes { flicker: 450, light_out: 220, glow: 600 };

/// What the page plays as the window turns on, and as its power button switches it off and on: the stages' times and
/// the shutdown's, and whether the boot plays at all, which a recording skips so that its take opens on the window.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiBootDescription {
    pub times: UiBootTimes,
    pub shutdown: UiShutdownTimes,
    pub is_played: bool,
}
