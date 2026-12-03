// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds the instrument that Listen plays a pattern through: the one of a track that plays the pattern, else the one of
//! the song's Default Preview Instrument, else a new track's.

use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument_keys::HoldingTrack;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::file_format::{InstrumentRole, Section, SongSetting};

use crate::document::uses::tracks_naming_in;
use crate::document::Document;

/// The instrument that Listen plays a pattern through.
#[derive(Clone, Debug, PartialEq)]
pub enum ListenedInstrument {
    /// One of the set's, by its key.
    Held(String),
    /// The one that a new track of a role holds.
    New(&'static str),
}

/// The key of the instrument a track of a song plays through.
pub fn instrument_key(setlist: &Setlist, song: &str, track: &str) -> Option<String> {
    let held = setlist.song(song)?;
    match held.instrument_owner(track) {
        Some(owner) => Some(HoldingTrack { song, track: owner }.key()),
        None => held.track(track)?.instrument_name(),
    }
}

impl Document {
    /// The first track, from the left on Arrange, with a clip of the current song that plays a pattern.
    fn first_track_playing(&self, pattern: &str) -> Option<&str> {
        let song = self.song();
        let plays = |track: &str| {
            song.scenes().iter().any(|scene| {
                let tracks = tracks_naming_in(scene, Section::PATTERNS, pattern);
                tracks.iter().any(|found| found == track)
            })
        };
        let mut names = song.shown_tracks().into_iter().map(|(name, _)| name);
        names.find(|name| plays(name)).map(String::as_str)
    }

    /// The track of the Default Preview Instrument field, if it is of a pattern's kind.
    fn default_preview_track(&self, pattern: &str) -> Option<&str> {
        let song = self.song();
        let chosen = song.stored_value(SongSetting::PREVIEW_INSTRUMENT);
        let name = chosen.and_then(Data::as_str)?;
        let is_drum_pattern = self.setlist().pattern(pattern)?.is_drum();
        let track = song.track(name)?;
        (track.is_drum() == is_drum_pattern).then_some(name)
    }

    /// The instrument that Listen plays a pattern through, from an editor opened from a clip of a track or from elsewhere.
    pub fn listened_instrument(
        &self,
        pattern: &str,
        opened_track: Option<&str>,
    ) -> ListenedInstrument {
        let opened = opened_track.filter(|track| self.song().track(track).is_some());
        let track = opened
            .or_else(|| self.first_track_playing(pattern))
            .or_else(|| self.default_preview_track(pattern));
        let key =
            track.and_then(|track| instrument_key(self.setlist(), self.current_song_name(), track));
        if let Some(key) = key {
            return ListenedInstrument::Held(key);
        }
        let held = self.setlist().pattern(pattern);
        ListenedInstrument::New(if held.is_some_and(|held| held.is_drum()) {
            InstrumentRole::PERCUSSION
        } else {
            InstrumentRole::NORMAL
        })
    }
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::instrument_keys::instrument_label;
    use llamatron_names::scenario::LEAD;

    use super::*;
    use crate::testing::sets::read_set;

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
            ListenedInstrument::Held(key) => Some(instrument_label(&key).to_string()),
            ListenedInstrument::New(_) => None,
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
            ListenedInstrument::New(InstrumentRole::PERCUSSION)
        );
    }

    #[test]
    fn a_pattern_no_track_plays_is_heard_through_a_new_tracks_sound_without_a_default() {
        let mut document = listening();
        document.change_set(|setlist| {
            if let Some(song) = setlist.song_mut(llamatron_names::spec::SONG) {
                song.set_written(SongSetting::PREVIEW_INSTRUMENT, None);
            }
        });
        assert_eq!(
            document.listened_instrument(UNUSED, None),
            ListenedInstrument::New(InstrumentRole::NORMAL)
        );
    }
}
