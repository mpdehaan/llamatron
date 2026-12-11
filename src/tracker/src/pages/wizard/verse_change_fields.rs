// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A returning verse's Change and Second change fields on the song wizard's Form tab (245 A): how the verse's notes
//! change as it returns, the wizard's draw until a person picks another, Bksp giving it back. Half its length is not
//! offered, since a verse's Bars field makes its length.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::word::ClosedSet;
use llamatron_song_writing::chart::{Chart, Section, SectionKind};
use llamatron_song_writing::choices::section::{CHANGE, SECOND_CHANGE};
use llamatron_song_writing::returns::{SecondChange, VerseChange, PICKED_CHANGES};

use super::SharedState;
use crate::fields::field::Field;
use crate::fields::marked_choice::MarkedChoice;

/// Whether a section is a verse that returns with its notes changed: a verse after the first, in a song whose main
/// tune is not the verse's, since that tune's hook never changes.
fn returns_changed(chart: &Chart, section: &Section) -> bool {
    let main_tune_part = chart.chorus.as_ref().map(|tune| tune.part);
    section.part == SectionKind::Verse
        && section.number > 1
        && main_tune_part != Some(SectionKind::Verse)
}

/// One of a returning verse's changes at a place, the wizard's draw marked first.
fn change_field<W: ClosedSet>(
    state: &SharedState,
    (place, setting): (usize, &'static SettingDeclaration<ChoiceKind<W>>),
    given: W,
    offered: &[W],
) -> Field {
    let choices = state.borrow().choices().clone();
    let own = choices.form().and_then(|form| form.get(place)).and_then(|own| own.own(setting));
    let changed = state.clone();
    MarkedChoice::of_set(setting, InheritedFrom::Subgenre, (given, own), offered).writing(
        move |value| changed.borrow_mut().change_section(place, |own| own.set(setting, value)),
    )
}

/// The Change and Second change fields of the section at a place, where it is a verse that returns changed.
pub(super) fn verse_change_fields(state: &SharedState, chart: &Chart, place: usize) -> Vec<Field> {
    let Some(section) = chart.sections.get(place) else {
        return Vec::new();
    };
    if !returns_changed(chart, section) {
        return Vec::new();
    }
    let drawn = chart.verse_returns.drawn_of_verse(section.number);
    let first = drawn.first().copied().unwrap_or(VerseChange::NewPickups);
    let second = drawn.get(1).map_or(SecondChange::Nothing, |change| SecondChange::Also(*change));
    vec![
        change_field(state, (place, &CHANGE), first, &PICKED_CHANGES),
        change_field(state, (place, &SECOND_CHANGE), second, SecondChange::ALL),
    ]
}
