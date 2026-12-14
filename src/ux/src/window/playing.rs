// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Playing from the window, through the session's transport and pattern preview as the tracker plays: Play and Listen
//! by where the person is, Stop, Silence, and the ticks between inputs that keep what plays ahead; what the info bar
//! then says, a refusal lit.

use llamatron_session::playback::realtime::transport::PlayRefusal;
use llamatron_strings::named;
use llamatron_strings::text::errors::ERR_PLAYBACK_ENDED;
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::{MSG_LIST_JOIN, MSG_STOPPED};
use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_REFUSAL};

use crate::description::info_bar::UiInfoBarDescription;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::page_address::UiPageAddress;
use crate::window::UiWindow;

/// The first scene, which the song plays from.
const FIRST_SCENE: usize = 0;

impl UiWindow {
    /// Whether anything plays: the song, a clip or the pattern preview.
    pub(crate) fn is_playing(&self) -> bool {
        self.session.transport.is_playing() || self.session.preview.is_playing()
    }

    /// Play by where the person is, as the tracker's Space and Listen do. On Arrange: the song from the scene the
    /// cursor is on; the clip the cursor is on, once on its own, and nothing on an empty cell; anywhere else the song
    /// from its first scene. On a scene's page, the song from that scene; on a clip's page, the clip looped on its own
    /// to listen to it; on a pattern's page, not built yet; on any other page, the song from its first scene.
    pub(crate) fn play(&mut self) {
        let started = match self.page_address().clone() {
            UiPageAddress::Arrange => match self.trail.top().cursor.clone() {
                Some(UiCursorPlace::SceneHeader(scene)) => self.play_from_scene_named(&scene),
                Some(UiCursorPlace::Clip { track, scene }) => self
                    .clip_scene(&scene, &track)
                    .map(|index| self.session.play_clip(index, &track)),
                _ => Some(self.session.play_from_scene(FIRST_SCENE)),
            },
            UiPageAddress::Scene { scene } => self.play_from_scene_named(&scene),
            UiPageAddress::Clip { track, scene } => self.listen_to_clip(&scene, &track),
            address if address.is_pattern() => {
                self.say_not_built(ActionTitle::LISTEN);
                None
            }
            _ => Some(self.session.play_from_scene(FIRST_SCENE)),
        };
        match started {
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
    /// instruments use silenced, as the info bar says.
    pub(crate) fn silence(&mut self) {
        self.session.preview.stop();
        self.session.transport.stop_all();
        let said = self.session.transport.silence_everything(&self.session.document);
        self.say(said);
    }

    /// Keep what plays ahead between inputs, hearing the edits made meanwhile; what the session says of them, and
    /// playback that ended by itself, which only a bug does, go to the info bar.
    pub fn tick(&mut self) {
        if self.session.transport.take_ended() {
            self.show_failure(ERR_PLAYBACK_ENDED.to_string());
        }
        if let Some(said) = self.session.tick() {
            self.say(said);
        }
    }

    /// Say something in the info bar until the next input.
    fn say(&mut self, text: String) {
        self.notice = UiInfoBarDescription { text, is_refusal: false };
    }

    /// The song from a scene of the current song, by its name; nothing where it has no scene of that name.
    fn play_from_scene_named(&mut self, scene: &str) -> Option<Result<String, PlayRefusal>> {
        let index = self.scene_index(scene)?;
        Some(self.session.play_from_scene(index))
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

    /// The place of a scene of the current song, by its name.
    pub(super) fn scene_index(&self, scene: &str) -> Option<usize> {
        let song = self.session.document.song();
        (0..song.scenes().len()).find(|index| song.scene_name(*index) == scene)
    }

    /// The place of a scene, by its name, where it holds a clip on a track.
    fn clip_scene(&self, scene: &str, track: &str) -> Option<usize> {
        let index = self.scene_index(scene)?;
        let held = self.session.document.song().scenes().get(index)?.clip_slot(track);
        held.map(|_| index)
    }
}

/// Why nothing plays, as the info bar says it: the refusal's title, then its lines.
fn refusal_text(refusal: &PlayRefusal) -> String {
    let lines = refusal.lines.join(MSG_LIST_JOIN);
    let words = [(fill::TITLE, refusal.title.as_str().into()), (fill::TEXT, lines.as_str().into())];
    named(MSG_WINDOW_REFUSAL, &words)
}
