// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A returning verse's Change and Second change fields on the song wizard's Form tab (245 A): how the verse's notes
//! change as it returns, the wizard's draw until a person picks another, Bksp giving it back. Half its length is not
//! offered, since a verse's Bars field makes its length.

use llamatron_strings::labels;
use llamatron_wizard::chart::{Chart, Part, Section};
use llamatron_wizard::returns::{ChosenChanges, SecondChange, VerseChange, PICKED_CHANGES};

use super::marked_choice::MarkedChoice;
use super::SharedState;
use crate::fields::field::{Edit, Field};
use crate::widgets::controls::from_above::Above;

fn change_name(change: VerseChange) -> String {
    match change {
        VerseChange::NewPickups => labels::MSG_WIZARD_CHANGE_PICKUPS,
        VerseChange::SplitNote => labels::MSG_WIZARD_CHANGE_SPLIT,
        VerseChange::JoinedNotes => labels::MSG_WIZARD_CHANGE_JOINED,
        VerseChange::Fills => labels::MSG_WIZARD_CHANGE_FILLS,
        VerseChange::HalfLength => labels::MSG_WIZARD_CHANGE_HALF,
    }
    .to_string()
}

fn second_name(second: SecondChange) -> String {
    match second {
        SecondChange::Also(change) => change_name(change),
        SecondChange::Nothing => labels::MSG_WIZARD_CHANGE_NONE.to_string(),
    }
}

/// The second changes a person picks among: none, then each change.
fn second_choices() -> Vec<SecondChange> {
    let mut choices = vec![SecondChange::Nothing];
    choices.extend(
        PICKED_CHANGES
            .iter()
            .map(|change| SecondChange::Also(*change)),
    );
    choices
}

/// The section at a place and the state its changes are kept in.
#[derive(Clone)]
struct ReturningVerse {
    state: SharedState,
    place: usize,
}

impl ReturningVerse {
    fn keep(&self, keep: impl FnOnce(&mut ChosenChanges)) {
        self.state
            .borrow_mut()
            .change_section(self.place, |own| keep(&mut own.changes));
    }

    fn choose_first(&self, edit: &Edit) {
        let Edit::Choice(chosen) = edit else { return };
        let picked = PICKED_CHANGES
            .iter()
            .copied()
            .find(|change| change_name(*change) == *chosen);
        self.keep(|changes| changes.first = picked);
    }

    fn choose_second(&self, edit: &Edit) {
        let Edit::Choice(chosen) = edit else { return };
        let picked = second_choices()
            .into_iter()
            .find(|second| second_name(*second) == *chosen);
        self.keep(|changes| changes.second = picked);
    }

    fn give_back_first(&self) {
        self.keep(|changes| changes.first = None);
    }

    fn give_back_second(&self) {
        self.keep(|changes| changes.second = None);
    }
}

/// Whether a section is a verse that returns with its notes changed: a verse after the first, in a song whose main
/// tune is not the verse's, since that tune's hook never changes.
fn returns_changed(chart: &Chart, section: &Section) -> bool {
    let main_tune_part = chart.chorus.as_ref().map(|tune| tune.part);
    section.part == Part::Verse && section.number > 1 && main_tune_part != Some(Part::Verse)
}

/// The person's changes for the section at a place, as kept in the form.
fn chosen_changes(state: &SharedState, place: usize) -> ChosenChanges {
    let choices = state.borrow().choices().clone();
    let own = choices
        .form()
        .and_then(|form| form.get(place).map(|own| own.changes));
    own.unwrap_or_default()
}

fn first_field(verse: &ReturningVerse, drawn: &[VerseChange], chosen: ChosenChanges) -> Field {
    let given = drawn.first().copied().unwrap_or(VerseChange::NewPickups);
    let values = PICKED_CHANGES
        .iter()
        .map(|change| (change_name(*change), change_name(*change)))
        .collect();
    let changed = verse.clone();
    let cleared = verse.clone();
    MarkedChoice {
        label: labels::MSG_WIZARD_CHANGE_LABEL,
        above: Above::Subgenre,
        given: change_name(given),
        given_name: change_name(given),
        chosen: chosen.first.map(change_name),
        values,
    }
    .field()
    .on_change(move |_, edit| changed.choose_first(edit))
    .on_clear(move |_| cleared.give_back_first())
}

fn second_field(verse: &ReturningVerse, drawn: &[VerseChange], chosen: ChosenChanges) -> Field {
    let given = drawn
        .get(1)
        .map_or(SecondChange::Nothing, |change| SecondChange::Also(*change));
    let values = second_choices()
        .into_iter()
        .map(|second| (second_name(second), second_name(second)))
        .collect();
    let changed = verse.clone();
    let cleared = verse.clone();
    MarkedChoice {
        label: labels::MSG_WIZARD_SECOND_CHANGE_LABEL,
        above: Above::Subgenre,
        given: second_name(given),
        given_name: second_name(given),
        chosen: chosen.second.map(second_name),
        values,
    }
    .field()
    .on_change(move |_, edit| changed.choose_second(edit))
    .on_clear(move |_| cleared.give_back_second())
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
    let chosen = chosen_changes(state, place);
    let verse = ReturningVerse {
        state: state.clone(),
        place,
    };
    vec![
        first_field(&verse, drawn, chosen),
        second_field(&verse, drawn, chosen),
    ]
}
