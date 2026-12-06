// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the song wizard gives what it makes: its tracks, scenes and patterns, and its players' chains. Each is a
//! placeholder until the user names it.

pub const MSG_WIZARD_CHORDS_TRACK: &str = "CHORDS";
pub const MSG_WIZARD_TUNE_TRACK: &str = "tune";
pub const MSG_WIZARD_GUITAR_TRACK: &str = "guitar";
pub const MSG_WIZARD_KEYS_TRACK: &str = "keys";
pub const MSG_WIZARD_BASS_TRACK: &str = "bass";
pub const MSG_WIZARD_KICK_TRACK: &str = "kick";
pub const MSG_WIZARD_SNARE_TRACK: &str = "snare";
pub const MSG_WIZARD_HATS_TRACK: &str = "hats";
pub const MSG_WIZARD_TOMS_TRACK: &str = "toms";
pub const MSG_WIZARD_CRASH_TRACK: &str = "crash";
pub const MSG_WIZARD_SCALE: &str = "{root}_{kind}";
pub const MSG_WIZARD_SCENE: &str = "{part} {number}";
pub const MSG_WIZARD_SECTION_PATTERN: &str = "{name} {scene}";
pub const MSG_WIZARD_PART_PATTERN: &str = "{name} {part}";
pub const MSG_WIZARD_PLAYER_CHAIN: &str = "{name} player";
