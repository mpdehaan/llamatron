// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Song page: the current song's settings, its name, tempo,
//! time signature, entry size, scale, groove, style, how soon an edit is heard, the instrument a pattern is heard through
//! and its visualizer, then the Export button.

use llamatron_model::schema::tables::file_format::{Section, SongSetting};
use llamatron_names::fill;
use llamatron_strings::{labels, messages, named};

use crate::fields::owner::CurrentSong;
use crate::fields::{field, Button, Field, Layout, Name, SettingsPage};
use crate::keybindings::{KeyClass, SongPage as Keys};
use crate::playback::exporting::export;
use crate::settings::named_in;
use crate::ui::app::App;
use crate::ui::page::{Duration, Identity, Named};
use crate::ui::themes::{self, Color};

pub struct SongPage;

impl Named for SongPage {
    fn name(&self) -> &'static str {
        "SongPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for SongPage {
    fn crumbs(&self, app: &App) -> Vec<String> {
        vec![
            labels::Crumb::SONGS.to_string(),
            app.document.get_current_song_name().to_string(),
        ]
    }

    fn caption(&self, app: &App) -> Option<String> {
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::SONGS).to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (fill::WHAT, what.as_str().into()),
                (fill::NAME, app.document.get_current_song_name().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SONGS)
    }

    fn duration(&self, app: &App) -> Duration {
        let document = &app.document;
        Duration::Seconds(
            crate::music::lengths::Lengths::of(document.get_setlist(), document.song())
                .song_seconds(),
        )
    }
}

impl SettingsPage for SongPage {
    type Owner = CurrentSong;

    fn owner(&self) -> CurrentSong {
        CurrentSong
    }

    fn layout(&self, app: &App) -> Layout<CurrentSong> {
        let name = Name::Listed {
            section: Section::SONGS,
            name: app.document.get_current_song_name().to_string(),
            prompt: messages::MSG_RENAME_SONG_PROMPT,
        };
        let fields = vec![
            Field::of(SongSetting::TEMPO),
            Field::of(SongSetting::TIME_SIGNATURE),
            Field::of(SongSetting::ENTRY_SIZE),
            Field::of(SongSetting::SCALE),
            Field::of(SongSetting::GROOVE),
            Field::of(SongSetting::GENRE),
            Field::of(SongSetting::SUBGENRE),
            Field::of(SongSetting::VARIANT),
            Field::of(SongSetting::LIVE_RESPONSIVENESS),
            Field::of(SongSetting::PREVIEW_INSTRUMENT),
            Field::of(SongSetting::VISUALIZER),
        ];
        // The button does what its key, Ctrl+X, does everywhere: export the current song, the one the page edits.
        let export_button = Button {
            face: field::Field::button(
                labels::PageName::EXPORT,
                Keys::EXPORT.name,
                Keys::EXPORT.what,
            ),
            press: |app, _| export(app),
        };
        Layout {
            name: Some(name),
            fields,
            buttons: vec![export_button],
            ..Layout::default()
        }
    }
}

#[cfg(test)]
mod tests;
