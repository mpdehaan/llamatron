// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Playing from the window, through the session's playback as the tracker plays: Play and Listen
//! by where the person is, Stop, Silence, and the ticks between inputs that keep what plays ahead; what the status
//! then says, a refusal lit.

use llamatron_core::editing::refused::Refused;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::instrument::listened_instrument::instrument_key;
use llamatron_playback::launches::Playback;
use llamatron_playback::realtime::player::PlayPlace;
use llamatron_playback::realtime::preview::PatternToHear;
use llamatron_strings::text::errors::ERR_PLAYBACK_ENDED;
use llamatron_strings::text::messages::MSG_STOPPED;

use crate::actions::instrument::is_on_instrument_side;
use crate::description::page::UiPageDescription;
use crate::description::sidebar::UiModeId;
use crate::description::status::UiStatus;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::page_address::UiPageAddress;
use crate::window::targets::UiTargetId;
use crate::window::UiWindow;

/// The first scene, which the song plays from.
const FIRST_SCENE: usize = 0;

impl UiWindow {
    /// Whether anything plays: the song, a clip or the pattern preview.
    pub(crate) fn is_playing(&self) -> bool {
        self.session.playback.is_playing()
    }

    /// Whether the page shown has something of its own to listen to, so that Listen stands in Play's place and Listen
    /// and Stop stand under it: a clip's, a pattern's, a scale's, or a track's on its Instrument side.
    pub(crate) fn is_listened_to(&self) -> bool {
        self.page_address().is_listened_to() || is_on_instrument_side(self)
    }

    /// Play the song by where the person is, as the tracker's Space does, never listening: on Arrange, from the scene
    /// the cursor is on; the clip the cursor is on, once on its own, and nothing on an empty cell; anywhere else on
    /// Arrange, from its first scene. On a scene's page, from that scene; nothing on any other page.
    pub(crate) fn play(&mut self) {
        let started = match self.page_address().clone() {
            UiPageAddress::Arrange => match self.trail.top().cursor.clone() {
                Some(UiCursorPlace::SceneHeader(scene)) => self.play_from_scene_of(scene),
                Some(UiCursorPlace::Clip { track, scene }) => {
                    let index = self.clip_scene(scene, track);
                    let session = &mut self.session;
                    index.map(|index| session.playback.play_clip(&session.document, index, track))
                }
                _ => self.play_scene(FIRST_SCENE),
            },
            UiPageAddress::Scene { scene } => self.play_from_scene_of(scene),
            _ => None,
        };
        self.say_started(started);
    }

    /// Listen to what the page shows, as the tracker's L does: on a clip's page, the clip looped on its own; on a
    /// pattern's page, the pattern looped on its own; on a scale's page, the scale once on the way up; on a track's
    /// Instrument side, its instrument through its preview pattern; nothing on any other page.
    pub(crate) fn listen(&mut self) {
        let started = match self.page_address().clone() {
            UiPageAddress::Clip { track, scene } => self.listen_to_clip(scene, track),
            UiPageAddress::Item { mode: UiModeId::Patterns, name } => {
                let listened = PatternToHear { pattern: name, opened_track: None };
                Some(self.session.playback.listen_to_pattern(&self.session.document, &listened))
            }
            UiPageAddress::Item { mode: UiModeId::Scales, name } => {
                Some(self.session.playback.listen_to_scale(&self.session.document, &name))
            }
            UiPageAddress::Track { track } if is_on_instrument_side(self) => {
                let session = &mut self.session;
                let document = &session.document;
                let song = document.current_song_name();
                let instrument = instrument_key(document.setlist(), song, track);
                instrument.map(|key| session.playback.listen_to_instrument(document, &key))
            }
            _ => None,
        };
        self.say_started(started);
    }

    /// What starting to play says in the info bar, a refusal lit.
    pub(crate) fn say_started(&mut self, started: Option<Result<String, Refused>>) {
        match started {
            Some(Ok(said)) if said.is_empty() => {}
            Some(Ok(said)) => self.say(said),
            Some(Err(refusal)) => self.show_refusal(refusal),
            None => {}
        }
    }

    /// Stop everything playing: the song, a clip and the pattern preview.
    pub(crate) fn stop(&mut self) {
        self.session.playback.stop();
        self.say(MSG_STOPPED.to_string());
    }

    /// The emergency stop: everything stopped, even where no channel needs silencing, and every channel the
    /// instruments use silenced, as the status says.
    pub(crate) fn silence(&mut self) {
        let said = self.session.playback.silence(&self.session.document);
        self.say(said);
    }

    /// Keep what plays ahead between inputs, hearing the edits made meanwhile; what the session says of them, and
    /// playback that ended by itself, which only a bug does, go to the status.
    pub fn tick(&mut self) {
        if self.session.playback.take_ended() {
            self.show_refusal(Refused::said(ERR_PLAYBACK_ENDED.to_string()));
        }
        if let Some(said) = self.session.playback.tick(&self.session.document) {
            self.say(said);
        }
    }

    /// Say something in the status until the next input.
    fn say(&mut self, text: String) {
        self.notice = UiStatus::new(text);
    }

    /// The song from a scene of the current song, by its id; nothing where it has no such scene.
    fn play_from_scene_of(&mut self, scene: SceneId) -> Option<Result<String, Refused>> {
        let index = self.scene_index(scene)?;
        self.play_scene(index)
    }

    /// The song from a scene of the current song, by its place, saying nothing of a scene started at once: the top
    /// bar's strip shows no "playing from" (the user, 2026-12-15); a scene waiting for the next bar says so.
    fn play_scene(&mut self, index: usize) -> Option<Result<String, Refused>> {
        let started = self.session.playback.play_from_scene(&self.session.document, index);
        let at_once = Playback::playing_from(index);
        Some(started.map(|said| if said == at_once { String::new() } else { said }))
    }

    /// A scene's clip on a track looped on its own, to listen to it; refused where its instrument cannot sound.
    fn listen_to_clip(
        &mut self,
        scene: SceneId,
        track: TrackId,
    ) -> Option<Result<String, Refused>> {
        let index = self.clip_scene(scene, track)?;
        if let Some(refusal) = Playback::clip_refusal(&self.session.document, track) {
            self.show_refusal(refusal);
            return None;
        }
        Some(self.session.playback.listen_to_clip(&self.session.document, index, track))
    }

    /// The place of a scene of the current song, by its id.
    pub(super) fn scene_index(&self, scene: SceneId) -> Option<usize> {
        self.session.document.song().scene_index(scene)
    }

    /// A click on one of Arrange's play buttons: where its scene or clip plays or waits to start, the button is its
    /// stop, and it stops;
    /// else the cursor goes to its scene or clip, which plays as Space plays it there.
    pub(crate) fn press_play_button(&mut self, place: UiCursorPlace) {
        let transport = self.session.playback.transport();
        let starting = transport.queued_to_start();
        let is_playing = match place {
            UiCursorPlace::SceneHeader(scene) => self.scene_index(scene).is_some_and(|index| {
                transport.playing_scenes().contains(&index)
                    || starting.contains(&PlayPlace::scene(index))
            }),
            UiCursorPlace::Clip { track, scene } => {
                self.clip_scene(scene, track).is_some_and(|index| {
                    transport.is_clip_playing(index, track)
                        || starting.contains(&PlayPlace::clip(index, track))
                })
            }
            _ => false,
        };
        if is_playing {
            self.stop();
        } else {
            self.trail.top_mut().cursor = Some(place);
            self.play();
        }
    }

    /// The scene or clip whose play button a target is, on Arrange.
    pub(crate) fn play_button_place(&self, target: UiTargetId) -> Option<UiCursorPlace> {
        let UiPageDescription::Arrange(arrange) = &*self.describe_page() else {
            return None;
        };
        arrange.scenes.iter().find_map(|row| {
            let scene = row.header.id;
            if row.header.play == target {
                return Some(UiCursorPlace::SceneHeader(scene));
            }
            let clip = arrange
                .tracks()
                .zip(&row.cells)
                .find(|(_, cell)| cell.clip.as_ref().is_some_and(|clip| clip.play == target));
            clip.map(|(track, _)| UiCursorPlace::Clip { track: track.id, scene })
        })
    }

    /// The place of a scene, by its id, where it holds a clip on a track.
    fn clip_scene(&self, scene: SceneId, track: TrackId) -> Option<usize> {
        let index = self.scene_index(scene)?;
        let held = self.session.document.song().scenes().get(index)?.clip_slot(track);
        held.map(|_| index)
    }
}
