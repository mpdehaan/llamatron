// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Playing from the window, through the session's transport and pattern preview as the tracker plays: Play and Listen
//! by where the person is, Stop, Silence, and the ticks between inputs that keep what plays ahead; what the status
//! then says, a refusal lit.

use llamatron_model::objects::instrument::listened_instrument::instrument_key;
use llamatron_session::playback::launches::ListenRefusal;
use llamatron_session::playback::realtime::player::PlayPlace;
use llamatron_session::playback::realtime::preview::PatternToHear;
use llamatron_session::playback::realtime::transport::PlayRefusal;
use llamatron_session::set_session::SetSession;
use llamatron_strings::named;
use llamatron_strings::text::errors::{ERR_CANT_PLAY_TITLE, ERR_PLAYBACK_ENDED};
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::{MSG_LIST_JOIN, MSG_STOPPED};
use llamatron_strings::text::window::MSG_WINDOW_REFUSAL;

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
        self.session.transport.is_playing() || self.session.preview.is_playing()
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
                Some(UiCursorPlace::SceneHeader(scene)) => self.play_from_scene_named(&scene),
                Some(UiCursorPlace::Clip { track, scene }) => self
                    .clip_scene(&scene, &track)
                    .map(|index| self.session.play_clip(index, &track)),
                _ => self.play_scene(FIRST_SCENE),
            },
            UiPageAddress::Scene { scene } => self.play_from_scene_named(&scene),
            _ => None,
        };
        self.say_started(started);
    }

    /// Listen to what the page shows, as the tracker's L does: on a clip's page, the clip looped on its own; on a
    /// pattern's page, the pattern looped on its own; on a scale's page, the scale once on the way up; on a track's
    /// Instrument side, its instrument through its preview pattern; nothing on any other page.
    pub(crate) fn listen(&mut self) {
        let started = match self.page_address().clone() {
            UiPageAddress::Clip { track, scene } => self.listen_to_clip(&scene, &track),
            UiPageAddress::Item { mode: UiModeId::Patterns, name } => {
                let listened = PatternToHear { pattern: name, opened_track: None };
                let started = self.session.listen_to_pattern(&listened);
                self.listened(started)
            }
            UiPageAddress::Item { mode: UiModeId::Scales, name } => {
                let started = self.session.listen_to_scale(&name);
                self.listened(started)
            }
            UiPageAddress::Track { track } if is_on_instrument_side(self) => {
                let document = &self.session.document;
                let song = document.current_song_name();
                let instrument = instrument_key(document.setlist(), song, &track);
                let started = instrument.map(|key| self.session.listen_to_instrument(&key));
                started.and_then(|started| self.listened(started))
            }
            _ => None,
        };
        self.say_started(started);
    }

    /// What starting to play says in the info bar, a refusal lit.
    pub(crate) fn say_started(&mut self, started: Option<Result<String, PlayRefusal>>) {
        match started {
            Some(Ok(said)) if said.is_empty() => {}
            Some(Ok(said)) => self.say(said),
            Some(Err(refusal)) => self.show_failure(refusal_text(&refusal)),
            None => {}
        }
    }

    /// Stop everything playing: the song, a clip and the pattern preview.
    pub(crate) fn stop(&mut self) {
        self.session.preview.stop();
        self.session.transport.stop_all();
        self.say(MSG_STOPPED.to_string());
    }

    /// The emergency stop: everything stopped, even where no channel needs silencing, and every channel the
    /// instruments use silenced, as the status says.
    pub(crate) fn silence(&mut self) {
        self.session.preview.stop();
        self.session.transport.stop_all();
        let said = self.session.transport.silence_everything(&self.session.document);
        self.say(said);
    }

    /// Keep what plays ahead between inputs, hearing the edits made meanwhile; what the session says of them, and
    /// playback that ended by itself, which only a bug does, go to the status.
    pub fn tick(&mut self) {
        if self.session.transport.take_ended() {
            self.show_failure(ERR_PLAYBACK_ENDED.to_string());
        }
        if let Some(said) = self.session.tick() {
            self.say(said);
        }
    }

    /// Say something in the status until the next input.
    fn say(&mut self, text: String) {
        self.notice = UiStatus::new(text);
    }

    /// The song from a scene of the current song, by its name; nothing where it has no scene of that name.
    fn play_from_scene_named(&mut self, scene: &str) -> Option<Result<String, PlayRefusal>> {
        let index = self.scene_index(scene)?;
        self.play_scene(index)
    }

    /// The song from a scene of the current song, by its place, saying nothing of a scene started at once: the top
    /// bar's strip shows no "playing from" (the user, 2026-12-15); a scene waiting for the next bar says so.
    fn play_scene(&mut self, index: usize) -> Option<Result<String, PlayRefusal>> {
        let started = self.session.play_from_scene(index);
        let at_once = SetSession::playing_from(index);
        Some(started.map(|said| if said == at_once { String::new() } else { said }))
    }

    /// A scene's clip on a track looped on its own, to listen to it; refused where its instrument cannot sound.
    fn listen_to_clip(&mut self, scene: &str, track: &str) -> Option<Result<String, PlayRefusal>> {
        let index = self.clip_scene(scene, track)?;
        if let Some(refusal) = self.session.clip_refusal(track) {
            self.show_failure(refusal);
            return None;
        }
        Some(self.session.listen_to_clip(index, track))
    }

    /// A Listen of a pattern or an instrument as Play answers it: refused before it began, lit in the status at once;
    /// failing to play, as a refusal to play.
    pub(crate) fn listened(
        &mut self,
        started: Result<String, ListenRefusal>,
    ) -> Option<Result<String, PlayRefusal>> {
        match started {
            Ok(said) => Some(Ok(said)),
            Err(ListenRefusal::Refused(refusal)) => {
                self.show_failure(refusal);
                None
            }
            Err(ListenRefusal::CannotPlay(problem)) => Some(Err(PlayRefusal {
                title: ERR_CANT_PLAY_TITLE.to_string(),
                lines: vec![problem],
            })),
        }
    }

    /// The place of a scene of the current song, by its name.
    pub(super) fn scene_index(&self, scene: &str) -> Option<usize> {
        let song = self.session.document.song();
        (0..song.scenes().len()).find(|index| song.scene_name(*index) == scene)
    }

    /// The place of a scene, by its name, where it holds a clip on a track.
    /// A click on one of Arrange's play buttons: where its scene or clip plays or waits to start, the button is its
    /// stop, and it stops;
    /// else the cursor goes to its scene or clip, which plays as Space plays it there.
    pub(crate) fn press_play_button(&mut self, place: UiCursorPlace) {
        let transport = &self.session.transport;
        let starting = transport.queued_to_start();
        let is_playing = match &place {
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
        let tracks: Vec<String> = arrange.tracks().map(|track| track.name.clone()).collect();
        arrange.scenes.iter().find_map(|row| {
            let scene = row.header.name.clone();
            if row.header.play == target {
                return Some(UiCursorPlace::SceneHeader(scene));
            }
            let clip = tracks
                .iter()
                .zip(&row.cells)
                .find(|(_, cell)| cell.clip.as_ref().is_some_and(|clip| clip.play == target));
            clip.map(|(track, _)| UiCursorPlace::Clip {
                track: track.clone(),
                scene: scene.clone(),
            })
        })
    }

    fn clip_scene(&self, scene: &str, track: &str) -> Option<usize> {
        let index = self.scene_index(scene)?;
        let held = self.session.document.song().scenes().get(index)?.clip_slot(track);
        held.map(|_| index)
    }
}

/// Why nothing plays, as the status says it: the refusal's title, then its lines.
fn refusal_text(refusal: &PlayRefusal) -> String {
    let lines = refusal.lines.join(MSG_LIST_JOIN);
    let words = [(fill::TITLE, refusal.title.as_str().into()), (fill::TEXT, lines.as_str().into())];
    named(MSG_WINDOW_REFUSAL, &words)
}
