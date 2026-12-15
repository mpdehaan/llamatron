// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person starts playing, as every front end starts it: the song from a scene, a clip on its own once or looped
//! to listen to it, a pattern or an instrument listened to on its own, each refused where nothing can play and answered
//! with what to say; and the ticks that keep what plays ahead.

use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::listened_instrument::{
    instrument_key, scale_instrument, ListenInstrument,
};
use llamatron_model::objects::instrument::owner::instrument_label;
use llamatron_model::objects::instrument::previews::preview_instrument;
use llamatron_model::objects::pattern::notes::note_span;
use llamatron_strings::{errors, messages, shown};

use crate::playback::realtime::player::ClipLaunch;
use crate::playback::realtime::preview::{PatternPreview, PatternToHear};
use crate::playback::realtime::transport::PlayRefusal;
use crate::prelude::*;
use crate::set_session::SetSession;

/// Why a Listen did not start: refused before it began, as a status line tells, or failing to play, as a dialog tells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListenRefusal {
    Refused(String),
    CannotPlay(String),
}

impl SetSession {
    /// Start something playing: refused where nothing can play or it does not start; else every preview stopped and
    /// `play` run, which says whether it waits for the next bar, answered with what to say: that `what` starts at the
    /// next bar, or `message`.
    pub fn play_through(
        &mut self,
        what: &str,
        message: &str,
        play: impl FnOnce(&mut SetSession) -> Result<bool, String>,
    ) -> Result<String, PlayRefusal> {
        if let Some(refusal) = self.transport.refusal(&self.document) {
            return Err(refusal);
        }
        self.stop_every_preview();
        match play(self) {
            Ok(true) => Ok(named(messages::MSG_STARTS_AT_NEXT_BAR, &[(fill::WHAT, what.into())])),
            Ok(false) => Ok(message.to_string()),
            Err(problem) => Err(PlayRefusal {
                title: errors::ERR_CANT_PLAY_TITLE.to_string(),
                lines: vec![problem],
            }),
        }
    }

    /// Play the current song from a scene, by its place.
    pub fn play_from_scene(&mut self, index: usize) -> Result<String, PlayRefusal> {
        let scene = shown::scene_by_number(index + 1);
        self.play_through(&scene, &SetSession::playing_from(index), |session| {
            session.transport.play_scene(&session.document, index)
        })
    }

    /// What playing from a scene, by its place, says once it starts at once.
    pub fn playing_from(index: usize) -> String {
        let scene = shown::scene_by_number(index + 1);
        named(messages::MSG_PLAYING_FROM, &[(fill::SCENE, scene.as_str().into())])
    }

    /// Play a scene's clip on a track on its own, once, as its scene would.
    pub fn play_clip(&mut self, index: usize, track: TrackId) -> Result<String, PlayRefusal> {
        let clip = self.clip_on_track(index, track);
        let message = named(messages::MSG_PLAYING_CLIP, &[(fill::CLIP, clip.as_str().into())]);
        let launch = ClipLaunch { scene: index, tracks: vec![track], forever: false };
        self.play_through(&clip, &message, |session| {
            session.transport.play_clips(&session.document, launch)
        })
    }

    /// Loop a scene's clip on a track on its own, to listen to it; a front end asks `clip_refusal` first.
    pub fn listen_to_clip(&mut self, index: usize, track: TrackId) -> Result<String, PlayRefusal> {
        let clip = self.clip_on_track(index, track);
        let words = [
            (fill::NAME, self.clip_name(index, track).into()),
            (fill::TRACK, self.document.song().track_name(track).into()),
        ];
        let message = named(messages::MSG_LISTENING, &words);
        let launch = ClipLaunch { scene: index, tracks: vec![track], forever: true };
        self.play_through(&clip, &message, |session| {
            session.transport.play_clips(&session.document, launch)
        })
    }

    /// Why a track's clips cannot be listened to, by its instrument, or None where they can.
    pub fn clip_refusal(&self, track: TrackId) -> Option<String> {
        let document = &self.document;
        let key = instrument_key(document.setlist(), document.current_song_name(), track)?;
        PatternPreview::instrument_refusal(document, &key)
    }

    /// A scene's clip on a track as a message names it, by its name and its track.
    pub fn clip_on_track(&self, index: usize, track: TrackId) -> String {
        let name = self.document.song().track_name(track);
        let words = [(fill::NAME, self.clip_name(index, track).into()), (fill::TRACK, name.into())];
        named(messages::MSG_CLIP_ON_TRACK, &words)
    }

    /// The name a scene's clip on a track shows; empty where the cell holds none.
    fn clip_name(&self, index: usize, track: TrackId) -> String {
        let scene = self.document.song().scenes().get(index);
        let clip = scene.and_then(|scene| scene.clip_slot(track));
        clip.map(|clip| clip.display_name()).unwrap_or_default()
    }

    /// Listen to a pattern on its own, again and again, as every front end's Listen does: an instrument's preview pattern
    /// through its instrument, any other through the instrument it is heard on; answered with what to say.
    pub fn listen_to_pattern(&mut self, listened: &PatternToHear) -> Result<String, ListenRefusal> {
        let pattern = listened.pattern.as_str();
        if let Some(instrument) = preview_instrument(pattern) {
            return self.listen_to_instrument(instrument);
        }
        if let Some(refusal) = PatternPreview::refusal(&self.document, listened) {
            return Err(ListenRefusal::Refused(refusal));
        }
        self.preview.play_pattern(&self.document, listened).map_err(ListenRefusal::CannotPlay)?;
        Ok(match self.preview.scale() {
            None => named(messages::MSG_LISTENING_TO_PATTERN, &[(fill::NAME, pattern.into())]),
            Some(scale) => named(
                messages::MSG_LISTENING_IN_SCALE,
                &[(fill::NAME, pattern.into()), (fill::SCALE, scale.into())],
            ),
        })
    }

    /// Hear one voice of a kit pattern's instrument at a velocity, as the pattern's Listen would play it; refused where
    /// the pattern cannot be heard.
    pub fn hear_voice(
        &mut self,
        listened: &PatternToHear,
        voice: (i64, i64),
    ) -> Result<(), ListenRefusal> {
        if let Some(refusal) = PatternPreview::refusal(&self.document, listened) {
            return Err(ListenRefusal::Refused(refusal));
        }
        self.preview.play_voice(&self.document, listened, voice).map_err(ListenRefusal::CannotPlay)
    }

    /// Hear one note of a melodic pattern once, by the step it starts on, as the pattern's Listen would play it; refused
    /// where the pattern cannot be heard.
    pub fn hear_note(
        &mut self,
        listened: &PatternToHear,
        start: usize,
    ) -> Result<(), ListenRefusal> {
        if let Some(refusal) = PatternPreview::refusal(&self.document, listened) {
            return Err(ListenRefusal::Refused(refusal));
        }
        let setlist = self.document.setlist();
        let span = setlist
            .pattern(&listened.pattern)
            .map_or(1, |pattern| note_span(pattern, start, setlist.pattern_step_size(pattern)));
        let steps: Vec<usize> = (start..start + span).collect();
        self.preview.play_note(&self.document, listened, &steps).map_err(ListenRefusal::CannotPlay)
    }

    /// Listen to a scale once, a note a beat on the way up from its root to the octave above, through the Default
    /// Preview Instrument (1485 B); answered with what to say, in the words a pattern's Listen says.
    pub fn listen_to_scale(&mut self, scale: &str) -> Result<String, ListenRefusal> {
        let instrument = scale_instrument(self.document.scope());
        if let ListenInstrument::Held(key) = &instrument {
            if let Some(refusal) = PatternPreview::instrument_refusal(&self.document, key) {
                return Err(ListenRefusal::Refused(refusal));
            }
        }
        let played = self.preview.play_scale(&self.document, scale, &instrument);
        played.map_err(ListenRefusal::CannotPlay)?;
        Ok(named(messages::MSG_LISTENING_TO_PATTERN, &[(fill::NAME, scale.into())]))
    }

    /// Listen to an instrument through its preview pattern, again and again; answered with what to say.
    pub fn listen_to_instrument(&mut self, instrument: &str) -> Result<String, ListenRefusal> {
        if let Some(refusal) = PatternPreview::instrument_refusal(&self.document, instrument) {
            return Err(ListenRefusal::Refused(refusal));
        }
        let played = self.preview.play_instrument(&self.document, instrument);
        played.map_err(ListenRefusal::CannotPlay)?;
        let name = instrument_label(self.document.setlist(), instrument);
        Ok(named(messages::MSG_LISTENING_TO_INSTRUMENT, &[(fill::NAME, name.into())]))
    }

    /// Stop every preview, leaving a song that plays from Arrange alone.
    pub fn stop_every_preview(&mut self) {
        if self.preview.playing().is_some() {
            self.preview.stop();
        }
        if self.transport.is_previewing() {
            self.transport.stop_all();
        }
    }

    /// Keep what plays and what the preview plays ahead, hearing the edits made meanwhile; what to say of an edit that
    /// cannot be heard, if anything.
    pub fn tick(&mut self) -> Option<String> {
        let song_message = self.transport.tick(&self.document);
        let preview_message = self.preview.tick(&self.document);
        song_message.or(preview_message)
    }
}

#[cfg(test)]
mod tests {
    use crate::document::Document;
    use crate::set_session::SetSession;
    use crate::testing::found::track_named;
    use crate::testing::sets::read_set;
    use crate::testing::test_names::LEAD;

    /// A clip whose track's instrument is off cannot be listened to; one whose instrument sounds can.
    #[test]
    fn a_clip_whose_track_is_off_is_refused() {
        let session = SetSession::new(Document::new(read_set("pages/listening.yml"), None));
        let song = session.document.song();
        let track_that_is_off = track_named(song, "bass track").expect("the bass track");
        let lead = track_named(song, LEAD).expect("the lead");
        assert!(session.clip_refusal(track_that_is_off).is_some());
        assert!(session.clip_refusal(lead).is_none());
    }
}
