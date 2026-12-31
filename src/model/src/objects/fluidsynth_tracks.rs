// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How many melodic tracks of a song play through FluidSynth, which has a channel for 15, and the refusal of one more.
//! Its drum tracks play through channels of their own, which are not counted, and a muted track takes no channel.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_midi::MELODIC_CHANNELS;
use llamatron_strings::{errors, fill, named};

use crate::objects::ids::TrackId;
use crate::objects::instrument::Instrument;
use crate::objects::song::Song;
use crate::objects::track::{Track, MUTE};

/// The most melodic tracks of a song that FluidSynth plays.
pub const MOST_FLUIDSYNTH_TRACKS: usize = MELODIC_CHANNELS.len();

fn is_heard_melody(track: &Track) -> bool {
    !track.is_drum() && !track.get(&MUTE)
}

impl Song {
    fn uses_fluidsynth(&self, track: &Track) -> bool {
        self.instrument_of(track).is_some_and(Instrument::uses_fluidsynth)
    }

    fn takes_fluidsynth_channel(&self, track: &Track) -> bool {
        is_heard_melody(track) && self.uses_fluidsynth(track)
    }

    fn fluidsynth_track_count(&self) -> usize {
        self.tracks().iter().filter(|track| self.takes_fluidsynth_channel(track)).count()
    }

    fn has_channels_for(&self, more_tracks: usize) -> bool {
        more_tracks == 0 || self.fluidsynth_track_count() + more_tracks <= MOST_FLUIDSYNTH_TRACKS
    }

    /// Whether FluidSynth has a channel for one more melodic track.
    pub(crate) fn has_fluidsynth_channel(&self) -> bool {
        let one_track = 1;
        self.has_channels_for(one_track)
    }

    /// Whether a track can be added to the song, as a copy is pasted: FluidSynth has a channel for it where it would
    /// take one.
    pub(crate) fn can_add_track(&self, track: &Track) -> bool {
        !self.takes_fluidsynth_channel(track) || self.has_fluidsynth_channel()
    }

    /// Whether a track's instrument can play through FluidSynth, with those of the tracks that use it.
    pub(crate) fn can_play_fluidsynth(&self, owner: TrackId) -> bool {
        let gains_channel = |track: &&Track| {
            (track.id() == owner || self.instrument_owner(track.id()) == Some(owner))
                && is_heard_melody(track)
                && !self.uses_fluidsynth(track)
        };
        let gaining = self.tracks().iter().filter(gains_channel);
        self.has_channels_for(gaining.count())
    }

    /// Whether a track can play through another track's instrument.
    pub(crate) fn can_use_instrument(&self, track: TrackId, other: TrackId) -> bool {
        let (Some(track), Some(other)) = (self.track(track), self.track(other)) else {
            return false;
        };
        !is_heard_melody(track)
            || !self.uses_fluidsynth(other)
            || self.uses_fluidsynth(track)
            || self.has_fluidsynth_channel()
    }

    /// Whether a muted track can be unmuted.
    pub fn can_unmute(&self, track: &Track) -> bool {
        track.is_drum() || !self.uses_fluidsynth(track) || self.has_fluidsynth_channel()
    }
}

/// Why FluidSynth has no channel for one more melodic track, naming how many it can be used on at most.
pub(crate) fn fluidsynth_limit_text() -> String {
    named(errors::ERR_FLUIDSYNTH_TRACKS_FULL, &[(fill::MOST, MOST_FLUIDSYNTH_TRACKS.into())])
}

/// The refusal of a melodic track FluidSynth has no channel for, under its title, wherever a track is added, unmuted
/// or given FluidSynth.
pub fn fluidsynth_limit() -> Refused {
    Refused::shown(errors::ERR_FLUIDSYNTH_LIMIT_TITLE, vec![fluidsynth_limit_text()])
}
