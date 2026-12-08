// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's own names: the word each named source of its draws is seeded by, and what joins a song's seed to
//! that word.

/// What stands between a song's seed and a source's word in the text a source is seeded from.
pub(crate) const SEED_JOIN: &str = ":";

/// The words of the sources a song's draws come from, one each, so that drawing one again leaves the rest alone.
pub(crate) struct SourceWord;

impl SourceWord {
    pub(crate) const TEMPO: &'static str = "tempo";
    pub(crate) const KEY: &'static str = "key";
    pub(crate) const VERSE_LOOP: &'static str = "verse loop";
    pub(crate) const CHORUS_LOOP: &'static str = "chorus loop";
    pub(crate) const SCALE: &'static str = "scale";
    pub(crate) const FORM: &'static str = "form";
    pub(crate) const KIND: &'static str = "kind of song";
    pub(crate) const RIFF: &'static str = "riff";
    pub(crate) const PRE_CHORUS_LOOP: &'static str = "pre-chorus loop";
    pub(crate) const PRE_CHORUS_CHANCE: &'static str = "pre-chorus chance";
    pub(crate) const DRUM_DROP: &'static str = "drum drop";
    pub(crate) const BRIDGE_LOOP: &'static str = "bridge loop";
    pub(crate) const PRE_CHORUS_TUNE: &'static str = "pre-chorus tune";
    pub(crate) const BRIDGE_TUNE: &'static str = "bridge tune";
    pub(crate) const SOLO_LINE: &'static str = "solo line";
    pub(crate) const HOOK_RHYTHM: &'static str = "hook rhythm";
    pub(crate) const HOOK_PITCHES: &'static str = "hook pitches";
    pub(crate) const HOOK_PICK: &'static str = "hook pick";
    pub(crate) const CHORUS_TUNE: &'static str = "chorus tune";
    pub(crate) const CHORUS_LINES: &'static str = "chorus lines";
    pub(crate) const VERSE_TUNE: &'static str = "verse tune";
    pub(crate) const VERSE_RETURNS: &'static str = "verse returns";
    pub(crate) const KEY_CHANGE: &'static str = "key change";
}
