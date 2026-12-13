// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Apply tab: a summary of the song to read, its sections and each player's sound, and Apply, which
//! adds the song to the set as one undo step and shows it on Arrange.

use llamatron_core::editing::word::ClosedSet;
use llamatron_model::values::scale::ScaleType;
use llamatron_song_writing::chart::Chart;
use llamatron_song_writing::make_song;
use llamatron_strings::{legends, messages};

use super::SharedState;
use crate::fields::field::Field;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::pages::arrange::arrange_page::ArrangePage;
use crate::pages::set::instrument::gm_sounds::gm_sound_text;
use crate::pages::wizard::form_tab::song_time;
use crate::prelude::*;

/// What the Apply tab sums up: the page's state, the chart written from its choices, and the song's name.
pub(super) struct ApplyTabInputs<'a> {
    pub(super) state: &'a SharedState,
    pub(super) chart: &'a Chart,
    pub(super) name: &'a str,
}

fn key_text(chart: &Chart) -> String {
    let kind = ScaleType::shown_name_of(&chart.frame.scale_kind());
    named(
        labels::MSG_WIZARD_KEY_SHOWN,
        &[(fill::ROOT, chart.frame.key.into()), (fill::KIND, kind.as_str().into())],
    )
}

/// The song's sections in order, each by its kind alone, so that a whole form fits the tab's line.
fn form_text(chart: &Chart) -> String {
    let kinds: Vec<&str> = chart.sections.iter().map(|section| section.part.word()).collect();
    kinds.join(labels::MSG_WIZARD_FORM_SPACE_JOIN)
}

/// Each player and its sound, a line each, the first under the Band label.
fn band_fields(chart: &Chart) -> Vec<Field> {
    let mut fields = Vec::new();
    for (place, member) in chart.band.iter().enumerate() {
        let sound = gm_sound_text(member.sound);
        let shown = named(
            labels::MSG_WIZARD_PLAYER_SOUND,
            &[(fill::NAME, member.style.track.into()), (fill::SOUND, sound.as_str().into())],
        );
        let label = if place == 0 { labels::MSG_WIZARD_BAND_LABEL } else { "" };
        fields.push(Field::fixed(label, &shown));
    }
    fields
}

fn summary(view: &ApplyTabInputs<'_>) -> Vec<Field> {
    let chart = view.chart;
    let genre = named(
        labels::MSG_WIZARD_GENRE_SHOWN,
        &[(fill::NAME, chart.subgenre.genre.into()), (fill::KIND, chart.subgenre.name.into())],
    );
    let mut fields = vec![
        Field::fixed(labels::MSG_WIZARD_SONG_LABEL, view.name),
        Field::fixed(labels::MSG_GENRE_LABEL, &genre),
        Field::fixed(labels::MSG_WIZARD_KEY_LABEL, &key_text(chart)),
        Field::fixed(labels::MSG_TEMPO_LABEL, &chart.frame.tempo.to_string()),
        Field::fixed(labels::MSG_WIZARD_LENGTH_LABEL, &song_time(chart)),
        Field::fixed(labels::MSG_WIZARD_FORM_LABEL, &form_text(chart)),
    ];
    fields.extend(band_fields(chart));
    fields
}

/// Adds the song to the set in one change, which is one undo step, makes it the current song and shows Arrange.
fn apply(app: &mut App, state: &SharedState) {
    let (name, choices) = {
        let state = state.borrow();
        (state.song_name(app.session.document.setlist()), state.choices().clone())
    };
    let made = make_song(app.session.document.setlist(), &choices, &name);
    match made {
        Ok(setlist) => {
            app.session.document.change_set(|held| *held = setlist);
            app.session.document.select_song(&name);
            app.replace_page(Box::new(ArrangePage::new()));
            app.say(&named(messages::MSG_WIZARD_SONG_ADDED, &[(fill::NAME, name.as_str().into())]));
        }
        Err(problem) => app.refuse(&problem),
    }
}

fn apply_button(state: &SharedState) -> Field {
    let pressed = state.clone();
    Field::button(labels::MSG_WIZARD_APPLY_BUTTON, "", legends::MSG_APPLY_WHAT)
        .on_press(move |app| apply(app, &pressed))
}

/// The tab: the summary, then Apply under it, with what it does.
pub(super) fn apply_tab(view: &ApplyTabInputs<'_>) -> FieldTab {
    let button = TabColumn::footer_row(vec![apply_button(view.state)])
        .with_remarks(vec![labels::MSG_WIZARD_APPLY_REMARK.to_string()]);
    FieldTab::new(
        labels::MSG_WIZARD_APPLY_TAB,
        vec![TabColumn::panel(labels::MSG_WIZARD_APPLY_HEADING, summary(view)), button],
    )
}
