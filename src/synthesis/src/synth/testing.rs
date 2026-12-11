// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the tests of the parts' settings share: a part's data, its round trip through the type's object, and the walk over
//! every setting of a part's object.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{RowIndex, SavedObject, SavedObjectAccess};
use llamatron_core::editing::plain::PlainValue;

use crate::constants::spec;

/// An oscillator part's data: its type, then the settings given.
pub(crate) fn part_of(kind: &str, settings: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(spec::TYPE, Data::text(kind))];
    pairs.extend(settings.iter().cloned());
    Data::map_of(pairs)
}

/// Asserts that a part's data, read as its type's object and written back, comes back as it was.
pub(crate) fn a_round_trip_keeps_what_is_set<O: SavedObject>(data: &Data) {
    assert_eq!(O::from_data(data).to_data(), *data);
}

/// How many moves a test's nudge takes to cross a setting's whole range.
const NUDGES_ACROSS: i64 = 20;

/// A setting of an effect, nudged as a test moves it: the row of its object that stores it, its word in the file, and
/// the value it is nudged to.
pub(crate) struct NudgedSetting {
    pub key: RowIndex,
    pub name: &'static str,
    pub value: PlainValue,
}

/// Each setting an effect's data shows, nudged from what it plays: the next choice, a twentieth of its range along
/// (back, where that passes its end), or the other side of a switch.
pub(crate) fn settings_nudged(editor: &SavedObjectAccess, data: &Data) -> Vec<NudgedSetting> {
    let rows = (editor.columns)(data).into_iter().flat_map(|column| column.rows);
    let nudged = rows.filter_map(|row| {
        let facts = row.facts;
        let value = match (&facts.choices, facts.range, &facts.played) {
            (Some(choices), _, played) => {
                let place = choices.iter().position(|choice| choice.value == *played).unwrap_or(0);
                choices[(place + 1) % choices.len()].value.clone()
            }
            (None, Some((lowest, highest)), PlainValue::Whole(at)) => {
                let nudge = ((highest - lowest) / NUDGES_ACROSS).max(1);
                PlainValue::Whole(if at + nudge <= highest { at + nudge } else { at - nudge })
            }
            (None, None, PlainValue::Flag(on)) => PlainValue::Flag(!on),
            _ => return None,
        };
        Some(NudgedSetting { key: row.key, name: facts.setting?, value })
    });
    nudged.collect()
}

/// Every setting of a part's object, by its editor: a value it is nudged to through its row is written under its word,
/// as the place of a list where its row is one, and comes back from the part's data, a value at its start is left out
/// of the data, and a number past its limits is refused.
pub(crate) fn settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits(
    part: &str,
    editor: &SavedObjectAccess,
) {
    let new = Data::map_of(Vec::new());
    let nudged = settings_nudged(editor, &new);
    assert!(!nudged.is_empty(), "{part} has settings");
    for NudgedSetting { key, name, value } in nudged {
        let stored = (editor.store)(&new, key, &value).expect("a nudged value is taken");
        let written = stored.get(name);
        let expected = value.clone().into_data();
        let in_its_list = written
            .and_then(Data::as_list)
            .is_some_and(|items| expected.iter().any(|value| items.contains(value)));
        assert!(written == expected.as_ref() || in_its_list, "{part} {name}");
        let rows = (editor.columns)(&stored).into_iter().flat_map(|column| column.rows);
        let read = rows.into_iter().find(|row| row.key == key).map(|row| row.facts.played);
        assert_eq!(read, Some(value), "{part} {name} comes back");
    }
    let rows = (editor.columns)(&new).into_iter().flat_map(|column| column.rows);
    for row in rows {
        let name = row.facts.setting.unwrap_or_default();
        let at_start =
            (editor.store)(&new, row.key, &row.facts.played).expect("its start is taken");
        assert_eq!(at_start.get(name), None, "{part} {name} at its start is left out");
        if let Some((_, highest)) = row.facts.range {
            let past = (editor.store)(&new, row.key, &PlainValue::Whole(highest + 1));
            assert!(past.is_err(), "{part} {name} past its limits");
        }
    }
}
