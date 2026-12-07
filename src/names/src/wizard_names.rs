// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's own names: the word each named source of its draws is seeded by, and what joins a song's seed to
//! that word.

/// What stands between a song's seed and a source's word in the text a source is seeded from.
pub const SEED_JOIN: &str = ":";

/// The words of the sources a song's draws come from, one each, so that drawing one again leaves the rest alone.
pub struct SourceWord;

impl SourceWord {
    pub const TEMPO: &'static str = "tempo";
    pub const KEY: &'static str = "key";
    pub const VERSE_LOOP: &'static str = "verse loop";
    pub const CHORUS_LOOP: &'static str = "chorus loop";
    pub const SCALE: &'static str = "scale";
    pub const FORM: &'static str = "form";
    pub const KIND: &'static str = "kind of song";
    pub const RIFF: &'static str = "riff";
    pub const PRE_CHORUS_LOOP: &'static str = "pre-chorus loop";
    pub const PRE_CHORUS_CHANCE: &'static str = "pre-chorus chance";
    pub const DRUM_DROP: &'static str = "drum drop";
    pub const BRIDGE_LOOP: &'static str = "bridge loop";
    pub const PRE_CHORUS_TUNE: &'static str = "pre-chorus tune";
    pub const BRIDGE_TUNE: &'static str = "bridge tune";
    pub const SOLO_LINE: &'static str = "solo line";
    pub const HOOK_RHYTHM: &'static str = "hook rhythm";
    pub const HOOK_PITCHES: &'static str = "hook pitches";
    pub const HOOK_PICK: &'static str = "hook pick";
    pub const CHORUS_TUNE: &'static str = "chorus tune";
    pub const CHORUS_LINES: &'static str = "chorus lines";
    pub const VERSE_TUNE: &'static str = "verse tune";
    pub const VERSE_RETURNS: &'static str = "verse returns";
    pub const KEY_CHANGE: &'static str = "key change";
}
