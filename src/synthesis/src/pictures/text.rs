// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts that pictures of several kinds of component share: their axes' headings, and the names of a sound before
//! and after a component.

pub const MSG_FREQUENCY: &str = "Frequency";
pub const MSG_TIME: &str = "Time";
pub const MSG_LEVEL: &str = "Level";
/// The heading of the picture of how loud a sine of each frequency leaves a filter or an equalizer.
pub const MSG_RESPONSE: &str = "Response";
/// The headings of a sound's own two pictures: its wave, and how loud each of its harmonics is.
pub const MSG_WAVE: &str = "Wave";
pub const MSG_HARMONICS: &str = "Harmonics";
/// The names of the sound that enters a component and of the sound that leaves it, drawn together.
pub const MSG_SOUND_IN: &str = "In";
pub const MSG_SOUND_OUT: &str = "Out";
/// The names of the two edges of a sound's outline.
pub const MSG_HIGHEST: &str = "Highest";
pub const MSG_LOWEST: &str = "Lowest";
/// The name of a picture's only curve: none.
pub const MSG_ONLY_CURVE: &str = "";
/// A text on a picture that is only its value.
pub(crate) const MSG_ONLY_VALUE: &str = "{value}";
