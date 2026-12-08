// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits the current song's settings.

use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::named_choice::NamedChoice;
use llamatron_model::objects::song::SongField;
use llamatron_names::file_format::Section;
use llamatron_strings::{labels, messages};

use crate::fields::settings_target::CurrentSong;
use crate::fields::{
    field, ButtonLayout, ColumnLayout, FieldLayout, NameLayout, PageLayout, SettingsPage, TabLayout,
};
use crate::keybindings::{KeyClass, SongPage as Keys};
use crate::music::lengths::Lengths;
use crate::page_core::app::App;
use crate::page_core::page::{editing_caption, Duration, Identity, Named};
use crate::playback::exporting::export;
use crate::screen::themes::{self, Color};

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
            app.document.current_song_name().to_string(),
        ]
    }

    fn caption(&self, app: &App) -> Option<String> {
        let what = SetSection::Songs.shown_name().to_uppercase();
        Some(editing_caption(&what, app.document.current_song_name()))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SONGS)
    }

    fn duration(&self, app: &App) -> Duration {
        let document = &app.document;
        Duration::Seconds(Lengths::estimate(document.setlist(), document.song()).song_seconds())
    }
}

impl SettingsPage for SongPage {
    type Target = CurrentSong;

    fn target(&self) -> CurrentSong {
        CurrentSong
    }

    fn layout(&self, app: &App) -> PageLayout<CurrentSong> {
        let name = NameLayout::Listed {
            section: Section::SONGS,
            name: app.document.current_song_name().to_string(),
            prompt: messages::MSG_RENAME_SONG_PROMPT,
        };
        // The settings that change the music stand apart from those that describe it.
        let musical = ColumnLayout {
            heading: None,
            fields: vec![
                FieldLayout::new(SongField::Tempo),
                FieldLayout::new(SongField::TimeSignature),
                FieldLayout::new(SongField::EntrySize),
                FieldLayout::new(SongField::Scale),
                FieldLayout::new(SongField::Groove),
                FieldLayout::new(SongField::LiveResponsiveness),
                FieldLayout::new(SongField::PreviewInstrument),
                FieldLayout::new(SongField::Visualizer),
            ],
        };
        let descriptive = ColumnLayout {
            heading: None,
            fields: vec![
                FieldLayout::new(SongField::Genre),
                FieldLayout::new(SongField::Subgenre),
            ],
        };
        let song = TabLayout::Columns {
            label: labels::MSG_SONG_TAB,
            columns: vec![musical, descriptive],
        };
        let export_button = ButtonLayout {
            face: field::Field::button(
                labels::PageName::EXPORT,
                Keys::EXPORT.name,
                Keys::EXPORT.what,
            ),
            press: |app, _| export(app),
        };
        PageLayout {
            name: Some(name),
            tabs: vec![song],
            buttons: vec![export_button],
            ..PageLayout::default()
        }
    }
}

#[cfg(test)]
mod tests;
