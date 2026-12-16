// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's page, drawn from the open set: its Set tab of the set's own settings, and its Song tab, where the current
//! song is chosen among the set's, a new one added from its last row, above the chosen song's name and settings.

use std::sync::Arc;

use llamatron_core::editing::described::HasLayout as _;
use llamatron_model::addresses::{SetRef, SongRef};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_session::document::Document;
use llamatron_strings::text::window::{MSG_WINDOW_FILE_SETTINGS_CAPTION, MSG_WINDOW_NEW_SONG_ROW};

use crate::description::details::{
    UiDetailsDescription, UiFieldChoice, UiFieldChoices, UiPageColor, UiPageStripe,
};
use crate::looks::details::{describe_sourced_page, UiHeadFields, UiSourcedPage, UiSourcedTab};
use crate::looks::lists::songs_by_name;

/// The Song tab's place among the set's page's tabs, after the Set tab.
const SONG_TAB: usize = 1;

/// The set's page on the tab of a title, else on its Set tab.
pub fn describe_set_page(document: &Document, title: Option<&str>) -> Option<UiDetailsDescription> {
    let set = Setlist::layout().tab_placements().into_iter().next()?;
    let song = Song::placed().into_iter().next()?;
    let tabs = vec![
        UiSourcedTab { placed: set, rows: Arc::new(SetRef), is_on: None, is_group_start: true },
        UiSourcedTab { placed: song, rows: Arc::new(SongRef), is_on: None, is_group_start: false },
    ];
    let current = document.current_song_name().to_string();
    let head = UiHeadFields { tab: SONG_TAB, songs: Some(song_choices(document)), name: current };
    let stripe = UiPageStripe {
        color: UiPageColor::SetFile,
        caption: MSG_WINDOW_FILE_SETTINGS_CAPTION.to_string(),
    };
    let page = UiSourcedPage { stripe, sides: None, tabs, head: Some(head) };
    describe_sourced_page(page, title, document)
}

/// The set's songs by name, the current one current, and last the row that adds a song.
fn song_choices(document: &Document) -> UiFieldChoices {
    let songs = songs_by_name(document);
    let current = songs.iter().position(|name| name == document.current_song_name());
    let rows = songs.into_iter().chain(std::iter::once(MSG_WINDOW_NEW_SONG_ROW.to_string()));
    let choices = rows.map(|name| UiFieldChoice { name, description: None }).collect();
    UiFieldChoices {
        choices,
        current: u32::try_from(current.unwrap_or_default()).unwrap_or_default(),
    }
}
