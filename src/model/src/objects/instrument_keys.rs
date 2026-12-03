// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key that reaches the instrument a track holds, in place of an instrument's name: the song and the track, which no
//! name typed or read from a file can be taken for.

/// A character no name typed or read from a file holds.
const KEY_MARK: char = '\u{2}';

/// The song and the track that hold an instrument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HoldingTrack<'k> {
    pub song: &'k str,
    pub track: &'k str,
}

impl<'k> HoldingTrack<'k> {
    pub fn key(self) -> String {
        format!("{KEY_MARK}{}{KEY_MARK}{}", self.song, self.track)
    }

    /// The track a key reaches the instrument of, or None for the name of one of the set's.
    pub fn of_key(key: &'k str) -> Option<HoldingTrack<'k>> {
        let (song, track) = key.strip_prefix(KEY_MARK)?.split_once(KEY_MARK)?;
        Some(HoldingTrack { song, track })
    }
}

/// What a person sees an instrument called: the track that holds it, or its name.
pub fn instrument_label(key: &str) -> &str {
    HoldingTrack::of_key(key).map_or(key, |held| held.track)
}
