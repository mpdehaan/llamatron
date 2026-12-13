// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Songs page, which lists the set's songs and chooses the current one.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format;
use llamatron_model::objects::song;
use llamatron_session::document::settings::exact_text;
use llamatron_session::drawing::Align;
use llamatron_strings::{legends, messages, names};

use crate::fields::field_page::FieldPage;
use crate::keybindings::{KeyClass, SongsPage as Keys};
use crate::page_core::page::{HasKeyClass, Identity};
use crate::pages::list_page::{on_item, ItemWords, ListKeyEntry, ListPageContent, ListRow};
use crate::pages::set::song_page::SongPage;
use crate::prelude::*;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::table::TableColumn;

const COLUMNS: [TableColumn<'static>; 6] = [
    TableColumn {
        heading: labels::ColumnHeadings::SELECT_SONG,
        width: None,
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::ColumnHeadings::CURRENT,
        width: Some(7),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::ColumnHeadings::TEMPO,
        width: Some(7),
        align: Align::Right,
        picks: false,
    },
    TableColumn {
        heading: labels::ColumnHeadings::SCALE,
        width: Some(14),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::ColumnHeadings::TRACKS,
        width: Some(6),
        align: Align::Right,
        picks: false,
    },
    TableColumn {
        heading: labels::ColumnHeadings::SCENES,
        width: Some(6),
        align: Align::Right,
        picks: false,
    },
];

pub(crate) struct SongsPage;

impl HasKeyClass for SongsPage {
    fn name(&self) -> &'static str {
        "SongsPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for SongsPage {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::SONGS.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SONGS)
    }
}

impl ListPageContent for SongsPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn rows(&self, app: &App) -> Vec<ListRow> {
        let setlist = app.session.document.setlist();
        let current = app.session.document.current_song_name();
        let mut rows = Vec::new();
        for name in setlist.song_names() {
            let Some(song) = setlist.song(name) else {
                continue;
            };
            let mark = if name == current { marks::MSG_CURRENT_SONG_MARK } else { "" };
            let scale = song.own(&song::SCALE).unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string());
            let cells = vec![
                name.to_string(),
                mark.to_string(),
                exact_text(song.get(&song::TEMPO)),
                scale,
                song.track_names().len().to_string(),
                song.scenes().len().to_string(),
            ];
            rows.push(ListRow::new(name.to_string(), cells));
        }
        rows
    }

    fn is_current(&self, app: &App, row: &str) -> bool {
        app.session.document.current_song_name() == row
    }

    fn named(&self) -> Option<ItemWords> {
        Some(ItemWords {
            section: file_format::SetSectionWords::SONGS,
            rename_prompt: messages::MSG_RENAME_SONG_PROMPT.to_string(),
            what: legends::MSG_SONG_WHAT.to_string(),
        })
    }

    fn key_entries(&self) -> &'static [ListKeyEntry<Self>] {
        KEY_ENTRIES
    }

    /// Makes a song at once under a free name, which `N` renames.
    fn add_new(&mut self, app: &mut App) -> Option<String> {
        let name = app
            .session
            .document
            .new_name(file_format::SetSectionWords::SONGS, names::MSG_NEW_SONG_WORD);
        if let Err(problem) = app.session.document.add_song(&name) {
            app.refuse(&problem);
            return None;
        }
        Some(name)
    }
}

static KEY_ENTRIES: &[ListKeyEntry<SongsPage>] = &[
    ListKeyEntry {
        binding: &Keys::CURRENT,
        when: SongsPage::on_another_song,
        action: SongsPage::make_current,
    },
    ListKeyEntry { binding: &Keys::SETTINGS, when: on_item, action: SongsPage::open_settings },
];

impl SongsPage {
    fn on_another_song(&self, app: &App, row: Option<&str>) -> bool {
        row.is_some_and(|row| !self.is_current(app, row))
    }

    fn make_current(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        app.session.document.select_song(row?);
        None
    }

    fn open_settings(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        app.session.document.select_song(row?);
        app.show_page(Box::new(FieldPage::new(SongPage)));
        None
    }
}

#[cfg(test)]
mod tests;
