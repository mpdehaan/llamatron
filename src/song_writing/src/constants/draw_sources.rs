// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sources a song draws from, each by the word it is seeded by.

/// A source a song draws from, by the word it is seeded by, one each, so that drawing one again leaves the rest alone. A
/// song's draws follow from these words, so another word for a source would give every song other notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DrawSource(&'static str);

impl DrawSource {
    pub(crate) const TEMPO: DrawSource = DrawSource("tempo");
    pub(crate) const KEY: DrawSource = DrawSource("key");
    pub(crate) const VERSE_LOOP: DrawSource = DrawSource("verse loop");
    pub(crate) const CHORUS_LOOP: DrawSource = DrawSource("chorus loop");
    pub(crate) const SCALE: DrawSource = DrawSource("scale");
    pub(crate) const FORM: DrawSource = DrawSource("form");
    pub(crate) const SONG_TYPE: DrawSource = DrawSource("kind of song");
    pub(crate) const RIFF: DrawSource = DrawSource("riff");
    pub(crate) const PRE_CHORUS_LOOP: DrawSource = DrawSource("pre-chorus loop");
    pub(crate) const PRE_CHORUS_CHANCE: DrawSource = DrawSource("pre-chorus chance");
    pub(crate) const DRUM_DROP: DrawSource = DrawSource("drum drop");
    pub(crate) const BRIDGE_LOOP: DrawSource = DrawSource("bridge loop");
    pub(crate) const PRE_CHORUS_TUNE: DrawSource = DrawSource("pre-chorus tune");
    pub(crate) const BRIDGE_TUNE: DrawSource = DrawSource("bridge tune");
    pub(crate) const SOLO_LINE: DrawSource = DrawSource("solo line");
    pub(crate) const HOOK_RHYTHM: DrawSource = DrawSource("hook rhythm");
    pub(crate) const HOOK_PITCHES: DrawSource = DrawSource("hook pitches");
    pub(crate) const HOOK_PICK: DrawSource = DrawSource("hook pick");
    pub(crate) const MAIN_STRUCTURE: DrawSource = DrawSource("main structure");
    pub(crate) const VERSE_STRUCTURE: DrawSource = DrawSource("verse structure");
    pub(crate) const PRE_CHORUS_STRUCTURE: DrawSource = DrawSource("pre-chorus structure");
    pub(crate) const CHORUS_TUNE: DrawSource = DrawSource("chorus tune");
    pub(crate) const CHORUS_LINES: DrawSource = DrawSource("chorus lines");
    pub(crate) const VERSE_TUNE: DrawSource = DrawSource("verse tune");
    pub(crate) const VERSE_RETURNS: DrawSource = DrawSource("verse returns");
    pub(crate) const KEY_CHANGE: DrawSource = DrawSource("key change");

    /// The word a song's draws of it are seeded by.
    pub(crate) fn word(self) -> &'static str {
        self.0
    }
}
