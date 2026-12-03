// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Plays a pattern, an instrument or a clip on its own, to listen to it.

use llamatron_model::objects::instrument_keys::instrument_label;
use llamatron_model::objects::instrument_previews::preview_instrument;
use llamatron_names::fill;
use llamatron_strings::{errors, labels, legends, messages, named};

use crate::dialogs::MessageDialog;
use crate::document::listened_instrument::instrument_key;
use crate::fields::field::{ButtonFace, Field};
use crate::page_core::app::App;
use crate::pages::arrange::arrange_page::play_through;
use crate::playback::realtime::player::ClipLaunch;
use crate::playback::realtime::preview::{ListenedPattern, PatternPreview};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListenKey {
    Listen,
    Stop,
}

pub fn listen_button(key: ListenKey) -> Field {
    let listen = ButtonFace {
        name: labels::MSG_LISTEN_LABEL,
        enter_what: legends::MSG_LISTEN_WHAT,
    };
    let stop = ButtonFace {
        name: labels::MSG_STOP_LISTENING_LABEL,
        enter_what: legends::MSG_STOP_LISTENING_WHAT,
    };
    match key {
        ListenKey::Listen => Field::button_of_two_faces(legends::KeyName::L, &listen, &stop),
        ListenKey::Stop => Field::button_of_two_faces(legends::KeyName::L, &stop, &listen),
    }
}

pub fn pattern_listen_key(app: &App, pattern: &str) -> ListenKey {
    if let Some(instrument) = preview_instrument(pattern) {
        return instrument_listen_key(app, instrument);
    }
    if app.preview.playing_pattern() == Some(pattern) {
        ListenKey::Stop
    } else {
        ListenKey::Listen
    }
}

pub fn listen_to_pattern(app: &mut App, listened: &ListenedPattern) {
    let pattern = listened.pattern.as_str();
    if let Some(instrument) = preview_instrument(pattern) {
        let instrument = instrument.to_string();
        listen_to_instrument(app, &instrument);
        return;
    }
    if let Some(refusal) = PatternPreview::refusal(&app.document, listened) {
        app.refuse(&refusal);
        return;
    }
    let started = app.preview.play_pattern(&app.document, listened);
    if let Err(problem) = started {
        app.show_dialog(Box::new(MessageDialog::new(
            errors::ERR_CANT_PLAY_TITLE,
            vec![problem],
        )));
        return;
    }
    let message = match app.preview.scale() {
        None => named(
            messages::MSG_LISTENING_TO_PATTERN,
            &[(fill::NAME, pattern.into())],
        ),
        Some(scale) => named(
            messages::MSG_LISTENING_IN_SCALE,
            &[(fill::NAME, pattern.into()), (fill::SCALE, scale.into())],
        ),
    };
    app.say(&message);
}

pub fn instrument_listen_key(app: &App, instrument: &str) -> ListenKey {
    if app.preview.playing_instrument() == Some(instrument) {
        ListenKey::Stop
    } else {
        ListenKey::Listen
    }
}

pub fn listen_to_instrument(app: &mut App, instrument: &str) {
    if let Some(refusal) = PatternPreview::instrument_refusal(&app.document, instrument) {
        app.refuse(&refusal);
        return;
    }
    if let Err(problem) = app.preview.play_instrument(&app.document, instrument) {
        app.show_dialog(Box::new(MessageDialog::new(
            errors::ERR_CANT_PLAY_TITLE,
            vec![problem],
        )));
        return;
    }
    app.say(&named(
        messages::MSG_LISTENING_TO_INSTRUMENT,
        &[(fill::NAME, instrument_label(instrument).into())],
    ));
}

pub fn stop_listening_to_pattern(app: &mut App) {
    app.preview.stop();
    app.say(messages::MSG_STOPPED);
}

pub fn is_listening(app: &App, index: usize, track: &str) -> bool {
    app.transport.is_clip_playing(index, track)
}

/// Why a track's clips cannot be listened to, or None when they can.
fn clip_refusal(app: &App, track: &str) -> Option<String> {
    let document = &app.document;
    let key = instrument_key(document.setlist(), document.current_song_name(), track)?;
    PatternPreview::instrument_refusal(document, &key)
}

pub fn listen(app: &mut App, index: usize, track: &str, name: &str) {
    if let Some(refusal) = clip_refusal(app, track) {
        app.refuse(&refusal);
        return;
    }
    let message = named(
        messages::MSG_LISTENING,
        &[(fill::NAME, name.into()), (fill::TRACK, track.into())],
    );
    let what = named(
        messages::MSG_CLIP_ON_TRACK,
        &[(fill::NAME, name.into()), (fill::TRACK, track.into())],
    );
    play_through(app, &what, &message, |app| {
        app.transport
            .play_clips(&app.document, looping_launch(index, track))
    });
}

fn looping_launch(index: usize, track: &str) -> ClipLaunch {
    ClipLaunch {
        scene: index,
        tracks: vec![track.to_string()],
        forever: true,
    }
}

pub fn is_previewing(app: &App) -> bool {
    app.preview.playing().is_some() || app.transport.is_previewing()
}

/// Does not stop a song that plays from Arrange.
pub fn stop_every_preview(app: &mut App) {
    if app.preview.playing().is_some() {
        app.preview.stop();
    }
    if app.transport.is_previewing() {
        app.transport.stop_all();
    }
}

pub fn stop_listening(app: &mut App) {
    app.preview.stop();
    app.transport.stop_all();
    app.say(messages::MSG_STOPPED);
}

pub fn sounding_step(app: &App, pattern: &str) -> Option<usize> {
    app.preview
        .playing_step(pattern)
        .or_else(|| app.transport.playing_step(&app.document, pattern))
}

#[cfg(test)]
mod tests;
