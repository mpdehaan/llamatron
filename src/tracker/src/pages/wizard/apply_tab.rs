// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Apply tab: a summary of the song to read, and Apply, which adds the song to the set as one undo
//! step and shows it on Arrange.

use llamatron_names::file_format::ScaleKind;
use llamatron_names::fill;
use llamatron_strings::{labels, legends, messages, named};
use llamatron_wizard::chart::Chart;
use llamatron_wizard::make_song;

use super::SharedChoices;
use crate::fields::field::Field;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::music::scales::scale_label;
use crate::page_core::app::App;
use crate::pages::arrange::arrange_page::ArrangePage;

/// What the Apply tab sums up: the choices, the chart written from them, and the song's name.
pub(super) struct ApplyView<'a> {
    pub(super) choices: &'a SharedChoices,
    pub(super) chart: &'a Chart,
    pub(super) name: &'a str,
}

fn key_text(chart: &Chart) -> String {
    let kind = scale_label(ScaleKind::MAJOR);
    named(
        labels::MSG_WIZARD_KEY_SHOWN,
        &[
            (fill::ROOT, chart.frame.key.into()),
            (fill::KIND, kind.as_str().into()),
        ],
    )
}

/// The song's sections in order, each by its kind alone, so that a whole form fits the tab's line.
fn form_text(chart: &Chart) -> String {
    let kinds: Vec<&str> = chart
        .sections
        .iter()
        .map(|section| section.part.section_kind())
        .collect();
    kinds.join(labels::MSG_WIZARD_FORM_JOIN)
}

fn summary(view: &ApplyView<'_>) -> Vec<Field> {
    let chart = view.chart;
    vec![
        Field::fixed(labels::MSG_NAME_LABEL, view.name),
        Field::fixed(labels::MSG_GENRE_LABEL, chart.subgenre.genre),
        Field::fixed(labels::MSG_SUBGENRE_LABEL, chart.subgenre.name),
        Field::fixed(labels::MSG_WIZARD_KEY_LABEL, &key_text(chart)),
        Field::fixed(labels::MSG_TEMPO_LABEL, &chart.frame.tempo.to_string()),
        Field::fixed(labels::MSG_WIZARD_FORM_LABEL, &form_text(chart)),
    ]
}

/// Adds the song to the set in one change, which is one undo step, makes it the current song and shows Arrange.
fn apply(app: &mut App, choices: &SharedChoices) {
    let choices = choices.borrow();
    let name = choices.song_name(app.document.setlist());
    let made = make_song(app.document.setlist(), &choices.as_wizard_choices(), &name);
    match made {
        Ok(setlist) => {
            app.document.change_set(|held| *held = setlist);
            app.document.select_song(&name);
            app.replace_page(Box::new(ArrangePage::new()));
            app.say(&named(
                messages::MSG_WIZARD_SONG_ADDED,
                &[(fill::NAME, name.as_str().into())],
            ));
        }
        Err(problem) => app.refuse(&problem),
    }
}

fn apply_button(choices: &SharedChoices) -> Field {
    let pressed = choices.clone();
    Field::button(labels::MSG_WIZARD_APPLY_BUTTON, "", legends::MSG_APPLY_WHAT)
        .on_press(move |app| apply(app, &pressed))
}

/// The tab: the summary, then Apply under it.
pub(super) fn apply_tab(view: &ApplyView<'_>) -> Tab {
    Tab::new(
        labels::MSG_WIZARD_APPLY_TAB,
        vec![
            TabColumn::new(None, summary(view)),
            TabColumn::footer_row(vec![apply_button(view.choices)]),
        ],
    )
}
