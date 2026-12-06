// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Genre tab: the genre and subgenre, the scale they give, the key, the tempo and the song's name.

use llamatron_model::schema::tables::limits::{MAX_TEMPO, MIN_TEMPO};
use llamatron_model::values::tables::note::ROOT_NAMES;
use llamatron_names::file_format::ScaleKind;
use llamatron_names::fill;
use llamatron_strings::{labels, legends, named};
use llamatron_wizard::chart::Frame;
use llamatron_wizard::genres::{presets_of, SUBGENRES};

use super::SharedChoices;
use crate::fields::field::{ChoiceField, Edit, Field, NumberField};
use crate::fields::pickers::FROM_ABOVE;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::music::scales::scale_label;
use crate::widgets::controls::from_above::{Above, FromAbove};

/// What the Genre tab shows: the choices, the key and tempo the subgenre draws for this take, and the song's name.
pub(super) struct GenreView<'a> {
    pub(super) choices: &'a SharedChoices,
    pub(super) drawn: Frame,
    pub(super) name: &'a str,
}

/// A value the subgenre gives, marked as coming from it.
fn from_subgenre(value: &str) -> String {
    FromAbove {
        value,
        above: Above::Subgenre,
    }
    .shown()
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

fn choose_genre(choices: &SharedChoices, chosen: &str) {
    let first = SUBGENRES.iter().find(|subgenre| subgenre.genre == chosen);
    let Some(first) = first else { return };
    let mut choices = choices.borrow_mut();
    if choices.subgenre().genre != chosen {
        choices.set_subgenre(first);
    }
}

fn choose_subgenre(choices: &SharedChoices, chosen: &str) {
    let genre = choices.borrow().subgenre().genre;
    if let Some(presets) = presets_of(genre, chosen) {
        choices.borrow_mut().set_subgenre(presets);
    }
}

fn genre_field(view: &GenreView<'_>) -> Field {
    let genre = view.choices.borrow().subgenre().genre;
    let changed = view.choices.clone();
    Field::choice(ChoiceField {
        label: labels::MSG_GENRE_LABEL,
        choices: genre_names(),
        current: genre,
        ..ChoiceField::default()
    })
    .on_change(move |_, edit| {
        if let Edit::Choice(chosen) = edit {
            choose_genre(&changed, chosen);
        }
    })
}

fn subgenre_field(view: &GenreView<'_>) -> Field {
    let subgenre = view.choices.borrow().subgenre();
    let changed = view.choices.clone();
    Field::choice(ChoiceField {
        label: labels::MSG_SUBGENRE_LABEL,
        choices: subgenre_names(subgenre.genre),
        current: subgenre.name,
        ..ChoiceField::default()
    })
    .on_change(move |_, edit| {
        if let Edit::Choice(chosen) = edit {
            choose_subgenre(&changed, chosen);
        }
    })
}

/// The scale the wizard writes every song in, which no field changes yet.
fn scale_field() -> Field {
    let scale = scale_label(ScaleKind::MAJOR);
    Field::fixed(labels::MSG_SCALE_LABEL, &from_subgenre(&scale))
}

/// The key's choices: the subgenre's own first, then every root, leaving out the one the subgenre's already is
/// unless a person chose it.
fn key_choices(drawn: &str, chosen: Option<&str>) -> (Vec<String>, Vec<String>) {
    let mut values = vec![FROM_ABOVE.to_string()];
    let mut names = vec![from_subgenre(drawn)];
    for root in ROOT_NAMES {
        if *root == drawn && chosen != Some(drawn) {
            continue;
        }
        values.push(root.to_string());
        names.push(root.to_string());
    }
    (values, names)
}

fn choose_key(choices: &SharedChoices, chosen: &str) {
    let root = ROOT_NAMES.iter().copied().find(|root| *root == chosen);
    if root.is_some() {
        choices.borrow_mut().set_key(root);
    }
}

fn key_field(view: &GenreView<'_>) -> Field {
    let chosen = view.choices.borrow().key();
    let (values, names) = key_choices(view.drawn.key, chosen);
    let shown = match chosen {
        Some(key) => key.to_string(),
        None => from_subgenre(view.drawn.key),
    };
    let changed = view.choices.clone();
    let cleared = view.choices.clone();
    Field::choice(ChoiceField {
        label: labels::MSG_WIZARD_KEY_LABEL,
        choices: values,
        names: Some(names),
        current: chosen.unwrap_or(FROM_ABOVE),
        shown: Some(shown),
        leaves_out: Some(FROM_ABOVE),
        ..ChoiceField::default()
    })
    .with_clear(legends::MSG_FROM_SUBGENRE_WHAT)
    .on_change(move |_, edit| {
        if let Edit::Choice(chosen) = edit {
            choose_key(&changed, chosen);
        }
    })
    .on_clear(move |_| cleared.borrow_mut().set_key(None))
}

fn tempo_field(view: &GenreView<'_>) -> Field {
    let chosen = view.choices.borrow().tempo();
    let subgenre = view.choices.borrow().subgenre();
    let band = &subgenre.tempo;
    let range = named(
        labels::MSG_WIZARD_TEMPO_RANGE,
        &[
            (fill::LOWEST, band.slowest.into()),
            (fill::HIGHEST, band.fastest.into()),
        ],
    );
    let shown = chosen
        .is_none()
        .then(|| from_subgenre(&view.drawn.tempo.to_string()));
    let changed = view.choices.clone();
    let cleared = view.choices.clone();
    Field::number(NumberField {
        label: labels::MSG_TEMPO_LABEL,
        number: Some(chosen.unwrap_or(view.drawn.tempo)),
        lowest: Some(MIN_TEMPO),
        highest: Some(MAX_TEMPO),
        start: view.drawn.tempo,
        shown,
        ..NumberField::default()
    })
    .with_clear(legends::MSG_FROM_SUBGENRE_WHAT)
    .with_remark(&range)
    .on_change(move |_, edit| {
        if let Edit::Number(tempo) = edit {
            changed.borrow_mut().set_tempo(Some(*tempo));
        }
    })
    .on_clear(move |_| cleared.borrow_mut().set_tempo(None))
}

/// The tab, its fields in two columns: what decides the music's style and key, then its tempo and the song's name.
pub(super) fn genre_tab(view: &GenreView<'_>) -> Tab {
    let style = vec![
        genre_field(view),
        subgenre_field(view),
        scale_field(),
        key_field(view),
    ];
    let song = vec![tempo_field(view), Field::name(view.name)];
    Tab::new(
        labels::MSG_WIZARD_GENRE_TAB,
        vec![TabColumn::new(None, style), TabColumn::new(None, song)],
    )
}
