// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the song wizard gives what it makes: its tracks, scenes and patterns. Each is a
//! placeholder until the user names it.

pub const MSG_WIZARD_CHORDS_TRACK: &str = "CHORDS";
pub const MSG_WIZARD_TUNE_TRACK: &str = "tune";
pub const MSG_WIZARD_GUITAR_TRACK: &str = "guitar";
pub const MSG_WIZARD_BASS_TRACK: &str = "bass";
pub const MSG_WIZARD_KICK_TRACK: &str = "kick";
pub const MSG_WIZARD_SNARE_TRACK: &str = "snare";
pub const MSG_WIZARD_HATS_TRACK: &str = "hats";
pub const MSG_WIZARD_TOMS_TRACK: &str = "toms";
pub const MSG_WIZARD_CRASH_TRACK: &str = "crash";
pub const MSG_WIZARD_CLAP_TRACK: &str = "clap";
pub const MSG_WIZARD_RIDE_TRACK: &str = "ride";
pub const MSG_WIZARD_TAMBOURINE_TRACK: &str = "tambourine";
pub const MSG_WIZARD_COWBELL_TRACK: &str = "cowbell";
pub const MSG_WIZARD_ORGAN_TRACK: &str = "organ";
pub const MSG_WIZARD_LEAD_TRACK: &str = "lead";
pub const MSG_WIZARD_VOICES_TRACK: &str = "voices";
pub const MSG_WIZARD_PIANO_TRACK: &str = "piano";
pub const MSG_WIZARD_KEYS_TRACK: &str = "keys";
pub const MSG_WIZARD_STRINGS_TRACK: &str = "strings";
pub const MSG_WIZARD_HORNS_TRACK: &str = "horns";
pub const MSG_WIZARD_STATE_PATTERN: &str = "{name} {state}";
pub const MSG_WIZARD_QUIET_STATE: &str = "quiet";
pub const MSG_WIZARD_MAIN_STATE: &str = "main";
pub const MSG_WIZARD_STRONG_STATE: &str = "strong";
pub const MSG_WIZARD_PEAK_STATE: &str = "peak";
pub const MSG_WIZARD_LAST_CHORD_PATTERN: &str = "{name} last chord";
pub const MSG_WIZARD_SCALE: &str = "{root}_{kind}";
/// Each swing groove the wizard plays a song in, named as the factory grooves are: its pairs of eighths, or of
/// sixteenths, and the percentage of the pair the second note starts at.
pub const MSG_WIZARD_EIGHTH_SWING_54: &str = "8th swing 54";
pub const MSG_WIZARD_EIGHTH_SWING_56: &str = "8th swing 56";
pub const MSG_WIZARD_EIGHTH_SWING_58: &str = "8th swing 58";
pub const MSG_WIZARD_EIGHTH_SWING_66: &str = "8th swing 66";
pub const MSG_WIZARD_SIXTEENTH_SWING_54: &str = "swing 54";
pub const MSG_WIZARD_SIXTEENTH_SWING_56: &str = "swing 56";
pub const MSG_WIZARD_SIXTEENTH_SWING_58: &str = "swing 58";
pub const MSG_WIZARD_SIXTEENTH_SWING_62: &str = "swing 62";
pub const MSG_WIZARD_SCENE: &str = "{part} {number}";
pub const MSG_WIZARD_SECTION_PATTERN: &str = "{name} {scene}";
/// The pattern of a player's riff, written first and played in its verses and choruses.
pub const MSG_WIZARD_RIFF_PATTERN: &str = "{name} riff";
/// The bar of rest a player's clip plays until the player comes in.
pub const MSG_WIZARD_REST_PATTERN: &str = "{name} rest";
