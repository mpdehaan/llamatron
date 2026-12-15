// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Genre tab: the genre and subgenre, the scale and key, the tempo and the song's name, in two
//! columns, the choices drawn from the song's layout.

use super::wizard_ref::{WizardPlace, WizardRef};
use super::SharedState;
use crate::fields::field::Field;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::prelude::*;

/// The lines the right column leaves above its first field, beside the left column's heading and the blank line
/// under it.
const LINES_BESIDE_HEADING: usize = 2;

/// What the Genre tab shows: the page's state and the song's name.
pub(super) struct GenreTabInputs<'a> {
    pub(super) state: &'a SharedState,
    pub(super) name: &'a str,
}

/// The tab, its fields in two columns: what decides the music's style and key, then its tempo, under it the
/// subgenre's range of tempos, and the song's name.
pub(super) fn genre_tab(app: &App, view: &GenreTabInputs<'_>) -> FieldTab {
    let label = labels::MSG_WIZARD_GENRE_TAB;
    let mut tab = WizardRef::at(view.state, WizardPlace::Song).tab(app, label).unwrap_or_default();
    let band = &view.state.borrow().choices().subgenre().tempo;
    let range = named(
        labels::MSG_WIZARD_TEMPO_RANGE,
        &[(fill::LOWEST, band.slowest.into()), (fill::HIGHEST, band.fastest.into())],
    );
    if let [style, song] = tab.columns.as_mut_slice() {
        *style =
            TabColumn::panel(labels::MSG_WIZARD_GENRE_HEADING, std::mem::take(&mut style.fields));
        song.fields = std::mem::take(&mut song.fields)
            .into_iter()
            .map(|tempo| tempo.with_remark(&range))
            .chain([Field::name(view.name)])
            .collect();
        song.blank_lines_above = LINES_BESIDE_HEADING;
    }
    tab
}
