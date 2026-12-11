// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section's joins on the song wizard's Form tab: Enters with (252 A), how the band crosses into the section, the
//! fill the join asks for until a person picks another, Bksp giving it back, which the song's first section has none
//! of; and Fades, whether the section fades in or out.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_song_writing::chart::{Chart, Fade};
use llamatron_song_writing::choices::section::{ENTERS, FADE};
use llamatron_song_writing::writing::fills::SectionEntry;
use llamatron_song_writing::writing::subgenre_entry;

use super::SharedState;
use crate::fields::field::{ChoiceField, Edit, Field};
use crate::fields::marked_choice::MarkedChoice;

/// The Enters with field of the section at a place, where a section comes before it.
pub(super) fn entry_field(state: &SharedState, chart: &Chart, place: usize) -> Option<Field> {
    let given = subgenre_entry(chart, place)?;
    let chosen = chart.sections.get(place)?.enters;
    let changed = state.clone();
    let field =
        MarkedChoice::of_set(&ENTERS, InheritedFrom::Energy, (given, chosen), SectionEntry::ALL)
            .writing(move |entry| {
                changed.borrow_mut().change_section(place, |own| own.set(&ENTERS, entry));
            });
    Some(field)
}

/// The fade a person picked, by its name, kept on the section at a place.
fn choose_fade(state: &SharedState, place: usize, edit: &Edit) {
    let Edit::Choice(chosen) = edit else { return };
    if let Some(picked) = Fade::from_word(chosen) {
        state.borrow_mut().change_section(place, |own| own.set(&FADE, Some(picked)));
    }
}

/// The Fades field of the section at a place.
pub(super) fn fade_field(state: &SharedState, chart: &Chart, place: usize) -> Option<Field> {
    let fade = chart.sections.get(place)?.fade;
    let changed = state.clone();
    let field = Field::choice(ChoiceField {
        label: FADE.label(),
        choices: Fade::WORDS.iter().map(|word| word.to_string()).collect(),
        current: fade.word(),
        ..ChoiceField::default()
    })
    .on_change(move |_, edit| choose_fade(&changed, place, edit));
    Some(field)
}
