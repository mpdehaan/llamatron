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
    if let Some(refusal) = app.transport.refusal(app, None) {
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

impl ArrangePage {
    pub(super) fn play_clip(&self, app: &mut App) {
        let index = self.scene_index();
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        let name = Self::clip(app, index, &track)
            .map(|clip| clip.display_name())
            .unwrap_or_default();
        let clip = named(
            messages::MSG_CLIP_ON_TRACK,
            &[
                (fill::NAME, name.as_str().into()),
                (fill::TRACK, track.as_str().into()),
            ],
        );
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
            app.transport.play_clips(&app.document, launch, &[])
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
