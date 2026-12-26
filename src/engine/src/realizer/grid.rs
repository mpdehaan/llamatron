// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a render hands back: the grid of every written-out scene's finished clips, a column a track.

use llamatron_math::Rational;
use llamatron_model::objects::ids::TrackId;
use llamatron_strings::utils::pairs::lookup;

use crate::clip::FinishedClip;
use crate::error::Rendered;
use crate::song_events::Keyswitches;

/// A song rendered: its tracks, and each written-out scene's name and clips by track.
pub struct ExportedSong {
    pub tracks: Vec<TrackId>,
    pub columns: Vec<ExportedTrack>,
    pub rows: Vec<ExportedScene>,
    /// The song's tempo, and its time signature.
    pub tempo: f64,
    pub time_signature: llamatron_model::values::time_signature::TimeSignature,
}

/// A track as the exports write it: its name, whether it is muted or plays drums, its instrument's General MIDI sound, and
/// the pan CC's value its instrument's Pan gives, where set, and whether an export writes its keyswitch notes.
pub struct ExportedTrack {
    pub id: TrackId,
    pub name: String,
    pub mute: bool,
    pub drum: bool,
    pub gm_sound: Option<i64>,
    pub pan: Option<i64>,
    pub keyswitches: Keyswitches,
}

pub struct ExportedScene {
    pub name: String,
    pub tempo: Option<f64>,
    /// The changes of tempo inside the row after its start, where its scene ramps, each with its time from the row's start.
    pub tempo_changes: Vec<(Rational, f64)>,
    pub clips: Vec<(TrackId, FinishedClip)>,
}

impl ExportedScene {
    /// How long the row lasts, in whole notes: as long as its longest clip, and no time at all with no clip.
    pub fn length(&self) -> Rendered<Rational> {
        let mut longest = Rational::ZERO;
        for (_, clip) in &self.clips {
            longest = longest.max(clip.total_length()?);
        }
        Ok(longest)
    }

    /// The clip a track plays in the row, or None where it plays none.
    pub fn clip_of(&self, track: TrackId) -> Option<&FinishedClip> {
        lookup(&self.clips, &track)
    }
}
