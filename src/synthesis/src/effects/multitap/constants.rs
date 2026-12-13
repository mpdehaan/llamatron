// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the multitap's own settings, as the set file and the spec write them.

/// The effect's name, as an effect block names it.
pub const NAME: &str = "multitap";

pub(crate) const TIME_CHANGE: &str = "time_change";
pub(crate) const FEEDBACK_FROM: &str = "feedback_from";
/// The taps' numbers, first to fourth, as Feedback from writes them.
pub(crate) const TAP_NUMBERS: &[&str] = &["1", "2", "3", "4"];
pub(crate) const LOW_CUT: &str = "low_cut";
pub(crate) const DARKNESS: &str = "darkness";
pub(crate) const WOW: &str = "wow";
pub(crate) const FLUTTER: &str = "flutter";
pub(crate) const TONE: &str = "tone";
pub(crate) const FADE: &str = "fade";
pub(crate) const TAP1_DIVISION: &str = "tap1_division";
pub const TAP1_MS: &str = "tap1_ms";
pub const TAP1_LEVEL: &str = "tap1_level";
pub const TAP1_ON: &str = "tap1_on";
pub(crate) const TAP2_DIVISION: &str = "tap2_division";
pub(crate) const TAP2_MS: &str = "tap2_ms";
pub(crate) const TAP2_LEVEL: &str = "tap2_level";
pub const TAP2_ON: &str = "tap2_on";
pub(crate) const TAP3_DIVISION: &str = "tap3_division";
pub(crate) const TAP3_MS: &str = "tap3_ms";
pub(crate) const TAP3_LEVEL: &str = "tap3_level";
pub const TAP3_ON: &str = "tap3_on";
pub(crate) const TAP4_DIVISION: &str = "tap4_division";
pub(crate) const TAP4_MS: &str = "tap4_ms";
pub(crate) const TAP4_LEVEL: &str = "tap4_level";
pub const TAP4_ON: &str = "tap4_on";
