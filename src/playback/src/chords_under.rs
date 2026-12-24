// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chords that sound under a pattern where a clip plays it, as the play going on or last made plays them.

use llamatron_document::Document;
use llamatron_engine::realizer::chords_under::ClipSurroundings;
use llamatron_model::objects::ids::{ClipId, TrackId};
use llamatron_model::objects::pattern::chord_spans::SoundingChord;

use crate::launches::Playback;

/// The seed the chords' random parts are drawn from before anything has played.
const SEED_BEFORE_A_PLAY: i64 = 0;

/// The track the chords under a pattern are read from: the first of its scene that plays chords, a track chosen, or
/// none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChordTrack {
    #[default]
    FirstTrack,
    Track(TrackId),
    Nowhere,
}

/// The chords under a pattern, and the track they are read from, none where they are read from none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChordsUnder {
    pub track: Option<TrackId>,
    pub chords: Vec<SoundingChord>,
}

impl Playback {
    /// The seed the chords under a pattern are worked out with: the play's now going on or last made.
    pub fn chords_seed(&self) -> i64 {
        self.transport().play_seed().unwrap_or(SEED_BEFORE_A_PLAY)
    }

    /// The chords under a pattern where a clip of the current song plays it, read from a track of the clip's scene; none
    /// where the clip's scene never plays.
    pub fn chords_under(
        &self,
        document: &Document,
        (pattern, clip): (&str, ClipId),
        from: ChordTrack,
    ) -> ChordsUnder {
        let place = (document.setlist(), document.song());
        let Some(around) = ClipSurroundings::of(place, clip, self.chords_seed()) else {
            return ChordsUnder::default();
        };
        let track = match from {
            ChordTrack::FirstTrack => around.first_chord_track(),
            ChordTrack::Track(track) => Some(track),
            ChordTrack::Nowhere => None,
        };
        let chords = track.map(|track| around.chords_under(pattern, track)).unwrap_or_default();
        ChordsUnder { track, chords }
    }
}
