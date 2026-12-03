// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Plays a pattern, an instrument or a clip on its own, to listen to it.

use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument_previews::preview_instrument;
use llamatron_names::file_format::{Section, TrackSetting};
use llamatron_names::fill;
#[cfg(test)]
use llamatron_names::spec;
use llamatron_strings::{errors, labels, legends, messages, named};

use crate::dialogs::{ChoiceDialog, MessageDialog, Pick};
use crate::fields::field::{ButtonFace, Field};
use crate::page_core::app::App;
use crate::pages::arrange::arrange_page::play_through;
use crate::playback::realtime::player::ClipLaunch;
use crate::playback::realtime::preview::{PatternPreview, Previewing};
use crate::playback::realtime::transport::{device_of, is_built_in};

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

/// None if nothing can play the pattern.
pub fn pattern_listen_key(app: &App, pattern: &str) -> Option<ListenKey> {
    if let Some(instrument) = preview_instrument(pattern) {
        return Some(instrument_listen_key(app, instrument));
    }
    if app.preview.playing_pattern() == Some(pattern) {
        return Some(ListenKey::Stop);
    }
    let sounds =
        PatternPreview::instrument_of(&app.document, pattern).is_some() || app.fluidsynth_installed;
    sounds.then_some(ListenKey::Listen)
}

pub fn listen_to_pattern(app: &mut App, pattern: &str) {
    if let Some(instrument) = preview_instrument(pattern) {
        let instrument = instrument.to_string();
        listen_to_instrument(app, &instrument);
        return;
    }
    if let Some(refusal) = PatternPreview::refusal(&app.document, pattern) {
        app.refuse(&refusal);
        return;
    }
    let started = app.preview.play_pattern(&app.document, pattern);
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
        &[(fill::NAME, instrument.into())],
    ));
}

pub fn stop_listening_to_pattern(app: &mut App) {
    app.preview.stop();
    app.say(messages::MSG_STOPPED);
}

pub fn is_listening(app: &App, index: usize, track: &str) -> bool {
    app.transport.is_clip_playing(index, track)
        || app.preview.playing() == Some(&Previewing::Clip(index, track.to_string()))
}

pub fn listen(app: &mut App, index: usize, track: &str, name: &str) {
    let real_time = app
        .document
        .song()
        .plays_in_real_time(app.document.setlist());
    if !real_time && app.fluidsynth_installed {
        match app.preview.play_clip_of_song(&app.document, index, track) {
            Ok(()) => app.say(&named(
                messages::MSG_LISTENING_GENERAL_MIDI,
                &[(fill::NAME, name.into())],
            )),
            Err(problem) => app.show_dialog(Box::new(MessageDialog::new(
                errors::ERR_CANT_PLAY_TITLE,
                vec![problem],
            ))),
        }
        return;
    }
    if let Some(refusal) = app.transport.refusal(app, Some(track)) {
        app.show_dialog(Box::new(MessageDialog::new(&refusal.title, refusal.lines)));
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
    let instrument = app
        .document
        .song()
        .track(track)
        .and_then(|held| held.stored_value(TrackSetting::INSTRUMENT))
        .and_then(Data::as_str)
        .map(str::to_string);
    let has_device = instrument
        .as_deref()
        .and_then(|name| crate::playback::realtime::transport::instrument(&app.document, name))
        .is_some_and(|held| device_of(held).is_some() || is_built_in(held));
    if listens_through_drum_kit(app, track) {
        match app.preview.play_clip_of_song(&app.document, index, track) {
            Ok(()) => app.say(&named(
                messages::MSG_LISTENING_GENERAL_MIDI,
                &[(fill::NAME, name.into())],
            )),
            Err(problem) => app.show_dialog(Box::new(MessageDialog::new(
                errors::ERR_CANT_PLAY_TITLE,
                vec![problem],
            ))),
        }
        return;
    }
    let track = track.to_string();
    if has_device {
        play_through(app, &what, &message, |app| {
            app.transport
                .play_clips(&app.document, looping_launch(index, &track), &[])
        });
        return;
    }
    let mut choices: Vec<String> = app
        .document
        .setlist()
        .items(Section::INSTRUMENTS)
        .iter()
        .map(|(name, _)| name.clone())
        .collect();
    choices.sort_by_key(|name| name.to_lowercase());
    let dialog = ChoiceDialog::running(
        messages::MSG_LISTEN_INSTRUMENT_TITLE,
        Pick::names(&choices),
        0,
        move |app: &mut App, chosen: &String| {
            let instead = vec![(track.clone(), chosen.clone())];
            play_through(app, &what, &message, |app| {
                app.transport
                    .play_clips(&app.document, looping_launch(index, &track), &instead)
            });
        },
    );
    app.show_dialog(Box::new(dialog));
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

pub fn listens_through_drum_kit(app: &App, track: &str) -> bool {
    let Some(held) = app.document.song().track(track) else {
        return false;
    };
    held.is_drum()
        && held.stored_value(TrackSetting::INSTRUMENT).is_none()
        && app.fluidsynth_installed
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
        .playing_step(&app.document, pattern)
        .or_else(|| app.transport.playing_step(&app.document, pattern))
}

#[cfg(test)]
mod tests;
