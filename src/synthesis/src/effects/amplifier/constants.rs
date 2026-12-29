// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the Amplifier's own settings and of their choices, as the set file and the spec write them.

/// The effect's name, as an effect block names it.
pub(crate) const NAME: &str = "amplifier";

pub(crate) const MODEL: &str = "amplifier_model";
pub(crate) const CABINET: &str = "amplifier_cabinet";
pub(crate) const GAIN: &str = "amplifier_gain";
pub(crate) const BASS_DRIVE: &str = "amplifier_bass_drive";
pub(crate) const BASS: &str = "amplifier_bass";
pub(crate) const MIDDLE: &str = "amplifier_middle";
pub(crate) const TREBLE: &str = "amplifier_treble";
pub(crate) const PRESENCE: &str = "amplifier_presence";
pub(crate) const MASTER: &str = "amplifier_master";
pub(crate) const MIC_POSITION: &str = "amplifier_mic_position";

/// The models.
pub(crate) const BRITISH: &str = "british";
/// The cabinets.
pub(crate) const CLOSED_VINTAGE: &str = "closed_vintage";
pub(crate) const OFF: &str = "off";
