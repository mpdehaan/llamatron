// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set file's words for a sound: its settings, its parts and their settings, the Mod Matrix's sources and
//! destinations, and the values each takes.

use llamatron_midi::drums::GmDrum;

pub struct SoundWords;

impl SoundWords {
    pub const VOICES: &'static str = "voices";
    pub(crate) const LEGATO: &'static str = "legato";
    pub const FILTER: &'static str = "filter";
}

pub struct SoundPart;

impl SoundPart {
    pub const ENV1: &'static str = "env1";
    pub(crate) const ENV2: &'static str = "env2";
    pub(crate) const ENV3: &'static str = "env3";
}

pub struct PartWords;

impl PartWords {
    pub(crate) const PULSE_WIDTH: &'static str = "pulse_width";
    pub const INTERVAL: &'static str = "interval";
    pub const CUTOFF: &'static str = "cutoff";
    pub const RESONANCE: &'static str = "resonance";
}

pub struct VactrolLight;

impl VactrolLight {
    pub const STRIKE: &'static str = "strike";
}

pub struct FilterSharing;

impl FilterSharing {
    pub const PER_NOTE: &'static str = "per_note";
    pub(crate) const SHARED: &'static str = "shared";
}

pub struct GlideShape;

impl GlideShape {
    pub(crate) const FIXED_LOG: &'static str = "fixed_log";
    pub const FIXED_LINEAR: &'static str = "fixed_linear";
    pub const LINEAR: &'static str = "linear";
}

pub(crate) struct MatrixSource;

impl MatrixSource {
    pub(crate) const NONE: &'static str = "none";
    pub(crate) const LFO1: &'static str = "lfo1";
    pub(crate) const LFO2: &'static str = "lfo2";
    pub(crate) const LFO3: &'static str = "lfo3";
    pub(crate) const LFO4: &'static str = "lfo4";
}

pub(crate) struct MatrixDestination;

impl MatrixDestination {
    pub(crate) const PITCH: &'static str = "pitch";
    pub(crate) const DETUNE: &'static str = "detune";
    pub(crate) const AMP: &'static str = "amp";
}

pub(crate) struct DutyWords;

impl DutyWords {
    pub(crate) const EIGHTH: &'static str = "eighth";
    pub(crate) const QUARTER: &'static str = "quarter";
    pub(crate) const HALF: &'static str = "half";
    pub(crate) const THREE_QUARTERS: &'static str = "three_quarters";
}

pub struct ChipDirection;

impl ChipDirection {
    pub const UP: &'static str = "up";
    pub const DOWN: &'static str = "down";
}

pub struct LfoWords;

impl LfoWords {
    pub const ON: &'static str = "on";
    pub const RESTART: &'static str = "restart";
}

pub(crate) struct DriveCurveWords;

impl DriveCurveWords {
    pub(crate) const SOFT: &'static str = "soft";
    pub(crate) const WARM: &'static str = "warm";
    pub(crate) const HARD: &'static str = "hard";
    pub(crate) const FOLD: &'static str = "fold";
    pub(crate) const WRAP: &'static str = "wrap";
}

/// The sources that swing from -1 to 1 rather than rising from 0 to 1.
pub static BIPOLAR_SOURCES: &[&str] = &[
    "lfo1",
    "lfo2",
    "lfo3",
    "lfo4",
    "lfo1_slow_x",
    "lfo1_slow_y",
    "lfo1_slow_z",
    "lfo1_slower_x",
    "lfo1_slower_y",
    "lfo1_slower_z",
    "lfo1_slowest_x",
    "lfo1_slowest_y",
    "lfo1_slowest_z",
    "lfo2_slow_x",
    "lfo2_slow_y",
    "lfo2_slow_z",
    "lfo2_slower_x",
    "lfo2_slower_y",
    "lfo2_slower_z",
    "lfo2_slowest_x",
    "lfo2_slowest_y",
    "lfo2_slowest_z",
    "lfo3_slow_x",
    "lfo3_slow_y",
    "lfo3_slow_z",
    "lfo3_slower_x",
    "lfo3_slower_y",
    "lfo3_slower_z",
    "lfo3_slowest_x",
    "lfo3_slowest_y",
    "lfo3_slowest_z",
    "lfo4_slow_x",
    "lfo4_slow_y",
    "lfo4_slow_z",
    "lfo4_slower_x",
    "lfo4_slower_y",
    "lfo4_slower_z",
    "lfo4_slowest_x",
    "lfo4_slowest_y",
    "lfo4_slowest_z",
    "random",
    "osc",
    "osc1",
    "osc2",
    "osc3",
];

pub struct KitVoiceWords;

impl KitVoiceWords {
    pub const SOUND: &'static str = "sound";
    pub const NAME: &'static str = "name";
    pub const NOTE: &'static str = "note";
    pub const PAN: &'static str = "pan";
}

/// The sound each of MechaDrum's twelve voices plays, in the voices' order.
pub static MECHADRUM_SOUNDS: &[i64] = &[
    GmDrum::KICK,
    GmDrum::KICK_2,
    GmDrum::SNARE,
    GmDrum::HIGH_CONGA,
    GmDrum::LOW_TOM,
    GmDrum::MID_TOM,
    GmDrum::HIGH_TOM,
    GmDrum::CLOSED_HAT,
    GmDrum::OPEN_HAT,
    GmDrum::RIM,
    GmDrum::CLAP,
    GmDrum::COWBELL,
];
