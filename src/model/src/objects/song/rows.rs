// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's description as its page shows it: each setting's row, with its label, its value and the values it allows,
//! worked out where the song stands in its set.

use llamatron_core::editing::allowed::{AllowedValues, ShownChoice};
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::format::Format;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::shown::Visibility;
use llamatron_strings::text::fill;
use llamatron_strings::{labels, marks};

use super::{Song, SongField};
use crate::file::constants::file_format::{
    SetSectionWords, LIVE_RESPONSIVENESSES, STEP_SIZE_CHOICES, TIME_SIGNATURE_CHOICES,
    VISUALIZER_NAMES,
};
use crate::objects::choices::live_responsiveness::LiveResponsiveness;
use crate::objects::choices::visualizer::Visualizer;
use crate::objects::named_choice::shown_name_of;
use crate::objects::row_choices::{choice_of, plain_choices, ChoiceNaming};
use crate::objects::setlist::Setlist;
use crate::schema::tables::genres::{GENRES, SUBGENRES};
use crate::schema::tables::limits::{MAX_TEMPO, MIN_TEMPO};
use crate::values::tables::lists::FACTORY_GROOVE_NAMES;

/// Where a song stands: its set.
pub struct SongContext<'a> {
    pub set: &'a Setlist,
}

impl SongField {
    /// How a page shows the field's value where it is a whole number.
    fn format(self) -> Format {
        match self {
            SongField::Tempo => Format::filled(marks::MSG_TEMPO_SHOWN, fill::TEMPO),
            _ => Format::plain(),
        }
    }

    /// The field's row on the song's page.
    pub fn row<'a>(self) -> SettingRow<Song, SongContext<'a>> {
        let (label, allowed, control) = match self {
            SongField::Tempo => (
                labels::MSG_TEMPO_LABEL,
                AllowedValues::Between(MIN_TEMPO, MAX_TEMPO),
                ControlKind::Stepped,
            ),
            SongField::TimeSignature => (
                labels::MSG_TIME_SIGNATURE_LABEL,
                AllowedValues::OneOf(time_signatures),
                ControlKind::Typed,
            ),
            SongField::EntrySize => (
                labels::MSG_ENTRY_SIZE_LABEL,
                AllowedValues::OneOf(entry_sizes),
                ControlKind::Chosen,
            ),
            SongField::Scale => {
                (labels::MSG_SCALE_LABEL, AllowedValues::OneOf(scales), ControlKind::Chosen)
            }
            SongField::Groove => {
                (labels::MSG_GROOVE_LABEL, AllowedValues::OneOf(grooves), ControlKind::Chosen)
            }
            SongField::Genre => {
                (labels::MSG_GENRE_LABEL, AllowedValues::OneOf(genres), ControlKind::Chosen)
            }
            SongField::Subgenre => {
                (labels::MSG_SUBGENRE_LABEL, AllowedValues::OneOf(subgenres), ControlKind::Chosen)
            }
            SongField::LiveResponsiveness => (
                labels::MSG_LIVE_RESPONSIVENESS_LABEL,
                AllowedValues::OneOf(responses),
                ControlKind::Chosen,
            ),
            SongField::PreviewInstrument => (
                labels::MSG_PREVIEW_INSTRUMENT_LABEL,
                AllowedValues::OneOf(tracks),
                ControlKind::Chosen,
            ),
            SongField::Visualizer => (
                labels::MSG_VISUALIZER_LABEL,
                AllowedValues::OneOf(visualizers),
                ControlKind::Chosen,
            ),
        };
        SettingRow {
            label,
            short_label: None,
            setting: None,
            line: None,
            number: None,
            value: self.value(),
            allowed,
            control,
            format: self.format(),
            measured: None,
            prompt: None,
            shown: Visibility::Always,
            locked: None,
            above: None,
        }
    }
}

/// Choices of words written alike in a fixed list, in its order.
fn listed(words: &[&str], names: ChoiceNaming) -> Vec<ShownChoice> {
    words.iter().map(|word| choice_of(word, names)).collect()
}

fn time_signatures(_song: &Song, _around: &SongContext<'_>) -> Vec<ShownChoice> {
    listed(TIME_SIGNATURE_CHOICES, ChoiceNaming::AsWritten)
}

fn entry_sizes(_song: &Song, _around: &SongContext<'_>) -> Vec<ShownChoice> {
    listed(STEP_SIZE_CHOICES, ChoiceNaming::AsWritten)
}

fn scales(_song: &Song, around: &SongContext<'_>) -> Vec<ShownChoice> {
    let scales = around.set.items(SetSectionWords::SCALES);
    let names: Vec<String> = scales.iter().map(|(name, _)| name.clone()).collect();
    plain_choices(&names)
}

/// The factory grooves, then the set's own.
fn grooves(_song: &Song, around: &SongContext<'_>) -> Vec<ShownChoice> {
    let mut names: Vec<String> = FACTORY_GROOVE_NAMES.iter().map(|name| name.to_string()).collect();
    for (name, _) in around.set.items(SetSectionWords::GROOVES) {
        names.push(name.clone());
    }
    plain_choices(&names)
}

fn genres(_song: &Song, _around: &SongContext<'_>) -> Vec<ShownChoice> {
    listed(GENRES, ChoiceNaming::AsWritten)
}

/// The subgenres of the song's genre; none where it names no genre or one with none.
fn subgenres(song: &Song, _around: &SongContext<'_>) -> Vec<ShownChoice> {
    let genre = song.genre();
    let found = SUBGENRES.iter().find(|(found, _)| Some(*found) == genre.as_deref());
    listed(found.map_or(&[], |(_, subgenres)| subgenres), ChoiceNaming::AsWritten)
}

fn responses(_song: &Song, _around: &SongContext<'_>) -> Vec<ShownChoice> {
    listed(LIVE_RESPONSIVENESSES, ChoiceNaming::Named(shown_name_of::<LiveResponsiveness>))
}

fn tracks(song: &Song, _around: &SongContext<'_>) -> Vec<ShownChoice> {
    let names: Vec<String> = song.track_names().into_iter().map(str::to_string).collect();
    plain_choices(&names)
}

fn visualizers(_song: &Song, _around: &SongContext<'_>) -> Vec<ShownChoice> {
    listed(VISUALIZER_NAMES, ChoiceNaming::Named(shown_name_of::<Visualizer>))
}
