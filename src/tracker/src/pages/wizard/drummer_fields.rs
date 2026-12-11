// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drummer's choices on the song wizard's Drums panel (233 A): the grid the band and drums play on, the swing,
//! the drummer's feel and how the drummer fills, each the subgenre's until a person picks another, Bksp giving it back.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::word::ClosedSet;
use llamatron_song_writing::chart::Chart;
use llamatron_song_writing::choices::drummer::{FEEL, FILLS, GRID, SWING};

use super::SharedState;
use crate::fields::field::Field;
use crate::fields::marked_choice::MarkedChoice;

/// One of the drummer's choices, the subgenre's marked first.
fn drummer_field<W: ClosedSet>(
    state: &SharedState,
    setting: &'static SettingDeclaration<ChoiceKind<W>>,
    given: W,
) -> Field {
    let chosen = state.borrow().choices().drummer().own(setting);
    let changed = state.clone();
    MarkedChoice::of_set(setting, InheritedFrom::Subgenre, (given, chosen), W::ALL).writing(
        move |value| {
            changed.borrow_mut().change(|choices| choices.drummer_mut().set(setting, value));
        },
    )
}

/// The Drums panel's fields: the grid, the swing, the feel and the fills.
pub(super) fn drummer_fields(state: &SharedState, chart: &Chart) -> Vec<Field> {
    let subgenre = chart.subgenre;
    vec![
        drummer_field(state, &GRID, subgenre.grid),
        drummer_field(state, &SWING, subgenre.swing),
        drummer_field(state, &FEEL, subgenre.drums.feel),
        drummer_field(state, &FILLS, subgenre.drums.fills),
    ]
}
