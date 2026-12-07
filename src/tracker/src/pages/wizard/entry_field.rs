// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section's joins on the song wizard's Form tab: Enters with (252 A), how the band crosses into the section, the
//! fill the join asks for until a person picks another, Bksp giving it back, which the song's first section has none
//! of; and Fades, whether the section fades in or out.

use llamatron_strings::labels;
use llamatron_wizard::chart::{Chart, Fade, FADES};
use llamatron_wizard::writing::fills::{Entry, ENTRIES};
use llamatron_wizard::writing::subgenre_entry;

use super::marked_choice::MarkedChoice;
use super::SharedState;
use crate::fields::field::{ChoiceField, Edit, Field};
use crate::widgets::controls::from_above::Above;

fn entry_name(entry: Entry) -> String {
    match entry {
        Entry::StraightIn => labels::MSG_WIZARD_ENTRY_STRAIGHT_IN,
        Entry::OneBeatFill => labels::MSG_WIZARD_ENTRY_ONE_BEAT,
        Entry::TwoBeatFill => labels::MSG_WIZARD_ENTRY_TWO_BEAT,
        Entry::OneBarFill => labels::MSG_WIZARD_ENTRY_ONE_BAR,
        Entry::Stop => labels::MSG_WIZARD_ENTRY_STOP,
        Entry::Build => labels::MSG_WIZARD_ENTRY_BUILD,
    }
    .to_string()
}

/// The entry a person picked, by its name, kept on the section at a place.
fn choose_entry(state: &SharedState, place: usize, edit: &Edit) {
    let Edit::Choice(chosen) = edit else { return };
    let picked = ENTRIES
        .iter()
        .copied()
        .find(|entry| entry_name(*entry) == *chosen);
    state
        .borrow_mut()
        .change_section(place, |own| own.enters = picked);
}

/// The section's entry at a place given back to the join.
fn give_back_entry(state: &SharedState, place: usize) {
    state
        .borrow_mut()
        .change_section(place, |own| own.enters = None);
}

/// The Enters with field of the section at a place, where a section comes before it.
pub(super) fn entry_field(state: &SharedState, chart: &Chart, place: usize) -> Option<Field> {
    let given = subgenre_entry(chart, place)?;
    let chosen = chart.sections.get(place)?.enters;
    let values = ENTRIES
        .iter()
        .map(|entry| (entry_name(*entry), entry_name(*entry)))
        .collect();
    let changed = state.clone();
    let cleared = state.clone();
    let field = MarkedChoice {
        label: labels::MSG_WIZARD_ENTERS_WITH_LABEL,
        above: Above::Energy,
        given: entry_name(given),
        given_name: entry_name(given),
        chosen: chosen.map(entry_name),
        values,
    }
    .field()
    .on_change(move |_, edit| choose_entry(&changed, place, edit))
    .on_clear(move |_| give_back_entry(&cleared, place));
    Some(field)
}

fn fade_name(fade: Fade) -> &'static str {
    match fade {
        Fade::Not => labels::MSG_WIZARD_FADE_NONE,
        Fade::In => labels::MSG_WIZARD_FADE_IN,
        Fade::Out => labels::MSG_WIZARD_FADE_OUT,
    }
}

/// The fade a person picked, by its name, kept on the section at a place.
fn choose_fade(state: &SharedState, place: usize, edit: &Edit) {
    let Edit::Choice(chosen) = edit else { return };
    let Some(picked) = FADES
        .iter()
        .copied()
        .find(|fade| fade_name(*fade) == chosen)
    else {
        return;
    };
    state
        .borrow_mut()
        .change_section(place, |own| own.fade = picked);
}

/// The Fades field of the section at a place.
pub(super) fn fade_field(state: &SharedState, chart: &Chart, place: usize) -> Option<Field> {
    let fade = chart.sections.get(place)?.fade;
    let changed = state.clone();
    let field = Field::choice(ChoiceField {
        label: labels::MSG_WIZARD_FADES_LABEL,
        choices: FADES
            .iter()
            .map(|fade| fade_name(*fade).to_string())
            .collect(),
        current: fade_name(fade),
        ..ChoiceField::default()
    })
    .on_change(move |_, edit| choose_fade(&changed, place, edit));
    Some(field)
}
