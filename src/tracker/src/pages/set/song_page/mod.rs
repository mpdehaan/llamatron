// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits the current song's settings.

use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::song::Song;
use llamatron_session::document::addresses::SongRef;
use llamatron_session::music::lengths::Lengths;
use llamatron_strings::messages;

use crate::fields::{field, ButtonLayout, NameLayout, PageLayout, SettingsPage, TabLayout};
use crate::keybindings::{KeyClass, SongPage as Keys};
use crate::page_core::exporting::export;
use crate::page_core::page::{editing_caption, HasKeyClass, Identity, ReportedTime};
use crate::prelude::*;
use crate::screen::themes::{self, Color};

pub(crate) struct SongPage;

impl HasKeyClass for SongPage {
    fn name(&self) -> &'static str {
        "SongPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for SongPage {
    fn crumbs(&self, app: &App) -> Vec<String> {
        vec![labels::Crumb::SONGS.to_string(), app.session.document.current_song_name().to_string()]
    }

    fn caption(&self, app: &App) -> Option<String> {
        let what = SetSection::Songs.shown_name().to_uppercase();
        Some(editing_caption(&what, app.session.document.current_song_name()))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SONGS)
    }

    fn duration(&self, app: &App) -> ReportedTime {
        let document = &app.session.document;
        ReportedTime::Seconds(Lengths::estimate(document.setlist(), document.song()).song_seconds())
    }
}

impl SettingsPage for SongPage {
    type Target = SongRef;

    fn target(&self) -> SongRef {
        SongRef
    }

    fn layout(&self, app: &App) -> PageLayout<SongRef> {
        let name = NameLayout::Listed {
            section: SetSectionWords::SONGS,
            name: app.session.document.current_song_name().to_string(),
            prompt: messages::MSG_RENAME_SONG_PROMPT,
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
            tabs: Song::placed().into_iter().map(TabLayout::placed).collect(),
            buttons: vec![export_button],
            ..PageLayout::default()
        }
    }
}

#[cfg(test)]
mod tests;
