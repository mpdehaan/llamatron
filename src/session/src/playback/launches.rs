// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person starts playing, as every front end starts it: the song from a scene, a clip on its own once or looped
//! to listen to it, each refused where nothing can play and answered with what to say; and the ticks that keep what
//! plays ahead.

use llamatron_strings::{errors, messages, shown};

use crate::document::listened_instrument::instrument_key;
use crate::playback::realtime::player::ClipLaunch;
use crate::playback::realtime::preview::PatternPreview;
use crate::playback::realtime::transport::PlayRefusal;
use crate::prelude::*;
use crate::set_session::SetSession;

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
        let message = named(messages::MSG_PLAYING_FROM, &[(fill::SCENE, scene.as_str().into())]);
        self.play_through(&scene, &message, |session| {
            session.transport.play_scene(&session.document, index)
        })
    }

    /// Play a scene's clip on a track on its own, once, as its scene would.
    pub fn play_clip(&mut self, index: usize, track: &str) -> Result<String, PlayRefusal> {
        let clip = self.clip_on_track(index, track);
        let message = named(messages::MSG_PLAYING_CLIP, &[(fill::CLIP, clip.as_str().into())]);
        let launch = ClipLaunch { scene: index, tracks: vec![track.to_string()], forever: false };
        self.play_through(&clip, &message, |session| {
            session.transport.play_clips(&session.document, launch)
        })
    }

    /// Loop a scene's clip on a track on its own, to listen to it; a front end asks `clip_refusal` first.
    pub fn listen_to_clip(&mut self, index: usize, track: &str) -> Result<String, PlayRefusal> {
        let clip = self.clip_on_track(index, track);
        let words =
            [(fill::NAME, self.clip_name(index, track).into()), (fill::TRACK, track.into())];
        let message = named(messages::MSG_LISTENING, &words);
        let launch = ClipLaunch { scene: index, tracks: vec![track.to_string()], forever: true };
        self.play_through(&clip, &message, |session| {
            session.transport.play_clips(&session.document, launch)
        })
    }

    /// Why a track's clips cannot be listened to, by its instrument, or None where they can.
    pub fn clip_refusal(&self, track: &str) -> Option<String> {
        let document = &self.document;
        let key = instrument_key(document.setlist(), document.current_song_name(), track)?;
        PatternPreview::instrument_refusal(document, &key)
    }

    /// A scene's clip on a track as a message names it, by its name and its track.
    pub fn clip_on_track(&self, index: usize, track: &str) -> String {
        let words =
            [(fill::NAME, self.clip_name(index, track).into()), (fill::TRACK, track.into())];
        named(messages::MSG_CLIP_ON_TRACK, &words)
    }

    /// The name a scene's clip on a track shows; empty where the cell holds none.
    fn clip_name(&self, index: usize, track: &str) -> String {
        let scene = self.document.song().scenes().get(index);
        let clip = scene.and_then(|scene| scene.clip_slot(track));
        clip.map(|clip| clip.display_name()).unwrap_or_default()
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
    use crate::testing::sets::read_set;
    use crate::testing::test_names::LEAD;

    /// A clip whose track's instrument is off cannot be listened to; one whose instrument sounds can.
    #[test]
    fn a_clip_whose_track_is_off_is_refused() {
        let session = SetSession::new(Document::new(read_set("pages/listening.yml"), None));
        let track_that_is_off = "bass track";
        assert!(session.clip_refusal(track_that_is_off).is_some());
        assert!(session.clip_refusal(LEAD).is_none());
    }
}
