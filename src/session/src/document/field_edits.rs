// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person's edit of a setting's field stores, worked out from the row's facts for every front end: a number
//! stepped by its strides or put at a place along its gauge, a choice, a switch flipped, a text typed, or the setting
//! given back to what it plays when left out. A value equal to what the object plays when it leaves the setting out is
//! left out.

use llamatron_core::data::Data;
use llamatron_core::editing::control::{ControlKind, Strides};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::text::errors::ERR_STEPPED_PAST_LIMIT;

use crate::document::shown_numbers::{held_number, held_text, numbered, whole_part};
use crate::prelude::*;

/// A person's edit of a field: `[` or `]` a number of steps, a gauge put at a place along its track (0 to 1), a choice
/// by its key (none for the choice that leaves the setting out), a switch flipped, one of a row of names' switches
/// flipped by its name, a text typed, or `Bksp`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FieldEdit<'a> {
    Step(i64),
    Place(f64),
    Choose(Option<&'a str>),
    Flip,
    Switch(&'a str),
    Type(&'a str),
    Clear,
}

/// What an edit does to a row: stores a value, none leaving the setting out; leaves it as it is; or is refused, and why.
#[derive(Clone, Debug, PartialEq)]
pub enum Edited {
    Stores(Option<Data>),
    Keeps,
    Refused(String),
}

/// What an edit of a row's field stores; a locked row keeps its value.
pub fn edited(row: &ResolvedRow, edit: FieldEdit<'_>, setlist: &Setlist) -> Edited {
    if row.locked.is_some() {
        return Edited::Keeps;
    }
    match edit {
        FieldEdit::Step(offset) => stepped(row, offset, setlist),
        FieldEdit::Place(place) => placed(row, place),
        FieldEdit::Choose(None) => Edited::Stores(None),
        FieldEdit::Choose(Some(key)) => {
            Edited::Stores(unless_left_out(row, chosen_value(row, key)))
        }
        FieldEdit::Flip if row.control == ControlKind::Toggle => {
            Edited::Stores(unless_left_out(row, Data::Bool(!is_on(row))))
        }
        FieldEdit::Switch(name) if row.control == ControlKind::MultiPicker => switched(row, name),
        FieldEdit::Type(text) => typed(row, text, setlist),
        FieldEdit::Clear if can_clear(row) => Edited::Stores(None),
        FieldEdit::Flip | FieldEdit::Switch(_) | FieldEdit::Clear => Edited::Keeps,
    }
}

/// A number stepped by its gauge's strides, else by ones, in the numbering its field shows, from the value in effect;
/// a step past either end of its range is refused and keeps the value, one that ends short of it stops at the end.
fn stepped(row: &ResolvedRow, offset: i64, setlist: &Setlist) -> Edited {
    let Some((lowest, highest)) = row.range.filter(|_| row.choices.is_none()) else {
        return Edited::Keeps;
    };
    let strides = match row.control {
        ControlKind::Gauge(gauge) => gauge.strides,
        _ => Strides::ONES,
    };
    let shown = |held: i64| numbered(&row.format, held, setlist);
    let from = shown(in_effect(row).unwrap_or(lowest));
    let (lowest, highest) = (shown(lowest), shown(highest));
    let moved = strides.stepped(from, offset);
    let kept = moved.clamp(lowest, highest);
    if kept == from && moved != from {
        let words = [
            (fill::LABEL, row.label_with_number(row.label).as_str().into()),
            (fill::LOWEST, lowest.into()),
            (fill::HIGHEST, highest.into()),
            (fill::VALUE, moved.into()),
        ];
        return Edited::Refused(named(ERR_STEPPED_PAST_LIMIT, &words));
    }
    let held = held_number(&row.format, kept, setlist);
    Edited::Stores(unless_left_out(row, Data::whole(held)))
}

/// A gauge's number at a place along its track, as the gauge draws it.
fn placed(row: &ResolvedRow, place: f64) -> Edited {
    let is_gauge = matches!(row.control, ControlKind::Gauge(_));
    let Some((lowest, highest)) = row.range.filter(|_| is_gauge) else {
        return Edited::Keeps;
    };
    let span = (highest - lowest) as f64;
    let number = lowest + (place.clamp(0.0, 1.0) * span).round() as i64;
    Edited::Stores(unless_left_out(row, Data::whole(number.clamp(lowest, highest))))
}

/// The number in effect: the object's own, else the value from above, else what it plays left out.
fn in_effect(row: &ResolvedRow) -> Option<i64> {
    let above = row.inherited.as_ref().map(|(_, value)| value);
    let held = [Some(&row.own), above, row.default.as_ref(), row.unset_value.as_ref()];
    let found = held.into_iter().flatten().find_map(whole_part);
    found.or_else(|| whole_part(&row.effective))
}

/// Whether a switch is on: as the object holds it, else as the value from above, else as it plays left out.
fn is_on(row: &ResolvedRow) -> bool {
    let above = row.inherited.as_ref().map(|(_, value)| value);
    let held = [Some(&row.own), above, row.default.as_ref()];
    let found = held.into_iter().flatten().find(|value| **value != PlainValue::Nothing);
    found == Some(&PlainValue::Flag(true))
}

/// A row of names with one name's switch flipped: the names then on, in the order offered; none where none is.
fn switched(row: &ResolvedRow, name: &str) -> Edited {
    let held = match &row.own {
        PlainValue::Names(names) => names.clone(),
        _ => Vec::new(),
    };
    let offered = row.choices.iter().flatten().filter_map(|choice| choice.value.choice_text());
    let is_on_after = |each: &String| (each == name) != held.contains(each);
    let after: Vec<Data> = offered.filter(is_on_after).map(|each| Data::text(&each)).collect();
    Edited::Stores((!after.is_empty()).then_some(Data::List(after)))
}

/// A typed text as the row reads it, a number typed in the numbering its field shows; an empty text leaves the setting
/// out, and a text the row does not take is refused.
fn typed(row: &ResolvedRow, text: &str, setlist: &Setlist) -> Edited {
    let text = text.trim();
    if text.is_empty() {
        return Edited::Stores(None);
    }
    match row.typed(&held_text(&row.format, text, setlist)) {
        Ok(value) => {
            Edited::Stores(value.into_data().and_then(|value| unless_left_out(row, value)))
        }
        Err(refusal) => Edited::Refused(ValueError::into_message(refusal)),
    }
}

/// Whether `Bksp` gives the setting back: where its row takes it, the object holds a value of its own, and a switch, a
/// choice or a gauge plays something when left out.
fn can_clear(row: &ResolvedRow) -> bool {
    let plays_left_out = row.default.is_some()
        || row.inherited.is_some()
        || row.unset_text.is_some()
        || row.picker.none_label.is_some()
        || row.picker.reset.is_some();
    let needs_something =
        row.choices.is_some() || matches!(row.control, ControlKind::Toggle | ControlKind::Gauge(_));
    row.can_clear && row.own != PlainValue::Nothing && (plays_left_out || !needs_something)
}

/// A choice as the setting stores it: the value of the choice with its key, else the word picked, such as a name
/// picked from the set's items.
fn chosen_value(row: &ResolvedRow, key: &str) -> Data {
    let mut choices = row.choices.iter().flatten();
    let choice = choices.find(|choice| choice.value.choice_key().as_deref() == Some(key));
    choice.and_then(|choice| choice.value.clone().into_data()).unwrap_or_else(|| Data::text(key))
}

/// A value, left out where it is what the object plays with the setting left out and nothing above gives another.
fn unless_left_out(row: &ResolvedRow, value: Data) -> Option<Data> {
    let left_out = row.default.clone().filter(|_| row.inherited.is_none());
    (left_out.and_then(PlainValue::into_data) != Some(value.clone())).then_some(value)
}
