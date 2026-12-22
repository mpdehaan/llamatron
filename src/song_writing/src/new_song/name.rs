// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The name of a song made in the song wizard: the one a person typed, else one free in the set made from the song's
//! subgenre's.

use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::naming::{check_name, MAX_NAME_LENGTH};
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::{labels, messages};

use crate::constants::tabs::GENRE_TAB;
use crate::constants::wizard::ChoiceWord;

/// The song's name.
pub(super) static NAME: Setting<TypedTextKind> =
    Setting::optional(ChoiceWord::NAME, labels::MSG_NAME_LABEL, TypedTextKind);

/// The set whose songs' names are taken, and the name wanted where a person types none.
pub(super) struct SongNameContext<'a> {
    pub(super) setlist: &'a Setlist,
    pub(super) wanted: &'static str,
}

impl SongNameContext<'_> {
    /// The name wanted, made one no song of the set has.
    fn free_name(&self) -> String {
        self.setlist.free_name(SetSectionWords::SONGS, self.wanted)
    }
}

/// A new song's name, left out until a person types one.
#[derive(Clone, Default)]
pub(super) struct SongName {
    settings: Settings,
}

impl SongName {
    /// The name the song takes among a set's.
    pub(super) fn in_set(&self, names: &SongNameContext<'_>) -> String {
        self.own(&NAME).unwrap_or_else(|| names.free_name())
    }
}

impl HasSettings for SongName {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl<'a> HasLayout<SongNameContext<'a>> for SongName {
    fn of(settings: Settings) -> SongName {
        SongName { settings }
    }

    fn layout() -> ObjectLayout<SongName, SongNameContext<'a>> {
        let name = ObjectSetting::of(&NAME)
            .defaulting_by(|_, names: &SongNameContext<'a>| PlainValue::Text(names.free_name()))
            .refusing(|_, names, value| {
                check_name(&value.choice_text()?, &names.setlist.song_names()).err()
            })
            .longest_by(|_, _| usize::try_from(MAX_NAME_LENGTH).ok())
            .titled(messages::MSG_NEW_SONG_PROMPT.to_string());
        ObjectLayout::column(GENRE_TAB, vec![name])
    }
}
