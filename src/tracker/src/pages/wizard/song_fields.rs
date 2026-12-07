// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's choices on the song wizard's Form tab (233 A): the kind of song, whether the last chorus rises a whole
//! step, and the four strengths of contrast between verse and chorus, each the subgenre's until a person picks another,
//! Bksp giving it back.

use llamatron_strings::labels;
use llamatron_wizard::chart::{Chart, Choices, KeyChanges};
use llamatron_wizard::contrast::{Strength, STRENGTHS};
use llamatron_wizard::song_kind::SongKind;

use super::marked_choice::MarkedChoice;
use super::SharedState;
use crate::fields::field::{Edit, Field};
use crate::widgets::controls::from_above::Above;

/// The choices of whether the last chorus rises.
const KEY_CHANGES: [KeyChanges; 2] = [KeyChanges::Rises, KeyChanges::Kept];

/// Every kind of song, by which a picked kind's name is found; a subgenre offers only its own.
const SONG_KINDS: [SongKind; 8] = [
    SongKind::ContrastingVerseAndChorus,
    SongKind::VerseAndChorusOnOneLoop,
    SongKind::VerseWithRefrain,
    SongKind::TwelveBar,
    SongKind::GrooveAndChant,
    SongKind::BuildAndDrop,
    SongKind::LayersOnATerrace,
    SongKind::Drift,
];

/// What a choice's field shows: its label, the value the subgenre gives, the person's where chosen, and the values
/// offered.
struct SongChoiceView<'a, T> {
    label: &'static str,
    given: T,
    chosen: Option<T>,
    offered: &'a [T],
}

fn kind_name(kind: SongKind) -> String {
    match kind {
        SongKind::ContrastingVerseAndChorus => labels::MSG_WIZARD_KIND_CONTRASTING,
        SongKind::VerseAndChorusOnOneLoop => labels::MSG_WIZARD_KIND_ONE_LOOP,
        SongKind::VerseWithRefrain => labels::MSG_WIZARD_KIND_REFRAIN,
        SongKind::TwelveBar => labels::MSG_WIZARD_KIND_TWELVE_BAR,
        SongKind::GrooveAndChant => labels::MSG_WIZARD_KIND_GROOVE,
        SongKind::BuildAndDrop => labels::MSG_WIZARD_KIND_BUILD_AND_DROP,
        SongKind::LayersOnATerrace => labels::MSG_WIZARD_KIND_TERRACE,
        SongKind::Drift => labels::MSG_WIZARD_KIND_DRIFT,
    }
    .to_string()
}

fn key_change_name(change: KeyChanges) -> String {
    match change {
        KeyChanges::Rises => labels::MSG_WIZARD_KEY_RISES,
        KeyChanges::Kept => labels::MSG_WIZARD_KEY_KEPT,
    }
    .to_string()
}

fn strength_name(strength: Strength) -> String {
    match strength {
        Strength::None => labels::MSG_WIZARD_STRENGTH_NONE,
        Strength::Slight => labels::MSG_WIZARD_STRENGTH_SLIGHT,
        Strength::Clear => labels::MSG_WIZARD_STRENGTH_CLEAR,
        Strength::Strong => labels::MSG_WIZARD_STRENGTH_STRONG,
    }
    .to_string()
}

fn keep_kind(choices: &mut Choices, kind: Option<SongKind>) {
    choices.set_kind(kind);
}

fn keep_key_change(choices: &mut Choices, change: Option<KeyChanges>) {
    choices.set_key_change(change);
}

fn keep_height(choices: &mut Choices, strength: Option<Strength>) {
    let mut contrast = choices.contrast_choice();
    contrast.height = strength;
    choices.set_contrast_choice(contrast);
}

fn keep_busyness(choices: &mut Choices, strength: Option<Strength>) {
    let mut contrast = choices.contrast_choice();
    contrast.busyness = strength;
    choices.set_contrast_choice(contrast);
}

fn keep_long_notes(choices: &mut Choices, strength: Option<Strength>) {
    let mut contrast = choices.contrast_choice();
    contrast.long_notes = strength;
    choices.set_contrast_choice(contrast);
}

fn keep_band(choices: &mut Choices, strength: Option<Strength>) {
    let mut contrast = choices.contrast_choice();
    contrast.band = strength;
    choices.set_contrast_choice(contrast);
}

/// How one of the song's choices is picked: its values, how each is named, and where it is kept.
#[derive(Clone, Copy)]
struct SongPick<T: 'static> {
    values: &'static [T],
    name: fn(T) -> String,
    keep: fn(&mut Choices, Option<T>),
}

impl<T: Copy + PartialEq + 'static> SongPick<T> {
    /// The value a person picked, by its name.
    fn choose(self, state: &SharedState, edit: &Edit) {
        let Edit::Choice(chosen) = edit else { return };
        let name = self.name;
        let picked = self
            .values
            .iter()
            .copied()
            .find(|value| name(*value) == *chosen);
        state.borrow_mut().set_song_choice(self.keep, picked);
    }

    /// The choice given back to the subgenre.
    fn give_back(self, state: &SharedState) {
        state.borrow_mut().set_song_choice::<T>(self.keep, None);
    }

    /// The choice's field, as its view says.
    fn field(self, state: &SharedState, view: &SongChoiceView<'_, T>) -> Field {
        let name = self.name;
        let values = view
            .offered
            .iter()
            .map(|value| (name(*value), name(*value)))
            .collect();
        let changed = state.clone();
        let cleared = state.clone();
        MarkedChoice {
            label: view.label,
            above: Above::Subgenre,
            given: name(view.given),
            given_name: name(view.given),
            chosen: view.chosen.map(name),
            values,
        }
        .field()
        .on_change(move |_, edit| self.choose(&changed, edit))
        .on_clear(move |_| self.give_back(&cleared))
    }
}

/// The kind of song's field, among the subgenre's kinds.
fn kind_field(state: &SharedState, chart: &Chart, chosen: Option<SongKind>) -> Field {
    let offered: Vec<SongKind> = chart
        .subgenre
        .kinds
        .entries()
        .iter()
        .map(|share| share.value)
        .collect();
    let pick = SongPick {
        values: &SONG_KINDS,
        name: kind_name,
        keep: keep_kind,
    };
    let view = SongChoiceView {
        label: labels::MSG_WIZARD_KIND_OF_SONG_LABEL,
        given: chart.subgenre_draws.kind,
        chosen,
        offered: &offered,
    };
    pick.field(state, &view)
}

/// A strength of contrast's field: its label, the subgenre's strength and the person's where chosen.
fn strength_field(
    state: &SharedState,
    label: &'static str,
    keep: fn(&mut Choices, Option<Strength>),
    (given, chosen): (Strength, Option<Strength>),
) -> Field {
    let pick = SongPick {
        values: &STRENGTHS,
        name: strength_name,
        keep,
    };
    let view = SongChoiceView {
        label,
        given,
        chosen,
        offered: &STRENGTHS,
    };
    pick.field(state, &view)
}

/// The key change's field: whether the last chorus rises, the subgenre's draw until a person picks.
fn key_change_field(state: &SharedState, chart: &Chart, chosen: Option<KeyChanges>) -> Field {
    let pick = SongPick {
        values: &KEY_CHANGES,
        name: key_change_name,
        keep: keep_key_change,
    };
    let view = SongChoiceView {
        label: labels::MSG_WIZARD_KEY_CHANGE_LABEL,
        given: chart.subgenre_draws.key_change,
        chosen,
        offered: &KEY_CHANGES,
    };
    pick.field(state, &view)
}

/// The song panel's fields for the kind of song, the key change and the four strengths of contrast.
pub(super) fn song_choice_fields(state: &SharedState, chart: &Chart) -> Vec<Field> {
    let choices = state.borrow().choices().clone();
    let given = chart.subgenre.contrast;
    let chosen = choices.contrast_choice();
    vec![
        kind_field(state, chart, choices.kind()),
        key_change_field(state, chart, choices.key_change()),
        strength_field(
            state,
            labels::MSG_WIZARD_HEIGHT_LABEL,
            keep_height,
            (given.height, chosen.height),
        ),
        strength_field(
            state,
            labels::MSG_WIZARD_BUSYNESS_LABEL,
            keep_busyness,
            (given.busyness, chosen.busyness),
        ),
        strength_field(
            state,
            labels::MSG_WIZARD_LONG_NOTES_LABEL,
            keep_long_notes,
            (given.long_notes, chosen.long_notes),
        ),
        strength_field(
            state,
            labels::MSG_WIZARD_BAND_CONTRAST_LABEL,
            keep_band,
            (given.band, chosen.band),
        ),
    ]
}
