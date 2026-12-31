// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chords that sound under a pattern where a clip plays it, as the play going on or last made plays them.

use llamatron_document::Document;
use llamatron_engine::realizer::chords_under::ClipSurroundings;
use llamatron_model::objects::ids::{ClipId, TrackId};
use llamatron_model::objects::pattern::chord_spans::SoundingChord;

use crate::launches::Playback;

/// The seed that the random parts of the notes a page shows are drawn from before anything has played.
const SEED_BEFORE_A_PLAY: i64 = 0;

/// The tracks beside a clip that play chords in its scene, in Arrange's order, the one of them the chords under the
/// clip's pattern are read from, and those chords.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChordsUnder {
    pub tracks: Vec<TrackId>,
    pub track: Option<TrackId>,
    pub chords: Vec<SoundingChord>,
}

impl Playback {
    /// The seed that the notes a page shows are worked out with: that of the play now going on or last made.
    pub fn last_play_seed(&self) -> i64 {
        self.transport().play_seed().unwrap_or(SEED_BEFORE_A_PLAY)
    }

    /// The chords under a pattern where a clip of the current song plays it, read from a track chosen, none where it plays
    /// no chord in the clip's scene; and the tracks that do. Nothing where the clip's scene never plays.
    pub fn chords_under(
        &self,
        document: &Document,
        (pattern, clip): (&str, ClipId),
        chosen: Option<TrackId>,
    ) -> ChordsUnder {
        let seed = self.last_play_seed();
        let Some(around) = ClipSurroundings::of(document.scope(), clip, seed) else {
            return ChordsUnder::default();
        };
        let tracks = around.chord_tracks();
        let track = chosen.filter(|track| tracks.contains(track));
        let chords = track.map(|track| around.chords_under(pattern, track)).unwrap_or_default();
        ChordsUnder { tracks, track, chords }
    }
}
