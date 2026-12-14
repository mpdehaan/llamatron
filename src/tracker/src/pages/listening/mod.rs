// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Plays a pattern, an instrument or a clip on its own, to listen to it.

use llamatron_model::objects::instrument_previews::preview_instrument;
use llamatron_session::playback::launches::ListenRefusal;
use llamatron_session::playback::realtime::preview::PatternToHear;
use llamatron_strings::{errors, legends, messages};

use crate::dialogs::MessageDialog;
use crate::fields::field::{ButtonFace, Field};
use crate::pages::arrange::arrange_page::tell;
use crate::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ListenKey {
    Listen,
    Stop,
}

pub(crate) fn listen_button(key: ListenKey) -> Field {
    let listen =
        ButtonFace { name: labels::MSG_LISTEN_LABEL, enter_what: legends::MSG_LISTEN_WHAT };
    let stop = ButtonFace {
        name: labels::MSG_STOP_LISTENING_LABEL,
        enter_what: legends::MSG_STOP_LISTENING_WHAT,
    };
    match key {
        ListenKey::Listen => Field::button_of_two_faces(legends::KeyName::L, &listen, &stop),
        ListenKey::Stop => Field::button_of_two_faces(legends::KeyName::L, &stop, &listen),
    }
}

pub(crate) fn pattern_listen_key(app: &App, pattern: &str) -> ListenKey {
    if let Some(instrument) = preview_instrument(pattern) {
        return instrument_listen_key(app, instrument);
    }
    if app.session.preview.playing_pattern() == Some(pattern) {
        ListenKey::Stop
    } else {
        ListenKey::Listen
    }
}

pub(crate) fn listen_to_pattern(app: &mut App, listened: &PatternToHear) {
    let started = app.session.listen_to_pattern(listened);
    tell_listening(app, started);
}

/// What a Listen started says, or why it did not start: refused in the status line, failing in a dialog.
fn tell_listening(app: &mut App, started: Result<String, ListenRefusal>) {
    match started {
        Ok(message) => app.say(&message),
        Err(ListenRefusal::Refused(refusal)) => app.refuse(&refusal),
        Err(ListenRefusal::CannotPlay(problem)) => app
            .show_dialog(Box::new(MessageDialog::new(errors::ERR_CANT_PLAY_TITLE, vec![problem]))),
    }
}

pub(crate) fn instrument_listen_key(app: &App, instrument: &str) -> ListenKey {
    if app.session.preview.playing_instrument() == Some(instrument) {
        ListenKey::Stop
    } else {
        ListenKey::Listen
    }
}

pub(crate) fn listen_to_instrument(app: &mut App, instrument: &str) {
    let started = app.session.listen_to_instrument(instrument);
    tell_listening(app, started);
}

pub(crate) fn stop_listening_to_pattern(app: &mut App) {
    app.session.preview.stop();
    app.say(messages::MSG_STOPPED);
}

pub(crate) fn is_listening(app: &App, index: usize, track: &str) -> bool {
    app.session.transport.is_clip_playing(index, track)
}

pub(crate) fn listen(app: &mut App, index: usize, track: &str) {
    if let Some(refusal) = app.session.clip_refusal(track) {
        app.refuse(&refusal);
        return;
    }
    let started = app.session.listen_to_clip(index, track);
    tell(app, started);
}

pub(crate) fn is_previewing(app: &App) -> bool {
    app.session.preview.playing().is_some() || app.session.transport.is_previewing()
}

pub(crate) fn stop_listening(app: &mut App) {
    app.session.preview.stop();
    app.session.transport.stop_all();
    app.say(messages::MSG_STOPPED);
}

pub(crate) fn sounding_step(app: &App, pattern: &str) -> Option<usize> {
    app.session
        .preview
        .playing_step(pattern)
        .or_else(|| app.session.transport.playing_step(&app.session.document, pattern))
}

#[cfg(test)]
mod tests;
