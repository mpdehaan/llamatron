// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Plays a clip, or the song from a scene, from Arrange.

use llamatron_names::fill;
use llamatron_strings::{errors, messages, named, shown};

use super::ArrangePage;
use crate::dialogs::MessageDialog;
use crate::page_core::app::App;
use crate::pages::listening::stop_every_preview;
use crate::playback::realtime::player::ClipLaunch;

pub(super) fn play_from_scene(app: &mut App, index: usize) {
    let scene = shown::scene_by_number(index + 1);
    let message = named(
        messages::MSG_PLAYING_FROM,
        &[(fill::SCENE, scene.as_str().into())],
    );
    play_through(app, &scene, &message, |app| {
        app.transport.play_scene(&app.document, index)
    });
}

/// `play` returns whether the playback waits for the next bar.
pub fn play_through(
    app: &mut App,
    what: &str,
    message: &str,
    play: impl FnOnce(&mut App) -> Result<bool, String>,
) {
    if let Some(refusal) = app.transport.refusal(app) {
        app.show_dialog(Box::new(MessageDialog::new(&refusal.title, refusal.lines)));
        return;
    }
    stop_every_preview(app);
    match play(app) {
        Ok(true) => app.say(&named(
            messages::MSG_STARTS_AT_NEXT_BAR,
            &[(fill::WHAT, what.into())],
        )),
        Ok(false) => app.say(message),
        Err(problem) => app.show_dialog(Box::new(MessageDialog::new(
            errors::ERR_CANT_PLAY_TITLE,
            vec![problem],
        ))),
    }
}

/// Loops the song: it plays from its first scene, and again each time it ends, until Space plays as usual.
pub(super) fn loop_song(app: &mut App) {
    let message = named(
        messages::MSG_LOOPING,
        &[(fill::WHAT, messages::MSG_SONG_LOOP_WHAT.into())],
    );
    play_through(app, messages::MSG_SONG_LOOP_WHAT, &message, |app| {
        app.transport.loop_song(&app.document)
    });
}

/// Loops clips of a scene on their own, again and again, after stopping whatever plays, so that one thing loops at a
/// time; Space then plays as usual.
fn loop_clips(app: &mut App, launch: ClipLaunch, what: &str) {
    let message = named(messages::MSG_LOOPING, &[(fill::WHAT, what.into())]);
    if app.transport.is_playing() {
        app.transport.stop_all();
    }
    play_through(app, what, &message, |app| {
        app.transport.play_clips(&app.document, launch)
    });
}

impl ArrangePage {
    /// The clip under the cursor as a message names it, with its track.
    fn clip_under_cursor(&self, app: &App) -> Option<(String, String)> {
        let track = self.cursor_track(app)?;
        let name = Self::clip(app, self.scene_index(), &track)
            .map(|clip| clip.display_name())
            .unwrap_or_default();
        let clip = named(
            messages::MSG_CLIP_ON_TRACK,
            &[
                (fill::NAME, name.as_str().into()),
                (fill::TRACK, track.as_str().into()),
            ],
        );
        Some((track, clip))
    }

    /// Loops the clip under the cursor on its own until Space plays as usual.
    pub(super) fn loop_clip(&self, app: &mut App) {
        let Some((track, clip)) = self.clip_under_cursor(app) else {
            return;
        };
        let launch = ClipLaunch {
            scene: self.scene_index(),
            tracks: vec![track],
            forever: true,
        };
        loop_clips(app, launch, &clip);
    }

    /// Loops the clips of the scene under the cursor, each on its track, until Space plays as usual.
    pub(super) fn loop_scene(&self, app: &mut App) {
        let index = self.scene_index();
        let tracks: Vec<String> = app
            .document
            .song()
            .track_names()
            .into_iter()
            .filter(|track| Self::clip(app, index, track).is_some())
            .map(str::to_string)
            .collect();
        let launch = ClipLaunch {
            scene: index,
            tracks,
            forever: true,
        };
        loop_clips(app, launch, &shown::scene_by_number(index + 1));
    }

    pub(super) fn play_clip(&self, app: &mut App) {
        let index = self.scene_index();
        let Some((track, clip)) = self.clip_under_cursor(app) else {
            return;
        };
        let message = named(
            messages::MSG_PLAYING_CLIP,
            &[(fill::CLIP, clip.as_str().into())],
        );
        let forever = false;
        play_through(app, &clip, &message, |app| {
            let launch = ClipLaunch {
                scene: index,
                tracks: vec![track.clone()],
                forever,
            };
            app.transport.play_clips(&app.document, launch)
        });
    }

    pub(super) fn stop_clip(&self, app: &mut App) {
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        app.transport.stop_clip(&track);
        app.say(&named(
            messages::MSG_STOPPED_TRACK,
            &[(fill::TRACK, track.as_str().into())],
        ));
    }
}
