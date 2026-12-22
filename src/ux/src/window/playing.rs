// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Playing from the window, through the session: Arrange's play buttons, and the ticks between inputs that keep what
//! plays ahead and carry the launch on, and a recording's cue.

use std::time::Instant;

use llamatron_core::editing::refused::Refused;
use llamatron_model::objects::ids::SceneId;
use llamatron_playback::realtime::player::PlayPlace;
use llamatron_session::error::SessionError;
use llamatron_session::launch::{LaunchOptions, LaunchStep};
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::text::errors::ERR_PLAYBACK_ENDED;

use crate::description::page::UiPageDescription;
use crate::window::engine_request::UiEngineRequest;
use crate::window::targets::UiTargetId;
use crate::window::UiWindow;

impl UiWindow {
    /// Whether anything plays: the song, a clip or the pattern preview, for a test of what it hears.
    #[cfg(test)]
    pub(crate) fn is_playing(&self) -> bool {
        self.session.playback.is_playing()
    }

    /// Keep what plays ahead between inputs, hearing the edits made meanwhile, and carry the launch on; what the session
    /// says of them, and playback that ended by itself, which only a bug does, go to the status. What the engine is
    /// asked for: quitting, where the launch has ended.
    pub fn tick(&mut self) -> Vec<UiEngineRequest> {
        self.forget_context();
        self.session.open_chosen_keyboard();
        if self.session.playback.take_ended() {
            self.session.show_refusal(Refused::said(ERR_PLAYBACK_ENDED.to_string()));
        }
        if let Some(said) = self.session.playback.tick(&self.session.document) {
            self.session.tell(said);
        }
        match self.session.tick_launch(Instant::now()) {
            LaunchStep::GoOn => Vec::new(),
            LaunchStep::Quit => vec![UiEngineRequest::Quit],
        }
    }

    /// Begin the launch the command line asks for, a recording opening without the boot, so that its take opens on
    /// the window; refused where the session refuses the launch.
    pub(crate) fn begin_launch(&mut self, launch: LaunchOptions) -> Result<(), SessionError> {
        if let Some(boot) = self.boot.as_mut() {
            boot.is_played = !launch.for_recording;
        }
        self.session.begin_launch(launch, Instant::now())
    }

    /// Whether the launch is a recording waiting for its cue.
    pub fn is_launch_waiting_for_cue(&self) -> bool {
        self.session.is_launch_waiting_for_cue()
    }

    /// The recording's cue, given as its recorder starts: its lead-in begins now.
    pub fn cue_launch(&mut self) {
        self.forget_context();
        self.session.cue_launch(Instant::now());
    }

    /// The place of a scene of the current song, by its id.
    pub(super) fn scene_index(&self, scene: SceneId) -> Option<usize> {
        self.session.document.song().scene_index(scene)
    }

    /// A click on one of Arrange's play buttons: where its scene or clip plays or waits to start, the button is its
    /// stop, and it stops;
    /// else the cursor goes to its scene or clip, which plays as Space plays it there.
    pub(crate) fn press_play_button(&mut self, place: Focus) {
        let transport = self.session.playback.transport();
        let starting = transport.queued_to_start();
        let is_playing = match place {
            Focus::SceneHeader(scene) => self.scene_index(scene).is_some_and(|index| {
                transport.playing_scenes().contains(&index)
                    || starting.contains(&PlayPlace::scene(index))
            }),
            Focus::Clip { track, scene } => {
                self.session.document.song().clip_scene(scene, track).is_some_and(|index| {
                    transport.is_clip_playing(index, track)
                        || starting.contains(&PlayPlace::clip(index, track))
                })
            }
            _ => false,
        };
        if is_playing {
            self.session.stop();
        } else {
            self.session.navigation.trail_mut().top_mut().cursor = Some(place);
            let started = self.session.play();
            self.session.say_started(started);
        }
    }

    /// The scene or clip whose play button a target is, on Arrange.
    pub(crate) fn play_button_place(&self, target: UiTargetId) -> Option<Focus> {
        let UiPageDescription::Arrange(arrange) = &*self.describe_page() else {
            return None;
        };
        arrange.scenes.iter().find_map(|row| {
            let scene = row.header.id;
            if row.header.play == target {
                return Some(Focus::SceneHeader(scene));
            }
            let clip = arrange
                .tracks()
                .zip(&row.cells)
                .find(|(_, cell)| cell.clip.as_ref().is_some_and(|clip| clip.play == target));
            clip.map(|(track, _)| Focus::Clip { track: track.id, scene })
        })
    }
}
