// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's choices on the song wizard's Form tab (233 A): the kind of song, whether the last chorus rises a whole
//! step, and the four strengths of contrast between verse and chorus, each the subgenre's until a person picks another,
//! Bksp giving it back.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::word::ClosedSet;
use llamatron_song_writing::chart::Chart;
use llamatron_song_writing::choices::{
    ChosenLift, BAND, BUSYNESS, HEIGHT, KEY_CHANGE, KIND, LONG_NOTES,
};
use llamatron_song_writing::contrast::Strength;
use llamatron_song_writing::song_kind::SongKind;

use super::SharedState;
use crate::fields::field::Field;
use crate::fields::marked_choice::MarkedChoice;

/// A choice of the song's among the values offered, the subgenre's marked first.
fn song_choice_field<W: ClosedSet>(
    state: &SharedState,
    setting: &'static SettingDeclaration<ChoiceKind<W>>,
    given: W,
    offered: &[W],
) -> Field {
    let chosen = state.borrow().choices().own(setting);
    let changed = state.clone();
    MarkedChoice::of_set(setting, InheritedFrom::Subgenre, (given, chosen), offered)
        .writing(move |value| changed.borrow_mut().change(|choices| choices.set(setting, value)))
}

/// The song panel's fields for the kind of song, the key change and the four strengths of contrast.
pub(super) fn song_choice_fields(state: &SharedState, chart: &Chart) -> Vec<Field> {
    let kinds: Vec<SongKind> =
        chart.subgenre.kinds.entries().iter().map(|share| share.value).collect();
    let given = chart.subgenre.contrast;
    vec![
        song_choice_field(state, &KIND, chart.subgenre_draws.kind, &kinds),
        song_choice_field(state, &KEY_CHANGE, chart.subgenre_draws.key_change, ChosenLift::ALL),
        song_choice_field(state, &HEIGHT, given.height, Strength::ALL),
        song_choice_field(state, &BUSYNESS, given.busyness, Strength::ALL),
        song_choice_field(state, &LONG_NOTES, given.long_notes, Strength::ALL),
        song_choice_field(state, &BAND, given.band, Strength::ALL),
    ]
}
