// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Listening on the song wizard's Composition tab (WIZ-59.7, WIZ-59.10): a copy of the set with the song the wizard
//! would make is written, and the first section of a kind is played from it, its tune alone again and again with
//! Listen, every track once with Listen With Band. While it plays, the button reads Stop, and pressing it stops.
//! Nothing in the set changes.

use llamatron_model::objects::setlist::Setlist;
use llamatron_names::fill;
use llamatron_strings::song_wizard::MSG_WIZARD_TUNE_TRACK;
use llamatron_strings::{errors, labels, legends, messages, named};
use llamatron_wizard::chart::Part;
use llamatron_wizard::make_song;

use super::state::ChartOf;
use super::SharedState;
use crate::dialogs::MessageDialog;
use crate::document::Document;
use crate::fields::field::{ButtonFace, Field};
use crate::page_core::app::App;
use crate::playback::realtime::player::ClipLaunch;

/// How a section is heard: its tune alone, again and again, or with the whole band, once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hearing {
    Alone,
    WithBand,
}

impl Hearing {
    fn message(self) -> &'static str {
        match self {
            Hearing::Alone => messages::MSG_WIZARD_LISTENING_ALONE,
            Hearing::WithBand => messages::MSG_WIZARD_LISTENING_WITH_BAND,
        }
    }

    fn face(self) -> ButtonFace {
        match self {
            Hearing::Alone => ButtonFace {
                name: labels::MSG_LISTEN_LABEL,
                enter_what: legends::MSG_LISTEN_WHAT,
            },
            Hearing::WithBand => ButtonFace {
                name: labels::MSG_WIZARD_WITH_BAND_BUTTON,
                enter_what: legends::MSG_LISTEN_WITH_BAND_WHAT,
            },
        }
    }
}

/// What a listen plays: a kind of section, and how.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Listened {
    pub(super) part: Part,
    pub(super) hearing: Hearing,
}

impl Listened {
    /// What the status line and the preview call what is heard.
    fn heard(self) -> String {
        named(
            self.hearing.message(),
            &[(fill::PART, self.part.section_kind().into())],
        )
    }
}

/// The button that listens, or reads Stop while what it plays is heard.
pub(super) fn listen_button(app: &App, state: &SharedState, listened: Listened) -> Field {
    let face = listened.hearing.face();
    let stop = ButtonFace {
        name: labels::MSG_STOP_LISTENING_LABEL,
        enter_what: legends::MSG_STOP_LISTENING_WHAT,
    };
    let playing = app.preview.playing_copy() == Some(listened.heard().as_str());
    let shown = if playing { stop } else { face };
    let field = Field::button(shown.name, "", shown.enter_what);
    let pressed = state.clone();
    field.on_press(move |app| listen(app, &pressed, listened))
}

/// Listen and Listen With Band for a kind of section, the buttons that stand in a row under the tab box.
pub(super) fn listen_buttons(app: &App, state: &SharedState, part: Part) -> Vec<Field> {
    [Hearing::Alone, Hearing::WithBand]
        .into_iter()
        .map(|hearing| listen_button(app, state, Listened { part, hearing }))
        .collect()
}

/// Stops what plays where it is this listen; otherwise plays it.
fn listen(app: &mut App, state: &SharedState, listened: Listened) {
    let heard = listened.heard();
    if app.preview.playing_copy() == Some(heard.as_str()) {
        app.preview.stop();
        app.say(messages::MSG_STOPPED);
        return;
    }
    let (name, choices, chart) = {
        let mut state = state.borrow_mut();
        let name = state.song_name(app.document.setlist());
        (name, state.choices().clone(), state.chart(ChartOf::Chosen))
    };
    let scene = chart
        .sections
        .iter()
        .position(|section| section.part == listened.part)
        .unwrap_or(0);
    let started = make_song(app.document.setlist(), &choices, &name).and_then(|setlist| {
        launch_from(
            app,
            &SongCopy {
                setlist,
                name: &name,
                scene,
            },
            listened,
        )
    });
    match started {
        Ok(()) => app.say(&heard),
        Err(problem) => app.show_dialog(Box::new(MessageDialog::new(
            errors::ERR_CANT_PLAY_TITLE,
            vec![problem],
        ))),
    }
}

/// A copy of the set holding the song the wizard would make, the song's name, and the scene of the section heard.
struct SongCopy<'a> {
    setlist: Setlist,
    name: &'a str,
    scene: usize,
}

/// Plays a section of the made song from the copy by its scene, the made song holding a scene a section.
fn launch_from(app: &mut App, copy: &SongCopy<'_>, listened: Listened) -> Result<(), String> {
    let mut document = Document::new(copy.setlist.clone(), None);
    document.select_song(copy.name);
    let tracks = match listened.hearing {
        Hearing::Alone => vec![MSG_WIZARD_TUNE_TRACK.to_string()],
        Hearing::WithBand => document
            .song()
            .track_names()
            .into_iter()
            .map(str::to_string)
            .collect(),
    };
    let launch = ClipLaunch {
        scene: copy.scene,
        tracks,
        forever: listened.hearing == Hearing::Alone,
    };
    app.preview.play_copy(&document, launch, &listened.heard())
}
