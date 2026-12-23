// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the multitap shows: its labels, the short labels its tab shows beside them, and the names of its
//! choices.

use crate::constants::spec;

pub(crate) const MSG_DELAY_HEADING: &str = "DELAY";
pub(crate) const MSG_TAPS_HEADING: &str = "TAPS";
pub const MSG_EFFECT_MODE_LABEL: &str = "FX {number} mode";
pub(crate) const MSG_EFFECT_SYNC_LABEL: &str = "FX {number} sync";
pub const MSG_EFFECT_TIME_CHANGE_LABEL: &str = "FX {number} time change";
pub(crate) const MSG_EFFECT_FEEDBACK_FROM_LABEL: &str = "FX {number} feedback from";
pub(crate) const MSG_EFFECT_FEEDBACK_LABEL: &str = "FX {number} feedback";
pub(crate) const MSG_EFFECT_TONE_LABEL: &str = "FX {number} tone";
pub(crate) const MSG_EFFECT_LOW_CUT_LABEL: &str = "FX {number} low cut";
pub const MSG_EFFECT_DARKNESS_LABEL: &str = "FX {number} darkness";
pub const MSG_EFFECT_NOISE_LABEL: &str = "FX {number} noise";
pub const MSG_EFFECT_TAP_LABEL: &str = "FX {number} tap {tap}";
pub(crate) const MSG_EFFECT_TAP_TIME_LABEL: &str = "FX {number} tap {tap} time";
pub(crate) const MSG_EFFECT_TAP_LEVEL_LABEL: &str = "FX {number} tap {tap} level";
pub(crate) const MSG_EFFECT_TAP_ON_LABEL: &str = "FX {number} tap {tap} on";
/// A MultiTap tap's row as the FX block shows it, the label of its switch; and its time's and its level's.
pub(crate) const MSG_TAP_SHOWN_LABEL: &str = "Tap {tap}";
pub(crate) const MSG_TAP_TIME_SHOWN: &str = "Tap {tap} time";
pub(crate) const MSG_TAP_LEVEL_SHOWN: &str = "Tap {tap} level";
/// The short labels the tab shows beside each setting.
pub(crate) const MSG_EFFECT_MODE_SHOWN: &str = "Mode";
pub(crate) const MSG_EFFECT_SYNC_SHOWN: &str = "Sync";
pub(crate) const MSG_EFFECT_TIME_CHANGE_SHOWN: &str = "Time change";
pub(crate) const MSG_EFFECT_FEEDBACK_FROM_SHOWN: &str = "Feedback from";
pub(crate) const MSG_EFFECT_FEEDBACK_SHOWN: &str = "Feedback";
pub(crate) const MSG_EFFECT_TONE_SHOWN: &str = "Tone";
pub(crate) const MSG_EFFECT_LOW_CUT_SHOWN: &str = "Low cut";
pub(crate) const MSG_EFFECT_DARKNESS_SHOWN: &str = "Darkness";
pub(crate) const MSG_EFFECT_NOISE_SHOWN: &str = "Noise";
pub(crate) static MSG_DELAY_MODE_NAMES: &[(&str, &str)] =
    &[(spec::ANALOG, "Analog"), (spec::DIGITAL, "Digital")];
pub(crate) static MSG_TIME_CHANGE_NAMES: &[(&str, &str)] =
    &[(spec::FADE, "Fade"), (spec::GLIDE, "Glide")];
pub(crate) static MSG_FEEDBACK_FROM_NAMES: &[(&str, &str)] =
    &[("1", "Tap 1"), ("2", "Tap 2"), ("3", "Tap 3"), ("4", "Tap 4")];
/// The divisions of the beat a synced MultiTap tap may take, as written and as shown.
pub(crate) static MSG_DELAY_DIVISION_NAMES: &[(&str, &str)] = &[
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
pub(crate) const MSG_NAME_SHOWN: &str = "MultiTap";
/// Its picture: its heading, and the names of the sound and of its echoes.
pub(crate) const MSG_ECHOES_PICTURE: &str = "Echoes";
pub(crate) const MSG_SOUND_ITSELF: &str = "The sound";
pub(crate) const MSG_ECHOES: &str = "Echoes";
