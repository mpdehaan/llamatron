// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of the rows view's rows, by the kind of row: each binding and the act it makes, which the session makes.

use llamatron_model::file::constants::file_format::{PatternRowWords, CC_ROWS};
use llamatron_model::schema::tables::pattern_rows::MIN_DEGREE;
use llamatron_session::document::settings::shown_octave;
use llamatron_session::music::keyswitches::slot_of_row;
use llamatron_session::pattern_page::rows::edits::{
    RowAct, RowCell, RowEdit, RowInput, RowKeys, RowKind,
};
use llamatron_session::pattern_page::rows::RowName;
use llamatron_strings::legends;

use super::DIGIT_KEYS;
use crate::keybindings::{self as bindings, KeyClass};
use crate::keys::shown::{in_order, keys_of, KeyItem};
use crate::prelude::*;

/// A key of a kind of row: its binding, the act it makes, and how the legend shows it.
pub(super) struct RowsViewKeyEntry {
    pub(super) binding: &'static bindings::Binding,
    pub(super) act: RowAct,
    shown: fn(&RowKeys<'_>, KeyItem) -> KeyItem,
}

fn as_bound(_: &RowKeys<'_>, item: KeyItem) -> KeyItem {
    item
}

const fn key(binding: &'static bindings::Binding, act: RowAct) -> RowsViewKeyEntry {
    RowsViewKeyEntry { binding, act, shown: as_bound }
}

const LESS: RowsViewKeyEntry = key(&bindings::PatternRow::LESS, RowAct::Less);
const MORE: RowsViewKeyEntry = key(&bindings::PatternRow::MORE, RowAct::More);

static DEGREE_KEYS: [RowsViewKeyEntry; 7] = [
    key(&bindings::DegreeRow::NOTE, RowAct::Note),
    key(&bindings::DegreeRow::PLACE, RowAct::PlaceNote),
    RowsViewKeyEntry {
        binding: &bindings::DegreeRow::DEGREE,
        act: RowAct::Digit,
        shown: degree_digits,
    },
    LESS,
    MORE,
    key(&bindings::DegreeRow::TOGGLE_NOTE, RowAct::ToggleNote),
    key(&bindings::DegreeRow::CLEAR, RowAct::Clear),
];

static OCTAVE_KEYS: [RowsViewKeyEntry; 4] = [
    RowsViewKeyEntry {
        binding: &bindings::OctaveRow::TYPE,
        act: RowAct::Digit,
        shown: octave_digits,
    },
    LESS,
    MORE,
    key(&bindings::OctaveRow::DEFAULT, RowAct::Clear),
];

static CYCLE_KEYS: [RowsViewKeyEntry; 4] = [
    key(&bindings::CycleRow::NEXT, RowAct::More),
    LESS,
    MORE,
    key(&bindings::CycleRow::CLEAR, RowAct::Clear),
];

static TOGGLE_KEYS: [RowsViewKeyEntry; 2] = [
    key(&bindings::ToggleRow::TOGGLE, RowAct::Toggle),
    key(&bindings::ToggleRow::CLEAR, RowAct::Clear),
];

static CHORD_KEYS: [RowsViewKeyEntry; 5] = [
    key(&bindings::ChordRow::CHOOSE, RowAct::Choose),
    key(&bindings::ChordRow::NEXT, RowAct::More),
    LESS,
    MORE,
    key(&bindings::ChordRow::CLEAR, RowAct::Clear),
];

static GATE_KEYS: [RowsViewKeyEntry; 4] = [
    LESS,
    MORE,
    key(&bindings::GateRow::TYPE, RowAct::Ask),
    key(&bindings::GateRow::ONE_STEP, RowAct::Clear),
];

static NUMBER_KEYS: [RowsViewKeyEntry; 5] = [
    key(&bindings::NumberRow::TYPE, RowAct::Digit),
    LESS,
    MORE,
    key(&bindings::NumberRow::ASK, RowAct::Ask),
    key(&bindings::NumberRow::DEFAULT, RowAct::Clear),
];

static STATEMENT_KEYS: [RowsViewKeyEntry; 5] = [
    key(&bindings::StatementRow::CHOOSE, RowAct::Choose),
    key(&bindings::StatementRow::NEXT, RowAct::More),
    LESS,
    MORE,
    key(&bindings::StatementRow::CLEAR, RowAct::Clear),
];

/// A kind of row's keys, as the tracker binds them.
fn key_entries(kind: RowKind) -> &'static [RowsViewKeyEntry] {
    match kind {
        RowKind::Degree => &DEGREE_KEYS,
        RowKind::Octave => &OCTAVE_KEYS,
        RowKind::Cycle => &CYCLE_KEYS,
        RowKind::Toggle | RowKind::KeyswitchSlot => &TOGGLE_KEYS,
        RowKind::Chord => &CHORD_KEYS,
        RowKind::Gate => &GATE_KEYS,
        RowKind::Number => &NUMBER_KEYS,
        RowKind::Statement => &STATEMENT_KEYS,
    }
}

/// The key class of a row of a kind, which names its keys in the legend and F1.
fn class(kind: RowKind, row: &str) -> &'static KeyClass {
    match kind {
        RowKind::Degree => &bindings::DegreeRow::CLASS,
        RowKind::Octave => &bindings::OctaveRow::CLASS,
        RowKind::Cycle => cycle_class(row),
        RowKind::Toggle | RowKind::KeyswitchSlot => toggle_class(row),
        RowKind::Chord => chord_class(row),
        RowKind::Gate => &bindings::GateRow::CLASS,
        RowKind::Number => number_class(row),
        RowKind::Statement => &bindings::StatementRow::CLASS,
    }
}

fn cycle_class(name: &str) -> &'static KeyClass {
    match name {
        _ if name == PatternRowWords::ACCIDENTAL => &bindings::AccidentalRow::CLASS,
        _ if name == PatternRowWords::DOT => &bindings::DotRow::CLASS,
        _ if name == PatternRowWords::INVERSION => &bindings::InversionRow::CLASS,
        _ if [PatternRowWords::DOUBLE, PatternRowWords::OMIT, PatternRowWords::BASS]
            .contains(&name) =>
        {
            &bindings::CycleRow::CLASS
        }
        _ => &bindings::RegisterRow::CLASS,
    }
}

fn toggle_class(name: &str) -> &'static KeyClass {
    match name {
        _ if slot_of_row(name).is_some() => &bindings::KeyswitchSlotRow::CLASS,
        _ if name == PatternRowWords::ACCENT => &bindings::AccentRow::CLASS,
        _ if name == PatternRowWords::GLIDE => &bindings::GlideRow::CLASS,
        _ if name == PatternRowWords::TIE => &bindings::TieRow::CLASS,
        _ if name == PatternRowWords::GRAB => &bindings::GrabRow::CLASS,
        _ if name == PatternRowWords::SLIDE => &bindings::SlideRow::CLASS,
        _ if name == PatternRowWords::BASS_OCTAVE => &bindings::ToggleRow::CLASS,
        _ => &bindings::DrawResetRow::CLASS,
    }
}

fn chord_class(name: &str) -> &'static KeyClass {
    match name {
        _ if name == PatternRowWords::CHORD => &bindings::ChordRow::CLASS,
        _ if name == PatternRowWords::TENSION => &bindings::TensionRow::CLASS,
        _ => &bindings::ChordScaleRow::CLASS,
    }
}

fn number_class(name: &str) -> &'static KeyClass {
    if CC_ROWS.contains(&name) {
        &bindings::CcRow::CLASS
    } else {
        &bindings::NumberRow::CLASS
    }
}

/// A key pressed on a row: its item, the key, and the digits typed on the row before.
pub(crate) struct RowKeyPress<'a> {
    pub(crate) item: &'a KeyItem,
    pub(crate) key: &'a str,
    pub(crate) typed: &'a str,
}

/// The keys of the row the cursor is on, as the legend shows them; a section's heading opens or closes.
pub(crate) fn row_keys(rows: &RowKeys<'_>, row: &RowName, step: usize) -> Vec<KeyItem> {
    let RowName::Row(name) = row else {
        let RowName::Section(section) = row else { unreachable!() };
        return vec![section_key(rows, section)];
    };
    let kind = RowKind::of(name);
    let class = class(kind, name);
    let place = RowCell { row: name, step };
    let keys = key_entries(kind)
        .iter()
        .filter(|entry| rows.offers(entry.act, place))
        .map(|entry| (entry.shown)(rows, KeyItem::of(class, entry.binding)))
        .collect();
    in_order(class, keys)
}

/// What a key does on a step of a row: the act its binding makes there.
pub(crate) fn row_edit(
    rows: &RowKeys<'_>,
    place: RowCell<'_>,
    pressed: &RowKeyPress<'_>,
) -> RowEdit {
    let entries = key_entries(RowKind::of(place.row));
    match entries.iter().find(|entry| pressed.item.is(entry.binding)) {
        Some(entry) => {
            let press = RowInput { act: entry.act, key: pressed.key, typed: pressed.typed };
            rows.edit(place, &press)
        }
        None => RowEdit::default(),
    }
}

fn section_key(rows: &RowKeys<'_>, section: &str) -> KeyItem {
    let opens = if rows.rows.is_open(section) {
        &bindings::SectionRow::CLOSE
    } else {
        &bindings::SectionRow::OPEN
    };
    KeyItem::of(&bindings::SectionRow::CLASS, opens)
}

fn degree_digits(rows: &RowKeys<'_>, item: KeyItem) -> KeyItem {
    let limit = rows.rows.degree_limit();
    let digits: Vec<&'static str> = if limit > DIGIT_KEYS.len() {
        keys_of(&bindings::DegreeRow::DEGREE.keys)
    } else {
        DIGIT_KEYS[..limit].to_vec()
    };
    let label = named(
        legends::MSG_DIGITS_RANGE_LABEL,
        &[(fill::LOW, MIN_DEGREE.into()), (fill::HIGH, limit.into())],
    );
    item.with_keys(digits).named(&label)
}

fn octave_digits(rows: &RowKeys<'_>, item: KeyItem) -> KeyItem {
    let (_, highest) = RowKeys::octave_range();
    let label = named(
        legends::MSG_DIGITS_RANGE_LABEL,
        &[(fill::LOW, "0".into()), (fill::HIGH, shown_octave(rows.rows.setlist(), highest).into())],
    );
    item.named(&label)
}
