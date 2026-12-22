// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds the instrument that Listen plays a pattern through: the one of a track that plays the pattern, else the one of
//! the song's Default Preview Instrument, else a new track's.

use llamatron_core::editing::described::HasSettings as _;

use crate::addresses::scope::ReadScope;
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::ids::TrackId;
use crate::objects::instrument::owner::InstrumentOwner;
use crate::objects::instrument::previews::preview_instrument;
use crate::objects::instrument::Instrument;
use crate::objects::setlist::uses::tracks_naming_in;
use crate::objects::setlist::Setlist;
use crate::objects::song;
use crate::objects::track::Track;
use crate::objects::track_type::{TrackType, TRACK_TYPE};

/// The instrument that Listen plays a pattern through.
#[derive(Clone, Debug, PartialEq)]
pub enum ListenInstrument {
    /// A track's, by its key.
    Held(String),
    /// The one of a new track of a kind.
    New(TrackType),
    /// The one a MIDI input is tried on, where no track's is played (3640 A): FluidSynth's piano where FluidSynth is
    /// installed, else a new melodic track's.
    Trial,
}

impl ListenInstrument {
    /// The key of the instrument the set holds, a track's; None for a new track's and for the one a MIDI input is tried
    /// on.
    pub fn key(&self) -> Option<&str> {
        match self {
            ListenInstrument::Held(key) => Some(key),
            ListenInstrument::New(_) | ListenInstrument::Trial => None,
        }
    }

    /// Whether a note it plays in a set sounds for as long as the note lasts (`Instrument::plays_lengths`); a key the set
    /// holds no instrument of, and the one a MIDI input is tried on, which plays melodies, do.
    pub fn plays_lengths(&self, setlist: &Setlist) -> bool {
        match self {
            ListenInstrument::Held(key) => {
                setlist.instrument(key).is_none_or(Instrument::plays_lengths)
            }
            ListenInstrument::New(kind) => Instrument::starting(*kind).plays_lengths(),
            ListenInstrument::Trial => true,
        }
    }
}

/// The key of the instrument a track of a song plays through.
pub fn instrument_key(setlist: &Setlist, song: &str, track: TrackId) -> Option<String> {
    let owner = setlist.song(song)?.instrument_owner(track)?;
    Some(InstrumentOwner { song, track: owner }.key())
}

/// The first track, from the left on Arrange, with a clip of the song that plays a pattern.
fn first_track_playing(scope: ReadScope<'_>, pattern: &str) -> Option<TrackId> {
    let song = scope.song();
    let plays = |track: TrackId| {
        song.scenes().iter().any(|scene| {
            tracks_naming_in(scene, SetSectionWords::PATTERNS, pattern).contains(&track)
        })
    };
    song.shown_tracks().into_iter().map(Track::id).find(|track| plays(*track))
}

/// The instrument a scale is listened to on: the Default Preview Instrument's track's, else a new melodic track's.
pub fn scale_instrument(scope: ReadScope<'_>) -> ListenInstrument {
    let track = scope.song().own(&song::PREVIEW_INSTRUMENT);
    let key = track.and_then(|track| instrument_key(scope.setlist(), scope.song_name(), track));
    key.map_or(ListenInstrument::New(TrackType::Normal), ListenInstrument::Held)
}

/// The track of the Default Preview Instrument field, if it is of a pattern's kind.
fn default_preview_track(scope: ReadScope<'_>, pattern: &str) -> Option<TrackId> {
    let song = scope.song();
    let id = song.own(&song::PREVIEW_INSTRUMENT)?;
    let kind = scope.setlist().pattern(pattern)?.get(&TRACK_TYPE);
    (song.track(id)?.get(&TRACK_TYPE) == kind).then_some(id)
}

/// The instrument that Listen plays a pattern through, from an editor opened from a clip of a track or from elsewhere.
pub fn listened_instrument(
    scope: ReadScope<'_>,
    pattern: &str,
    opened_track: Option<TrackId>,
) -> ListenInstrument {
    if let Some(instrument) = preview_instrument(pattern) {
        return ListenInstrument::Held(instrument.to_string());
    }
    let opened = opened_track.filter(|track| scope.song().track(*track).is_some());
    let track = opened
        .or_else(|| first_track_playing(scope, pattern))
        .or_else(|| default_preview_track(scope, pattern));
    let key = track.and_then(|track| instrument_key(scope.setlist(), scope.song_name(), track));
    if let Some(key) = key {
        return ListenInstrument::Held(key);
    }
    let held = scope.setlist().pattern(pattern);
    ListenInstrument::New(held.map_or(TrackType::Normal, |pattern| pattern.get(&TRACK_TYPE)))
}
