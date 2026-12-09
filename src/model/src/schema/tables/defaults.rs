// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const DEFAULT_TEMPO: i64 = 120;
pub const DEFAULT_STEP_SIZE: &str = "1/16";
pub const DEFAULT_TIME_SIGNATURE: &str = "4/4";
pub const DEFAULT_OCTAVE: i64 = 5;
pub const DEFAULT_DRUM_OCTAVE: i64 = 3;
pub const DEFAULT_OCTAVE_LABELS: &str = file_format::OctaveLabels::LIVE;
pub const DEFAULT_FOLLOW_ACTION: &str = file_format::FollowAction::WITH_SCENE;
pub const DEFAULT_LAUNCH_TOGETHER: bool = true;
pub const DEFAULT_KEYSWITCH_LEAD: i64 = 0;
pub const KEYSWITCH_VELOCITY: i64 = 100;
pub const DEFAULT_VELOCITY: i64 = 127;
/// The General MIDI sound a melodic instrument starts on when FluidSynth is chosen, the Acoustic Grand Piano, so that it
/// is heard at once.
pub const STARTING_GM_SOUND: i64 = 1;
pub const DEFAULT_TRACK_ACCENT: i64 = 15;
pub const DEFAULT_INSTRUMENT_ACCENT: i64 = 0;
pub const DEFAULT_PROBABILITY: i64 = 100;
pub const DEFAULT_RATCHET: i64 = 1;
pub const DEFAULT_REPEAT: i64 = 1;
/// The direction a clip morphs in where it is given a pattern to morph to and no direction.
pub const DEFAULT_MORPH_STYLE: &str = morph_styles::LEFT;
pub const NEW_PATTERN_STEPS: i64 = 16;
pub const DEFAULT_TRANSPOSE: i64 = 0;
pub const DEFAULT_GROOVE_CELL_LENGTH: &str = "1/16";
pub const DEFAULT_GROOVE: &str = GrooveSetting::NO_GROOVE;
pub const DEFAULT_LIVE_RESPONSIVENESS: &str = file_format::LiveResponsiveness::NEXT_BAR;
/// The middle of the stereo field, where an instrument stands unless its Pan says.
use crate::file::constants::file_format::GrooveSetting;
use crate::file::constants::file_format;
use crate::objects::clip::constants::morph_styles;
pub const DEFAULT_PAN: i64 = 50;
