// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How many melodic tracks of a song play through FluidSynth, which has a channel for 15; its drum tracks share one
//! channel more. A muted track takes no channel.

use llamatron_names::file_format::TrackSetting;
use llamatron_names::midi::MELODIC_CHANNELS;

use crate::file::data::Data;
use crate::objects::instrument::Instrument;
use crate::objects::setlist::Setlist;
use crate::objects::song::{Song, Track};

/// The most melodic tracks of a song that FluidSynth plays.
pub const MOST_FLUIDSYNTH_TRACKS: usize = MELODIC_CHANNELS.len();

fn is_heard_melody(track: &Track) -> bool {
    let is_muted = track
        .stored_value(TrackSetting::MUTE)
        .is_some_and(Data::is_true);
    !track.is_drum() && !is_muted
}

impl Song {
    fn uses_fluidsynth(&self, track: &Track, setlist: &Setlist) -> bool {
        self.instrument_of(track, setlist)
            .is_some_and(Instrument::uses_fluidsynth)
    }

    fn takes_fluidsynth_channel(&self, track: &Track, setlist: &Setlist) -> bool {
        is_heard_melody(track) && self.uses_fluidsynth(track, setlist)
    }

    fn fluidsynth_track_count(&self, setlist: &Setlist) -> usize {
        self.tracks()
            .iter()
            .filter(|(_, track)| self.takes_fluidsynth_channel(track, setlist))
            .count()
    }

    fn has_channels_for(&self, more_tracks: usize, setlist: &Setlist) -> bool {
        more_tracks == 0
            || self.fluidsynth_track_count(setlist) + more_tracks <= MOST_FLUIDSYNTH_TRACKS
    }

    /// Whether FluidSynth has a channel for one more melodic track.
    pub fn has_fluidsynth_channel(&self, setlist: &Setlist) -> bool {
        let one_track = 1;
        self.has_channels_for(one_track, setlist)
    }

    /// Whether a track plays through FluidSynth in a song that has more such tracks than FluidSynth has channels.
    pub fn exceeds_fluidsynth(&self, track: &str, setlist: &Setlist) -> bool {
        let held = self.track(track);
        held.is_some_and(|held| self.takes_fluidsynth_channel(held, setlist))
            && self.fluidsynth_track_count(setlist) > MOST_FLUIDSYNTH_TRACKS
    }

    /// Whether a track's instrument can play through FluidSynth, with those of the tracks that use it.
    pub fn can_play_fluidsynth(&self, owner: &str, setlist: &Setlist) -> bool {
        let gains_channel = |name: &str, track: &Track| {
            (name == owner || self.instrument_owner(name) == Some(owner))
                && is_heard_melody(track)
                && !self.uses_fluidsynth(track, setlist)
        };
        let gaining = self
            .tracks()
            .iter()
            .filter(|(name, track)| gains_channel(name, track));
        self.has_channels_for(gaining.count(), setlist)
    }

    /// Whether a track can play through another track's instrument.
    pub fn can_use_instrument(&self, track: &str, other: &str, setlist: &Setlist) -> bool {
        let (Some(track), Some(other)) = (self.track(track), self.track(other)) else {
            return false;
        };
        !is_heard_melody(track)
            || !self.uses_fluidsynth(other, setlist)
            || self.uses_fluidsynth(track, setlist)
            || self.has_fluidsynth_channel(setlist)
    }

    /// Whether a muted track can be unmuted.
    pub fn can_unmute(&self, track: &str, setlist: &Setlist) -> bool {
        self.track(track).is_none_or(|track| {
            track.is_drum()
                || !self.uses_fluidsynth(track, setlist)
                || self.has_fluidsynth_channel(setlist)
        })
    }
}
