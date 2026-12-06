// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the multitap shows: its labels, the short labels its tab shows beside them, and the names of its
//! choices.

use llamatron_names::{file_format, spec};

pub const MSG_EFFECT_MODE_LABEL: &str = "FX {number} mode";
pub const MSG_EFFECT_SYNC_LABEL: &str = "FX {number} sync";
pub const MSG_EFFECT_TIME_CHANGE_LABEL: &str = "FX {number} time change";
pub const MSG_EFFECT_FEEDBACK_FROM_LABEL: &str = "FX {number} feedback from";
pub const MSG_EFFECT_FEEDBACK_LABEL: &str = "FX {number} feedback";
pub const MSG_EFFECT_TONE_LABEL: &str = "FX {number} tone";
pub const MSG_EFFECT_LOW_CUT_LABEL: &str = "FX {number} low cut";
pub const MSG_EFFECT_DARKNESS_LABEL: &str = "FX {number} darkness";
pub const MSG_EFFECT_NOISE_LABEL: &str = "FX {number} noise";
pub const MSG_EFFECT_DRIVE_LABEL: &str = "FX {number} drive";
pub const MSG_EFFECT_WOW_LABEL: &str = "FX {number} wow";
pub const MSG_EFFECT_FLUTTER_LABEL: &str = "FX {number} flutter";
pub const MSG_EFFECT_TAP_LABEL: &str = "FX {number} tap {tap}";
pub const MSG_EFFECT_TAP_TIME_LABEL: &str = "FX {number} tap {tap} time";
pub const MSG_EFFECT_TAP_LEVEL_LABEL: &str = "FX {number} tap {tap} level";
pub const MSG_EFFECT_TAP_ON_LABEL: &str = "FX {number} tap {tap} on";
/// A MultiTap tap's row as the FX block shows it.
pub const MSG_TAP_SHOWN_LABEL: &str = "Tap {tap}";
/// The short labels the tab shows beside each setting.
pub const MSG_EFFECT_MODE_SHOWN: &str = "Mode";
pub const MSG_EFFECT_SYNC_SHOWN: &str = "Sync";
pub const MSG_EFFECT_TIME_CHANGE_SHOWN: &str = "Time change";
pub const MSG_EFFECT_FEEDBACK_FROM_SHOWN: &str = "Feedback from";
pub const MSG_EFFECT_FEEDBACK_SHOWN: &str = "Feedback";
pub const MSG_EFFECT_TONE_SHOWN: &str = "Tone";
pub const MSG_EFFECT_LOW_CUT_SHOWN: &str = "Low cut";
pub const MSG_EFFECT_DARKNESS_SHOWN: &str = "Darkness";
pub const MSG_EFFECT_NOISE_SHOWN: &str = "Noise";
pub const MSG_EFFECT_DRIVE_SHOWN: &str = "Drive";
pub const MSG_EFFECT_WOW_SHOWN: &str = "Wow";
pub const MSG_EFFECT_FLUTTER_SHOWN: &str = "Flutter";
pub static MSG_DELAY_MODE_NAMES: &[(&str, &str)] =
    &[(spec::ANALOG, "Analog"), (spec::DIGITAL, "Digital")];
pub static MSG_TIME_CHANGE_NAMES: &[(&str, &str)] = &[
    (file_format::AccompanimentSetting::FADE, "Fade"),
    (file_format::Row::GLIDE, "Glide"),
];
pub static MSG_FEEDBACK_FROM_NAMES: &[(&str, &str)] = &[
    ("1", "Tap 1"),
    ("2", "Tap 2"),
    ("3", "Tap 3"),
    ("4", "Tap 4"),
];
/// The divisions of the beat a synced MultiTap tap may take, as written and as shown.
pub static MSG_DELAY_DIVISION_NAMES: &[(&str, &str)] = &[
    ("1/32", "1/32"),
    ("1/16t", "1/16t"),
    ("1/16", "1/16"),
    ("1/16d", "1/16d"),
    ("1/8t", "1/8t"),
    ("1/8", "1/8"),
    ("1/8d", "1/8d"),
    ("1/4t", "1/4t"),
    ("1/4", "1/4"),
    ("1/4d", "1/4d"),
    ("1/2", "1/2"),
    ("1/2d", "1/2d"),
    ("1/1", "1/1"),
];
/// The effect's name as the effect picker shows it.
pub const MSG_NAME_SHOWN: &str = "MultiTap";
