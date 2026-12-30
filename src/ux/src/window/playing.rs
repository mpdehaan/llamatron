// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Playing from the window, through the session: Arrange's play buttons, and the ticks between inputs that keep what
//! plays ahead and carry the launch on, and a recording's cue.

use std::time::Instant;

use llamatron_core::editing::refused::Refused;
use llamatron_model::objects::ids::SceneId;
use llamatron_playback::realtime::transport::PlaybackEnd;
use llamatron_session::error::SessionError;
use llamatron_session::launch::{LaunchOptions, LaunchStep};
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::text::errors::{ERR_OUTPUT_LOST, ERR_OUTPUT_LOST_TITLE, ERR_PLAYBACK_ENDED};
use llamatron_strings::text::midi_devices::ERR_INPUT_TITLE;

use crate::description::page::UiPageDescription;
use crate::lights::{UiLightState, UiPlayingNow};
use crate::window::engine_request::UiEngineRequest;
use crate::window::targets::UiTargetId;
use crate::window::UiWindow;

impl UiWindow {
    /// Whether anything plays: the song, a clip or the pattern preview, for a test of what it hears.
    #[cfg(test)]
    pub(crate) fn is_playing(&self) -> bool {
        self.session.playback.is_playing()
    }

    /// Plan what plays ahead between inputs, hearing the edits made meanwhile, follow an export under way, and continue
    /// the launch; what the session says of them, and playback a bug ended, go to the status, and a sound output that
    /// went away, and an audio input that is not heard, to a dialog. What the engine is asked for: quitting, where the
    /// launch has ended.
    pub fn tick(&mut self) -> Vec<UiEngineRequest> {
        self.forget_context();
        self.session.open_chosen_keyboard();
        if let Some(end) = self.session.playback.take_ended() {
            self.session.show_refusal(match end {
                PlaybackEnd::SenderStopped => Refused::said(ERR_PLAYBACK_ENDED.to_string()),
                PlaybackEnd::OutputLost => {
                    Refused::shown(ERR_OUTPUT_LOST_TITLE, vec![ERR_OUTPUT_LOST.to_string()])
                }
            });
        }
        // It waits for a dialog that is open to close, which it would close with what is filled in.
        if !self.has_subwindow() {
            if let Some(text) = self.session.playback.take_input_problem() {
                self.session.show_refusal(Refused::shown(ERR_INPUT_TITLE, vec![text]));
            }
        }
        if let Some(said) = self.session.tick_playback() {
            self.session.tell(said);
        }
        if let Some(ended) = self.session.tick_export() {
            self.tell_saved(ended.into_status());
        }
        if self.session.tick_launch(Instant::now()) == LaunchStep::Quit {
            self.asked.push(UiEngineRequest::Quit);
        }
        self.take_asked()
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

    /// A click on one of Arrange's play buttons: where its light shows its song, scene or clip playing or waiting to
    /// start, the button is its stop, and it stops; else the cursor goes to its place, which plays as Space plays it
    /// there.
    pub(crate) fn press_play_button(&mut self, place: Focus) {
        if self.play_light(&place).is_some_and(|state| state != UiLightState::Stopped) {
            self.session.stop();
        } else {
            self.session.navigation.trail_mut().top_mut().cursor = Some(place);
            let started = self.session.play();
            self.session.say_started(started);
        }
    }

    /// What the light of the song's, a scene's or a clip's play button shows; none for any other place.
    fn play_light(&self, place: &Focus) -> Option<UiLightState> {
        let playing = UiPlayingNow::of(&self.session);
        match *place {
            Focus::Corner => Some(playing.song_state()),
            Focus::SceneHeader(scene) => Some(playing.scene_state(self.scene_index(scene)?)),
            Focus::Clip { track, scene } => {
                let index = self.session.document.song().clip_scene(scene, track)?;
                Some(playing.clip_state(index, track))
            }
            _ => None,
        }
    }

    /// What a target is the play button of, on Arrange: the song, by its square, a scene or a clip.
    pub(crate) fn play_button_place(&self, target: UiTargetId) -> Option<Focus> {
        let UiPageDescription::Arrange(arrange) = &*self.describe_page() else {
            return None;
        };
        if arrange.corner.play == target {
            return Some(Focus::Corner);
        }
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
