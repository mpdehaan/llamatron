// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the Organ's own settings and of its choices, as the set file and the spec write them.

/// The type's name, as the oscillators' part names it.
pub const NAME: &str = "organ";

/// The nine drawbars, 16' to 1', each also a Mod Matrix destination's word.
pub const DRAWBARS: [&str; super::DRAWBAR_COUNT] = [
    "organ_drawbar_16",
    "organ_drawbar_5_1_3",
    "organ_drawbar_8",
    "organ_drawbar_4",
    "organ_drawbar_2_2_3",
    "organ_drawbar_2",
    "organ_drawbar_1_3_5",
    "organ_drawbar_1_1_3",
    "organ_drawbar_1",
];
/// The same drawbars as a Mod Matrix route names them.
pub const MOVED_DRAWBARS: [&str; super::DRAWBAR_COUNT] = [
    "drawbar_16",
    "drawbar_5_1_3",
    "drawbar_8",
    "drawbar_4",
    "drawbar_2_2_3",
    "drawbar_2",
    "drawbar_1_3_5",
    "drawbar_1_1_3",
    "drawbar_1",
];
pub const PERCUSSION: &str = "organ_percussion";
pub const HARMONIC: &str = "organ_harmonic";
pub const DECAY: &str = "organ_decay";
pub const VOLUME: &str = "organ_volume";
pub(crate) const KEY_CLICK: &str = "organ_key_click";
pub(crate) const LEAKAGE: &str = "organ_leakage";
pub(crate) const WHEEL_AGE: &str = "organ_wheel_age";
pub(crate) const VIBRATO: &str = "organ_vibrato";
/// The choices' words.
pub(crate) const OFF: &str = "off";
pub const ON: &str = "on";
pub(crate) const SECOND: &str = "second";
pub(crate) const THIRD: &str = "third";
pub(crate) const FAST: &str = "fast";
pub(crate) const SLOW: &str = "slow";
pub(crate) const NORMAL: &str = "normal";
pub(crate) const SOFT: &str = "soft";
pub(crate) const V1: &str = "v1";
pub(crate) const V2: &str = "v2";
pub(crate) const V3: &str = "v3";
pub(crate) const C1: &str = "c1";
pub(crate) const C2: &str = "c2";
pub(crate) const C3: &str = "c3";
