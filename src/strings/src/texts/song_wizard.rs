// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const MSG_PART_AT_LEVEL: &str = "{} at {}";
pub const MSG_PART_BESIDE: &str = "{} {}: {}";
pub const MSG_SECTION_START_PART: &str = "{} start";
pub const MSG_TIMING_CHAIN: &str = "{} timing";
pub const MSG_PLAYED_BY: &str = "{}: {}. {}";
pub const MSG_PLAYED_BY_OWN: &str = "{}: a player of gauges set one by one.";
pub const MSG_MADE_SONG_NOTES: &str = "{title}: a {style} song, {template}, made by the song wizard from the style template and the song's picks.\n\n{picks}\n\n{form}\n";
pub const MSG_MADE_PICK: &str = "{}: {}.";
pub const MSG_MADE_SCENE: &str = "Scene {}, {}, {} bars.";
pub const MSG_PART_OF_SECTION: &str = "{} {}";
pub const MSG_OWN_TUNE_PART: &str = "{kind} tune";
pub const MSG_PIECE_INSTRUMENT: &str = "{} sound";
pub const MSG_CHORDS_TRACK: &str = "CHORDS";
pub const MSG_CHORDS_INSTRUMENT: &str = "chords guide";
pub const MSG_FOLLOW_CHORDS_NAME: &str = "follow chords";
pub const MSG_TUNE_PHRASING_NAME: &str = "tune phrasing";
pub const MSG_MUSICIAN_NAME: &str = "{} player";
pub const MSG_REPEATED_SCENE: &str = "{} {}";
pub const MSG_PLAN_ENERGY: &str = "Energy {}.";
pub const MSG_PLAN_LEAVES_TAIL: &str = "Leaves with: {}.";
pub const MSG_PLAN_LEAVES_FILL: &str = "Leaves with a fill, {}.";
pub const MSG_PLAN_SET_UP: &str = "Last bar on chord {}.";
pub const MSG_PLAN_HOOK: &str = "The hook: {}.";
pub const MSG_PLAN_STAGE: &str = "Its shape: {}.";
pub const MSG_PLAYER: &str = "{} {}";
pub static MSG_PLAYER_FAMILIES: &[&str] = &["Llama", "Alpaca", "Vicuna", "Guanaco"];
pub static MSG_DRUMMERS: &[&str] = &["Larry", "Lucy", "Thomas", "Animal"];
pub static MSG_BASS_PLAYERS: &[&str] = &["Michael", "Sam", "Peter", "Chester"];
pub static MSG_RHYTHM_PLAYERS: &[&str] = &["Eric", "Jane", "Graham", "Sark"];
pub static MSG_LEAD_PLAYERS: &[&str] = &["George", "Edmund", "Dave", "Ed"];
pub static MSG_KEYS_PLAYERS: &[&str] = &["Susan", "Egon", "Ralph", "Eleanor"];
pub static MSG_SESSION_PLAYERS: &[&str] = &["Session", "Session", "Session", "Session"];
