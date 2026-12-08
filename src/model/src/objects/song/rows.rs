// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's description as its page shows it: each setting's row, with its label, its value and the values it allows,
//! worked out where the song stands in its set.

use llamatron_description::allowed::{Allowed, Choice};
use llamatron_description::control::Control;
use llamatron_description::format::Format;
use llamatron_description::row::Row;
use llamatron_description::shown::Shown;
use llamatron_names::file_format::{
    Section, LIVE_RESPONSIVENESSES, STEP_SIZE_CHOICES, TIME_SIGNATURE_CHOICES, VISUALIZER_NAMES,
};
use llamatron_names::fill;
use llamatron_strings::{labels, marks};

use super::{Song, SongField};
use crate::objects::choices::live_responsiveness::LiveResponsiveness;
use crate::objects::choices::visualizer::Visualizer;
use crate::objects::named_choice::shown_name_of;
use crate::objects::row_choices::{choice_of, plain_choices, Names};
use crate::objects::setlist::Setlist;
use crate::schema::tables::genres::{GENRES, SUBGENRES};
use crate::schema::tables::limits::{MAX_TEMPO, MIN_TEMPO};
use crate::values::tables::lists::FACTORY_GROOVE_NAMES;

/// Where a song stands: its set.
pub struct SongSurroundings<'a> {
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
    pub fn row<'a>(self) -> Row<Song, SongSurroundings<'a>> {
        let (label, allowed, control) = match self {
            SongField::Tempo => (
                labels::MSG_TEMPO_LABEL,
                Allowed::Between(MIN_TEMPO, MAX_TEMPO),
                Control::Stepped,
            ),
            SongField::TimeSignature => (
                labels::MSG_TIME_SIGNATURE_LABEL,
                Allowed::OneOf(time_signatures),
                Control::Typed,
            ),
            SongField::EntrySize => (
                labels::MSG_ENTRY_SIZE_LABEL,
                Allowed::OneOf(entry_sizes),
                Control::Chosen,
            ),
            SongField::Scale => (
                labels::MSG_SCALE_LABEL,
                Allowed::OneOf(scales),
                Control::Chosen,
            ),
            SongField::Groove => (
                labels::MSG_GROOVE_LABEL,
                Allowed::OneOf(grooves),
                Control::Chosen,
            ),
            SongField::Genre => (
                labels::MSG_GENRE_LABEL,
                Allowed::OneOf(genres),
                Control::Chosen,
            ),
            SongField::Subgenre => (
                labels::MSG_SUBGENRE_LABEL,
                Allowed::OneOf(subgenres),
                Control::Chosen,
            ),
            SongField::LiveResponsiveness => (
                labels::MSG_LIVE_RESPONSIVENESS_LABEL,
                Allowed::OneOf(responses),
                Control::Chosen,
            ),
            SongField::PreviewInstrument => (
                labels::MSG_PREVIEW_INSTRUMENT_LABEL,
                Allowed::OneOf(tracks),
                Control::Chosen,
            ),
            SongField::Visualizer => (
                labels::MSG_VISUALIZER_LABEL,
                Allowed::OneOf(visualizers),
                Control::Chosen,
            ),
        };
        Row {
            label,
            value: self.value(),
            allowed,
            control,
            format: self.format(),
            shown: Shown::Always,
            locked: None,
            above: None,
        }
    }
}

/// Choices of words written alike in a fixed list, in its order.
fn listed(words: &[&str], names: Names) -> Vec<Choice> {
    words.iter().map(|word| choice_of(word, names)).collect()
}

fn time_signatures(_song: &Song, _around: &SongSurroundings<'_>) -> Vec<Choice> {
    listed(TIME_SIGNATURE_CHOICES, Names::AsWritten)
}

fn entry_sizes(_song: &Song, _around: &SongSurroundings<'_>) -> Vec<Choice> {
    listed(STEP_SIZE_CHOICES, Names::AsWritten)
}

fn scales(_song: &Song, around: &SongSurroundings<'_>) -> Vec<Choice> {
    let scales = around.set.items(Section::SCALES);
    let names: Vec<String> = scales.iter().map(|(name, _)| name.clone()).collect();
    plain_choices(&names)
}

/// The factory grooves, then the set's own.
fn grooves(_song: &Song, around: &SongSurroundings<'_>) -> Vec<Choice> {
    let mut names: Vec<String> = FACTORY_GROOVE_NAMES
        .iter()
        .map(|name| name.to_string())
        .collect();
    for (name, _) in around.set.items(Section::GROOVES) {
        names.push(name.clone());
    }
    plain_choices(&names)
}

fn genres(_song: &Song, _around: &SongSurroundings<'_>) -> Vec<Choice> {
    listed(GENRES, Names::AsWritten)
}

/// The subgenres of the song's genre; none where it names no genre or one with none.
fn subgenres(song: &Song, _around: &SongSurroundings<'_>) -> Vec<Choice> {
    let genre = song.genre();
    let found = SUBGENRES
        .iter()
        .find(|(found, _)| Some(*found) == genre.as_deref());
    listed(
        found.map_or(&[], |(_, subgenres)| subgenres),
        Names::AsWritten,
    )
}

fn responses(_song: &Song, _around: &SongSurroundings<'_>) -> Vec<Choice> {
    listed(
        LIVE_RESPONSIVENESSES,
        Names::Named(shown_name_of::<LiveResponsiveness>),
    )
}

fn tracks(song: &Song, _around: &SongSurroundings<'_>) -> Vec<Choice> {
    let names: Vec<String> = song.track_names().into_iter().map(str::to_string).collect();
    plain_choices(&names)
}

fn visualizers(_song: &Song, _around: &SongSurroundings<'_>) -> Vec<Choice> {
    listed(VISUALIZER_NAMES, Names::Named(shown_name_of::<Visualizer>))
}
