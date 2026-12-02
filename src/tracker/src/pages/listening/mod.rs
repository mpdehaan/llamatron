// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Listening: how the clip page plays one clip again and again, and how the
//! Patterns page and the pattern editor play a pattern through the pattern preview, beside the song, with one key.
//!
//! A clip plays as its scene would, looping until stopped, through its track's instrument; where the track has none, a
//! picker asks which of the set's instruments to play through, for this listening alone. With the set's Real Time switch
//! off, the clip plays through General MIDI in FluidSynth instead.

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

/// What a pattern's Listen key does now: listen, or stop the pattern playing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListenKey {
    Listen,
    Stop,
}

/// The Listen button of the clip page and the instrument editor, which does what L does: Listen, or Stop while it plays.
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

/// The key that listens to a pattern, or stops it while it is the one playing, or none when nothing could sound: the
/// song names no Preview instrument and FluidSynth is not installed.
pub fn pattern_listen_key(app: &App, pattern: &str) -> Option<ListenKey> {
    if let Some(instrument) = preview_instrument(pattern) {
        // An instrument's preview pattern is listened to through its instrument.
        return Some(instrument_listen_key(app, instrument));
    }
    if app.preview.playing_pattern() == Some(pattern) {
        return Some(ListenKey::Stop);
    }
    let sounds =
        PatternPreview::instrument_of(&app.document, pattern).is_some() || app.fluidsynth_installed;
    sounds.then_some(ListenKey::Listen)
}

/// Play a pattern at once, again and again, beside whatever the song plays, and say the scale it plays in.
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
    let said = match app.preview.scale() {
        None => named(
            messages::MSG_LISTENING_TO_PATTERN,
            &[(fill::NAME, pattern.into())],
        ),
        Some(scale) => named(
            messages::MSG_LISTENING_IN_SCALE,
            &[(fill::NAME, pattern.into()), (fill::SCALE, scale.into())],
        ),
    };
    app.say(&said);
}

/// The key that listens to an instrument's preview pattern through the instrument, or stops it while it plays.
pub fn instrument_listen_key(app: &App, instrument: &str) -> ListenKey {
    if app.preview.playing_instrument() == Some(instrument) {
        ListenKey::Stop
    } else {
        ListenKey::Listen
    }
}

/// Play an instrument's preview pattern through the instrument, again and again until stopped.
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

/// Stop the pattern's preview alone, leaving a song played from Arrange playing.
pub fn stop_listening_to_pattern(app: &mut App) {
    app.preview.stop();
    app.say(messages::MSG_STOPPED);
}

/// Whether a clip plays on its own: through its track's instrument, or through General MIDI while Real Time is off.
pub fn is_listening(app: &App, index: usize, track: &str) -> bool {
    app.transport.is_clip_playing(index, track)
        || app.preview.playing() == Some(&Previewing::Clip(index, track.to_string()))
}

/// Play one clip of the current song on its own and again and again, asking for an instrument when its track has none.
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
    let said = named(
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
        play_through(app, &what, &said, |app| {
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
            play_through(app, &what, &said, |app| {
                app.transport
                    .play_clips(&app.document, looping_launch(index, &track), &instead)
            });
        },
    );
    app.show_dialog(Box::new(dialog));
}

/// The launch of one track's clip of a scene on its own, which plays again and again until stopped, as a clip
/// listened to does.
fn looping_launch(index: usize, track: &str) -> ClipLaunch {
    ClipLaunch {
        scene: index,
        tracks: vec![track.to_string()],
        forever: true,
    }
}

/// Whether a listening page's preview plays: a pattern's, an instrument's or a clip on its own.
pub fn is_previewing(app: &App) -> bool {
    app.preview.playing().is_some() || app.transport.is_previewing()
}

/// Whether a clip of a track is listened to through FluidSynth's drum kit without asking for an instrument: a drum track
/// with no instrument of its own, where FluidSynth is installed, as it is heard with Real Time off.
pub fn listens_through_drum_kit(app: &App, track: &str) -> bool {
    let Some(held) = app.document.song().track(track) else {
        return false;
    };
    held.is_drum()
        && held.stored_value(TrackSetting::INSTRUMENT).is_none()
        && app.fluidsynth_installed
}

/// Stop every listening page's preview, a pattern's, an instrument's or a clip played on its own again and again, so that
/// what starts next is heard alone; a song played from Arrange plays on.
pub fn stop_every_preview(app: &mut App) {
    if app.preview.playing().is_some() {
        app.preview.stop();
    }
    if app.transport.is_previewing() {
        app.transport.stop_all();
    }
}

/// Stop listening: the preview and the clip.
pub fn stop_listening(app: &mut App) {
    app.preview.stop();
    app.transport.stop_all();
    app.say(messages::MSG_STOPPED);
}

/// The step of a pattern that sounds now, for the pattern editor's read head: in the pattern's or a clip's Listen first,
/// then in a song playing from Arrange, or None.
pub fn sounding_step(app: &App, pattern: &str) -> Option<usize> {
    app.preview
        .playing_step(&app.document, pattern)
        .or_else(|| app.transport.playing_step(&app.document, pattern))
}

#[cfg(test)]
mod tests;
