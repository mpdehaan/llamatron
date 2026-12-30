// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of the set's songs described on the glass: a row a song with what a person chooses it by, the button that
//! deletes it at the row's end, and the button under the songs that adds one; and the place of it under the pointer.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::listing::ListActionKind;
use llamatron_document::Document;
use llamatron_engine::realizer::lengths::Lengths;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::SCALE;
use llamatron_model::pages::lists::songs_by_name;
use llamatron_playback::clock::clock;
use llamatron_session::open_dialog::DialogSpot;
use llamatron_session::songs_window::{SongsPlace, SongsWindow};
use llamatron_strings::text::labels::{PageName, MSG_NAME_LABEL, MSG_SCALE_LABEL, MSG_TEMPO_LABEL};
use llamatron_strings::text::marks::MSG_NONE_SHOWN;
use llamatron_strings::text::window::{
    MSG_ADD_SONG_BUTTON, MSG_DELETE_SONG_BUTTON, MSG_SONG_LENGTH_HEADING, MSG_SONG_SCENES_HEADING,
};

use crate::actions::hint;
use crate::description::button_bar::UiBarButton;
use crate::description::list::{UiListDescription, UiRowButton};
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::looks::arrange::tempo_text;
use crate::window::input::UiPointerPress;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The columns of the window, each by its heading and whether its cells are numbers.
const COLUMNS: [(&str, bool); 5] = [
    (MSG_NAME_LABEL, false),
    (MSG_TEMPO_LABEL, true),
    (MSG_SCALE_LABEL, false),
    (MSG_SONG_SCENES_HEADING, true),
    (MSG_SONG_LENGTH_HEADING, true),
];

/// The window of the songs: the current one chosen, the cursor on a song or on the button that adds one.
pub fn songs_subwindow(window: &SongsWindow, document: &Document) -> UiSubwindowDescription {
    let place = window.place(document);
    let mut songs = songs_list(document);
    let row_of = |name: &str| {
        let at = songs.rows.iter().position(|row| row.name() == name)?;
        songs.row_target(at)
    };
    let chosen = row_of(document.current_song_name());
    let cursor = match &place {
        SongsPlace::Song(name) => row_of(name),
        SongsPlace::AddSong => None,
    };
    (songs.chosen, songs.cursor) = (chosen, cursor);
    let add = UiBarButton {
        title: MSG_ADD_SONG_BUTTON.to_string(),
        ..UiBarButton::of(Command::Add, Availability::Enabled)
    };
    let described =
        UiSubwindowDescription::settings_window(PageName::SONGS, UiPageDescription::List(songs))
            .with_buttons(vec![add]);
    match place {
        SongsPlace::AddSong => described.asking(Command::Add, None),
        SongsPlace::Song(_) => described,
    }
}

/// The songs by name, a row each, with the button that deletes the song, which can be pressed where the set lets it go.
fn songs_list(document: &Document) -> UiListDescription {
    let names = songs_by_name(document.setlist());
    let cells = names.iter().map(|name| song_cells(document.setlist(), name)).collect();
    let titles = COLUMNS.map(|(title, _)| title);
    let mut list =
        UiListDescription::of_rows(cells, UiTargetRange::SongRows.first()).with_titles(&titles);
    for (heading, (_, is_number)) in list.headings.iter_mut().zip(COLUMNS) {
        heading.is_number = is_number;
    }
    let deletes = (UiTargetRange::SongDeletions.first()..).map(UiTargetId);
    for ((row, name), target) in list.rows.iter_mut().zip(&names).zip(deletes) {
        row.button = Some(UiRowButton {
            target,
            title: MSG_DELETE_SONG_BUTTON.to_string(),
            hint: hint(Command::Delete),
            is_enabled: can_delete(document.setlist(), name),
        });
    }
    list
}

/// Whether the set lets a song be deleted: every one but the only one.
fn can_delete(setlist: &Setlist, name: &str) -> bool {
    setlist.refusal(SetSectionWords::SONGS, ListActionKind::Delete, Some(name)).is_none()
}

/// A song's name, its tempo, its scale, how many scenes it has and its length; its name alone for one the set lacks.
fn song_cells(setlist: &Setlist, name: &str) -> Vec<String> {
    let Some(song) = setlist.song(name) else { return vec![name.to_string()] };
    let scale = song.own(&SCALE).unwrap_or_else(|| MSG_NONE_SHOWN.to_string());
    let length = clock(Lengths::estimate(setlist, song).song_seconds());
    vec![name.to_string(), tempo_text(song), scale, song.scenes().len().to_string(), length]
}

/// The place of the window under a press: a song's row, or the button at its end; none off them.
pub fn songs_spot(press: &UiPointerPress) -> Option<DialogSpot> {
    let row = UiTargetRange::SongRows.place_of(press.target).map(DialogSpot::Song);
    row.or_else(|| UiTargetRange::SongDeletions.place_of(press.target).map(DialogSpot::DeleteSong))
}
