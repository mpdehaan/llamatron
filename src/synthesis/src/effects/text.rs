// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts every effect block shows: its labels, the short labels its tab shows beside them, and the names of its
//! choices; and the labels several effects' knobs share.

pub const MSG_EFFECT_BLOCK_LABEL: &str = "FX {number}";
pub const MSG_EFFECT_MIX_LABEL: &str = "FX {number} mix";
/// The reverbs' pictures: their heading, the names of the bands of the tail, and what is written at the foot of the
/// whole tail.
pub(crate) const MSG_TAIL_PICTURE: &str = "Tail";
pub(super) const MSG_LOW_BAND: &str = "100 Hz";
pub(super) const MSG_MIDDLE_BAND: &str = "1 kHz";
pub(super) const MSG_HIGH_BAND: &str = "6 kHz";
pub(super) const MSG_TAIL_SECONDS: &str = "60 dB down, over {value}";
/// A knob a block's effect offers the Mod Matrix, as the Moves picker names it, and the names of the knobs no setting's
/// short label names.
pub(crate) const MSG_BLOCK_KNOB: &str = "FX {number} / {name}";
pub(crate) const MSG_LOW_BOOST_KNOB: &str = "Low Boost";
pub(crate) const MSG_LOW_ATTEN_KNOB: &str = "Low Atten";
pub(crate) const MSG_HIGH_BOOST_KNOB: &str = "High Boost";
pub(crate) const MSG_HIGH_ATTEN_KNOB: &str = "High Atten";
pub(crate) const MSG_LOW_FREQ_KNOB: &str = "Low Freq";
pub(crate) const MSG_HIGH_FREQ_KNOB: &str = "High Freq";
pub(crate) const MSG_LOW_GAIN_KNOB: &str = "Low Gain";
pub(crate) const MSG_HIGH_GAIN_KNOB: &str = "High Gain";
/// The short labels the tab shows beside each setting.
pub(crate) const MSG_EFFECT_MIX_SHOWN: &str = "Mix";
/// An effect block holding no effect, as the effect picker shows it.
pub(crate) const MSG_NO_EFFECT_SHOWN: &str = "(empty)";
pub(crate) const MSG_DIFFUSION_LABEL: &str = "FX {number} diffusion";
pub(crate) const MSG_DIFFUSION_SHOWN: &str = "Diffusion";
pub(crate) const MSG_DRIVE_LABEL: &str = "FX {number} drive";
pub(crate) const MSG_DRIVE_SHOWN: &str = "Drive";
pub const MSG_FLUTTER_LABEL: &str = "FX {number} flutter";
pub(crate) const MSG_FLUTTER_SHOWN: &str = "Flutter";
pub(crate) const MSG_PRE_DELAY_LABEL: &str = "FX {number} pre-delay";
pub(crate) const MSG_PRE_DELAY_SHOWN: &str = "Pre-delay";
pub(crate) const MSG_PROGRAM_LABEL: &str = "FX {number} program";
pub(crate) const MSG_PROGRAM_SHOWN: &str = "Program";
pub(crate) const MSG_SPEED_LABEL: &str = "FX {number} speed";
pub(crate) const MSG_SPEED_SHOWN: &str = "Speed";
pub(crate) const MSG_STEREO_LABEL: &str = "FX {number} stereo";
pub(crate) const MSG_STEREO_SHOWN: &str = "Stereo";
pub const MSG_WOW_LABEL: &str = "FX {number} wow";
pub(crate) const MSG_WOW_SHOWN: &str = "Wow";
pub const MSG_FREQ_SHOWN: &str = "Freq";
pub(crate) const MSG_SLOPE_SHOWN: &str = "Slope";
