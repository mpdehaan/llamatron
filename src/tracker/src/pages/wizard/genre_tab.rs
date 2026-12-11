// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Genre tab: the genre and subgenre, the scale and key, the tempo and the song's name, in two
//! columns.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::described::HasSettings;
use llamatron_model::schema::tables::limits::{MAX_TEMPO, MIN_TEMPO};
use llamatron_model::values::scale::ScaleType;
use llamatron_model::values::tables::note::ROOT_NAMES;
use llamatron_music_theory::numeral::KeyScale;
use llamatron_song_writing::chart::TempoAndKey;
use llamatron_song_writing::choices::{KEY, SCALE, TEMPO};
use llamatron_song_writing::genres::{presets_of, SUBGENRES};

use super::names::from;
use super::SharedState;
use crate::fields::field::{ChoiceField, Clearing, Edit, Field, NumberField};
use crate::fields::marked_choice::MarkedChoice;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::prelude::*;

/// The lines the right column leaves above its first field, beside the left column's heading and the blank line
/// under it.
const LINES_BESIDE_HEADING: usize = 2;

/// What the Genre tab shows: the page's state, the frame the subgenre draws for the key, the scale it draws, and the
/// song's name.
pub(super) struct GenreTabInputs<'a> {
    pub(super) state: &'a SharedState,
    pub(super) drawn_key: TempoAndKey,
    pub(super) drawn_scale: KeyScale,
    pub(super) name: &'a str,
}

/// Every genre the wizard writes, in the order its subgenres are registered.
fn genre_names() -> Vec<String> {
    let mut genres: Vec<String> = Vec::new();
    for subgenre in SUBGENRES {
        if !genres.iter().any(|genre| genre == subgenre.genre) {
            genres.push(subgenre.genre.to_string());
        }
    }
    genres
}

/// The subgenres of a genre the wizard writes, in their registered order.
fn subgenre_names(genre: &str) -> Vec<String> {
    let mut names = Vec::new();
    for subgenre in SUBGENRES.iter().filter(|subgenre| subgenre.genre == genre) {
        names.push(subgenre.name.to_string());
    }
    names
}

fn choose_genre(state: &SharedState, edit: &Edit) {
    let Edit::Choice(chosen) = edit else { return };
    let first = SUBGENRES.iter().find(|subgenre| subgenre.genre == chosen);
    let Some(first) = first else { return };
    let current = state.borrow().choices().subgenre().genre;
    if current != chosen {
        state.borrow_mut().set_subgenre(first);
    }
}

fn choose_subgenre(state: &SharedState, edit: &Edit) {
    let Edit::Choice(chosen) = edit else { return };
    let genre = state.borrow().choices().subgenre().genre;
    if let Some(presets) = presets_of(genre, chosen) {
        state.borrow_mut().set_subgenre(presets);
    }
}

fn genre_field(state: &SharedState) -> Field {
    let genre = state.borrow().choices().subgenre().genre;
    let changed = state.clone();
    Field::choice(ChoiceField {
        label: labels::MSG_GENRE_LABEL,
        choices: genre_names(),
        current: genre,
        ..ChoiceField::default()
    })
    .on_change(move |_, edit| choose_genre(&changed, edit))
}

fn subgenre_field(state: &SharedState) -> Field {
    let subgenre = state.borrow().choices().subgenre();
    let changed = state.clone();
    Field::choice(ChoiceField {
        label: labels::MSG_SUBGENRE_LABEL,
        choices: subgenre_names(subgenre.genre),
        current: subgenre.name,
        ..ChoiceField::default()
    })
    .on_change(move |_, edit| choose_subgenre(&changed, edit))
}

/// Every scale of seven notes, whatever the subgenre's (SW20), the one the subgenre draws for this take marked.
fn scale_field(view: &GenreTabInputs<'_>) -> Field {
    let choices = view.state.borrow().choices().clone();
    let values = ScaleType::seven_note_types()
        .iter()
        .map(|scale| (scale.file_name(), ScaleType::shown_name_of(&scale.file_name())))
        .collect();
    let changed = view.state.clone();
    let cleared = view.state.clone();
    MarkedChoice {
        label: labels::MSG_SCALE_LABEL,
        above: InheritedFrom::Subgenre,
        given: view.drawn_scale.kind().to_string(),
        given_name: ScaleType::shown_name_of(view.drawn_scale.kind()),
        chosen: choices.scale().map(|scale| scale.file_name()),
        values,
    }
    .field()
    .on_change(move |_, edit| choose_scale(&changed, edit))
    .on_clear(move |_| cleared.borrow_mut().change(|choices| choices.set(&SCALE, None)))
}

fn choose_scale(state: &SharedState, edit: &Edit) {
    let Edit::Choice(chosen) = edit else { return };
    let scale =
        ScaleType::seven_note_types().into_iter().find(|scale| scale.file_name() == *chosen);
    if let Some(scale) = scale {
        state.borrow_mut().change(|choices| choices.set(&SCALE, Some(scale.file_name())));
    }
}

fn choose_key(state: &SharedState, edit: &Edit) {
    let Edit::Choice(chosen) = edit else { return };
    let root = ROOT_NAMES.iter().copied().find(|root| root == chosen);
    if root.is_some() {
        state.borrow_mut().change(|choices| choices.set(&KEY, root));
    }
}

fn choose_tempo(state: &SharedState, edit: &Edit) {
    if let Edit::Number(tempo) = edit {
        state.borrow_mut().change(|choices| choices.set(&TEMPO, Some(*tempo)));
    }
}

fn key_field(view: &GenreTabInputs<'_>) -> Field {
    let chosen = view.state.borrow().choices().own(&KEY);
    let values = ROOT_NAMES.iter().map(|root| (root.to_string(), root.to_string())).collect();
    let changed = view.state.clone();
    let cleared = view.state.clone();
    MarkedChoice {
        label: labels::MSG_WIZARD_KEY_LABEL,
        above: InheritedFrom::Subgenre,
        given: view.drawn_key.key.to_string(),
        given_name: view.drawn_key.key.to_string(),
        chosen: chosen.map(str::to_string),
        values,
    }
    .field()
    .on_change(move |_, edit| choose_key(&changed, edit))
    .on_clear(move |_| cleared.borrow_mut().change(|choices| choices.set(&KEY, None)))
}

fn tempo_field(view: &GenreTabInputs<'_>) -> Field {
    let choices = view.state.borrow().choices().clone();
    let band = &choices.subgenre().tempo;
    let range = named(
        labels::MSG_WIZARD_TEMPO_RANGE,
        &[(fill::LOWEST, band.slowest.into()), (fill::HIGHEST, band.fastest.into())],
    );
    let drawn = view.drawn_key.tempo;
    let tempo = choices.own(&TEMPO);
    let shown = tempo.is_none().then(|| from(InheritedFrom::Subgenre, &drawn.to_string()));
    let changed = view.state.clone();
    let cleared = view.state.clone();
    Field::number(NumberField {
        label: labels::MSG_TEMPO_LABEL,
        number: Some(tempo.unwrap_or(drawn)),
        lowest: Some(MIN_TEMPO),
        highest: Some(MAX_TEMPO),
        start: drawn,
        shown,
        ..NumberField::default()
    })
    .with_clear(Clearing::Reset)
    .with_remark(&range)
    .on_change(move |_, edit| choose_tempo(&changed, edit))
    .on_clear(move |_| cleared.borrow_mut().change(|choices| choices.set(&TEMPO, None)))
}

/// The tab, its fields in two columns: what decides the music's style and key, then its tempo and the song's name.
pub(super) fn genre_tab(view: &GenreTabInputs<'_>) -> FieldTab {
    let style = vec![
        genre_field(view.state),
        subgenre_field(view.state),
        scale_field(view),
        key_field(view),
    ];
    let mut song = TabColumn::new(None, vec![tempo_field(view), Field::name(view.name)]);
    song.blank_lines_above = LINES_BESIDE_HEADING;
    FieldTab::new(
        labels::MSG_WIZARD_GENRE_TAB,
        vec![TabColumn::panel(labels::MSG_WIZARD_GENRE_HEADING, style), song],
    )
}
