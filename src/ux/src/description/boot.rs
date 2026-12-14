// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's boot, as it turns on: dark; its power light lit, its red display testing every segment; the circuit
//! board seen through every unlit glass while its status lights blink a self-test and its display counts; the glass's
//! backlight rising like phosphor, the title screen lit in the main glass's dots (the icon's llama in its scene,
//! widened to the glass), the splash's letters already standing in the open sky above the llama; its scanner sweeping
//! under them once, side to side; the glow settling into the window. Each stage's time is named once, in `BOOT_TIMES`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Each stage's length and the board's own rates, in milliseconds: how long the window stays dark; how long the board
/// shows by its power light alone, its display lit whole; the status lights' self-test; the backlight's rise; how far
/// into the rise the title screen's dots start to light, and how long they take; how far into the rise the splash
/// starts, how long its dots take to light, and how long it plays, its letters' wave and its scanner's sweep; the
/// glow's settling; how often a
/// status light blinks in its self-test; and how often the board's red display counts up.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiBootTimes {
    pub dark: u32,
    pub power: u32,
    pub self_test: u32,
    pub phosphor: u32,
    pub logo_delay: u32,
    pub logo_fade: u32,
    pub splash_delay: u32,
    pub splash_fade: u32,
    pub splash: u32,
    pub settle: u32,
    pub blink: u32,
    pub digits: u32,
}

/// The boot's times, the one place each is set: seven and seven tenths seconds in all, of which the board's self-test
/// is 2 and about a half; the title screen and the splash's settled letters fade in together, slowly, in nearly a
/// second; and the splash holds its letters still while they fade in, then sweeps its scanner under them once, 3 and a
/// half in all.
pub const BOOT_TIMES: UiBootTimes = UiBootTimes {
    dark: 250,
    power: 450,
    self_test: 2480,
    phosphor: 700,
    logo_delay: 150,
    logo_fade: 950,
    splash_delay: 150,
    splash_fade: 950,
    splash: 3550,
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

/// How long apart the splash's frames are, in milliseconds: as often as the tracker draws its title card.
pub const SPLASH_FRAME_TIME: u32 = 33;

/// How many steps of brightness a cell of the splash is written in, unlit at 0 and fully lit at this.
pub const SPLASH_LEVELS: u8 = 15;

/// The tracker's own splash, drawn by its title card frame by frame: each frame's rows, each row's cells, each cell
/// how brightly the title's letters or the scanner sweeping under them light it, 0 to `SPLASH_LEVELS`. The page draws
/// each cell over a pixel of the title screen in the open sky above the llama, lit toward the glass's lightest shade.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSplashFrames {
    pub columns: u32,
    pub frame_time: u32,
    pub levels: u8,
    pub frames: Vec<Vec<Vec<u8>>>,
}

/// What the page plays as the window turns on, and as its power button switches it off and on: the stages' times, the
/// shutdown's, and the splash's frames.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiBootDescription {
    pub times: UiBootTimes,
    pub shutdown: UiShutdownTimes,
    pub splash: UiSplashFrames,
}
