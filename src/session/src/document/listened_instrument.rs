// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds the instrument that Listen plays a pattern through: the one of a track that plays the pattern, else the one of
//! the song's Default Preview Instrument, else a new track's.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::previews::preview_instrument;
use llamatron_model::objects::setlist::uses::tracks_naming_in;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};

use crate::document::Document;

/// The instrument that Listen plays a pattern through.
#[derive(Clone, Debug, PartialEq)]
pub enum ListenInstrument {
    /// A track's, by its key.
    Held(String),
    /// The one of a new track of a kind.
    New(TrackType),
}

/// The key of the instrument a track of a song plays through.
pub fn instrument_key(setlist: &Setlist, song: &str, track: &str) -> Option<String> {
    let owner = setlist.song(song)?.instrument_owner(track)?;
    Some(InstrumentOwner { song, track: &owner }.key())
}

impl Document {
    /// The first track, from the left on Arrange, with a clip of the current song that plays a pattern.
    fn first_track_playing(&self, pattern: &str) -> Option<&str> {
        let song = self.song();
        let plays = |track: &str| {
            song.scenes().iter().any(|scene| {
                let tracks = tracks_naming_in(scene, SetSectionWords::PATTERNS, pattern);
                tracks.iter().any(|found| found == track)
            })
        };
        let mut names = song.shown_tracks().into_iter().map(|(name, _)| name);
        names.find(|name| plays(name)).map(String::as_str)
    }

    /// The instrument a scale is listened to on: the Default Preview Instrument's track's, else a new melodic track's.
    pub fn scale_instrument(&self) -> ListenInstrument {
        let song = self.song();
        let track = song.own(&song::PREVIEW_INSTRUMENT);
        let song_name = self.current_song_name();
        let key = track.and_then(|track| instrument_key(self.setlist(), song_name, &track));
        key.map_or(ListenInstrument::New(TrackType::Normal), ListenInstrument::Held)
    }

    /// The track of the Default Preview Instrument field, if it is of a pattern's kind.
    fn default_preview_track(&self, pattern: &str) -> Option<&str> {
        let song = self.song();
        let name = song.own(&song::PREVIEW_INSTRUMENT)?;
        let kind = self.setlist().pattern(pattern)?.get(&TRACK_TYPE);
        let (found, track) = song.tracks().iter().find(|(found, _)| *found == name)?;
        (track.get(&TRACK_TYPE) == kind).then_some(found.as_str())
    }

    /// The instrument that Listen plays a pattern through, from an editor opened from a clip of a track or from elsewhere.
    pub fn listened_instrument(
        &self,
        pattern: &str,
        opened_track: Option<&str>,
    ) -> ListenInstrument {
        if let Some(instrument) = preview_instrument(pattern) {
            return ListenInstrument::Held(instrument.to_string());
        }
        let opened = opened_track.filter(|track| self.song().track(track).is_some());
        let track = opened
            .or_else(|| self.first_track_playing(pattern))
            .or_else(|| self.default_preview_track(pattern));
        let key =
            track.and_then(|track| instrument_key(self.setlist(), self.current_song_name(), track));
        if let Some(key) = key {
            return ListenInstrument::Held(key);
        }
        let held = self.setlist().pattern(pattern);
        ListenInstrument::New(held.map_or(TrackType::Normal, |pattern| pattern.get(&TRACK_TYPE)))
    }
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::instrument::owner::instrument_label;

    use super::*;
    use crate::constants::spec;
    use crate::testing::sets::read_set;
    use crate::testing::test_names::LEAD;

    const BASS: &str = "bass track";
    const SHARED: &str = "shared tune";
    const BASS_LINE: &str = "bass line";
    const UNUSED: &str = "unused tune";
    const UNUSED_BEAT: &str = "unused beat";
    const DEFAULT: &str = "default track";

    fn listening() -> Document {
        Document::new(read_set("pages/listening.yml"), None)
    }

    /// The track whose instrument Listen plays a pattern through, or None for a new track's.
    fn heard_track(document: &Document, pattern: &str, opened: Option<&str>) -> Option<String> {
        match document.listened_instrument(pattern, opened) {
            ListenInstrument::Held(key) => Some(instrument_label(&key).to_string()),
            ListenInstrument::New(_) => None,
        }
    }

    #[test]
    fn a_pattern_is_heard_through_the_first_track_that_plays_it() {
        let document = listening();
        let heard = |pattern| heard_track(&document, pattern, None);
        assert_eq!(heard(SHARED).as_deref(), Some(LEAD));
        assert_eq!(heard(BASS_LINE).as_deref(), Some(BASS));
    }

    #[test]
    fn a_pattern_opened_from_a_clip_is_heard_through_its_track() {
        let heard = heard_track(&listening(), SHARED, Some(BASS));
        assert_eq!(heard.as_deref(), Some(BASS));
    }

    #[test]
    fn a_pattern_no_track_plays_is_heard_through_a_default_of_its_kind() {
        let document = listening();
        let heard = |pattern| heard_track(&document, pattern, None);
        assert_eq!(heard(UNUSED).as_deref(), Some(DEFAULT));
        assert_eq!(
            document.listened_instrument(UNUSED_BEAT, None),
            ListenInstrument::New(TrackType::Drum)
        );
    }

    #[test]
    fn a_pattern_no_track_plays_is_heard_through_a_new_tracks_sound_without_a_default() {
        let mut document = listening();
        document.change_set(|setlist| {
            if let Some(song) = setlist.song_mut(spec::SONG) {
                song.set(&song::PREVIEW_INSTRUMENT, None).expect("no preview instrument");
            }
        });
        assert_eq!(
            document.listened_instrument(UNUSED, None),
            ListenInstrument::New(TrackType::Normal)
        );
    }
}
