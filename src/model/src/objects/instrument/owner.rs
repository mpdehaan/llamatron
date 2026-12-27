// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key that reaches a track's instrument: the song and the track's id, which no name typed or read from a file can be
//! taken for.

use llamatron_core::data::Data;
use llamatron_math::Rational;

use crate::objects::ids::TrackId;
use crate::objects::setlist::Setlist;

/// A character no name typed or read from a file holds.
const KEY_MARK: char = '\u{2}';

/// The song and the track that hold an instrument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InstrumentOwner<'k> {
    pub song: &'k str,
    pub track: TrackId,
}

impl<'k> InstrumentOwner<'k> {
    pub fn key(self) -> String {
        format!("{KEY_MARK}{}{KEY_MARK}{}", self.song, self.track.to_data().as_written())
    }

    /// The track a key reaches the instrument of, or None for any other text.
    pub fn of_key(key: &'k str) -> Option<InstrumentOwner<'k>> {
        let (song, track) = key.strip_prefix(KEY_MARK)?.split_once(KEY_MARK)?;
        let track = TrackId::from_data(&Data::Whole(Rational::parse_whole(track).ok()?))?;
        Some(InstrumentOwner { song, track })
    }
}

/// What a person sees an instrument called: its track's name, else the key as it is, such as a preview instrument's.
pub fn instrument_label(setlist: &Setlist, key: &str) -> String {
    let owner = InstrumentOwner::of_key(key);
    let track = owner.and_then(|owner| setlist.song(owner.song)?.track(owner.track));
    track.map_or_else(|| key.to_string(), |track| track.name())
}
