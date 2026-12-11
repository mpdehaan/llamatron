// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Songs page, which lists the set's songs and chooses the current one.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format;
use llamatron_model::objects::naming::is_taken;
use llamatron_model::objects::song;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_strings::{errors, legends, messages};

use crate::dialogs::{DialogAnswer, PromptDialog};
use crate::document::settings::exact_text;
use crate::fields::field_page::FieldPage;
use crate::keybindings::{KeyClass, SongsPage as Keys};
use crate::page_core::page::{HasKeyClass, Identity};
use crate::pages::list_page::{on_item, ItemWords, ListKeyEntry, ListPageContent, ListRow};
use crate::pages::set::song_page::SongPage;
use crate::prelude::*;
use crate::screen::drawing::Align;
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

pub struct SongsPage;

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
        let setlist = app.document.setlist();
        let current = app.document.current_song_name();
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
        app.document.current_song_name() == row
    }

    fn named(&self) -> Option<ItemWords> {
        Some(ItemWords {
            section: file_format::SetSectionWords::SONGS,
            rename_prompt: messages::MSG_RENAME_SONG_PROMPT,
            what: legends::MSG_SONG_WHAT,
        })
    }

    fn delete_refusal(&self, app: &App) -> Option<&'static str> {
        (app.document.names_of(file_format::SetSectionWords::SONGS).len() <= 1)
            .then_some(errors::ERR_LAST_SONG_SHOWN)
    }

    fn key_entries(&self) -> &'static [ListKeyEntry<Self>] {
        KEY_ENTRIES
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        ask_new_song(app);
        None
    }
}

fn ask_new_song(app: &mut App) {
    let taken = app.document.names_of(file_format::SetSectionWords::SONGS);
    let mut prompt = PromptDialog::new(messages::MSG_NEW_SONG_PROMPT, "");
    prompt.max_length = Some(MAX_NAME_LENGTH as usize);
    let prompt = prompt.then(Box::new(move |app: &mut App, answer: &DialogAnswer| {
        add_new_song(app, answer, &taken);
    }));
    app.show_dialog(Box::new(prompt));
}

fn add_new_song(app: &mut App, answer: &DialogAnswer, taken: &[String]) {
    let DialogAnswer::Typed(typed) = answer else {
        return;
    };
    let text = typed.trim();
    if text.is_empty() {
        app.refuse(errors::ERR_EMPTY_NAME);
        return;
    }
    if is_taken(text, taken) {
        app.refuse(&named(errors::ERR_NAME_IN_USE, &[(fill::NAME, text.into())]));
        return;
    }
    if let Err(problem) = app.document.add_song(text) {
        app.refuse(&problem);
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
        app.document.select_song(row?);
        None
    }

    fn open_settings(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        app.document.select_song(row?);
        app.show_page(Box::new(FieldPage::new(SongPage)));
        None
    }
}

#[cfg(test)]
mod tests;
