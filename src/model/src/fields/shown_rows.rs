// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row's value as every front end shows it, worked out from the row's facts alone: a choice by its name, a number as
//! its format shows it, a switch by its word, a value edited on a page of its own by whether there is one, and a value
//! the object leaves out by where it comes from, its "none" or what it then plays.

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::plain::PlainValue;
use llamatron_strings::marks;

use crate::fields::shown_numbers::{shown_measured, shown_value, whole_part, ReadoutNumber};
use crate::objects::setlist::Setlist;

/// A row's value as a page shows it, and where it comes from where the object leaves it out and a level above gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownValue {
    pub text: String,
    pub source: Option<InheritedFrom>,
}

/// A row's value as a page shows it, its numbers as the set numbers them.
pub fn shown_row(row: &ResolvedRow, setlist: &Setlist) -> ShownValue {
    if let Some(text) = row.locked {
        return own_text(text.to_string());
    }
    if let Some(text) = &row.shown {
        return own_text(text.clone());
    }
    match row.control {
        ControlKind::Toggle => switch_text(row),
        ControlKind::Prompted => {
            let typed = row.effective.choice_text().filter(|text| !text.is_empty());
            own_text(typed.unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string()))
        }
        ControlKind::TextArea(_) => typed_text(row, |text| text),
        ControlKind::OwnEditor => own_editor_text(row),
        _ if row.choices.is_some() => choice_text(row),
        ControlKind::Gauge(_) => gauge_text(row, setlist),
        _ if row.range.is_some() => number_text(row, setlist),
        _ => typed_text(row, |text| text.lines().next().unwrap_or_default().to_string()),
    }
}

/// A typed text as a row shows it, by its first line on a row of one line or whole in an area: the object's own, else
/// the level above's with where it comes from, else what it plays, else none.
fn typed_text(row: &ResolvedRow, shown: fn(String) -> String) -> ShownValue {
    if let Some((source, value)) = from_above(row) {
        let text = shown(value.choice_text().unwrap_or_default());
        return ShownValue { text, source: Some(*source) };
    }
    let held = row.own.choice_text().or_else(|| row.effective.choice_text());
    let held = held.filter(|text| !text.is_empty());
    own_text(held.map_or_else(|| marks::MSG_NONE_SHOWN.to_string(), shown))
}

/// A value edited on a page of its own, such as a row of steps, by whether there is one: the object's own, else the
/// level above's with where it comes from, else none.
fn own_editor_text(row: &ResolvedRow) -> ShownValue {
    let above = from_above(row).filter(|_| !row.is_set);
    let is_set = row.is_set || above.is_some();
    let text = if is_set { marks::MSG_SET_SHOWN } else { marks::MSG_NONE_SHOWN };
    ShownValue { text: text.to_string(), source: above.map(|(source, _)| *source) }
}

/// A value of the object's own, from no level above.
fn own_text(text: String) -> ShownValue {
    ShownValue { text, source: None }
}

/// The level above that gives the value where the object leaves it out, and the value there.
fn from_above(row: &ResolvedRow) -> Option<&(InheritedFrom, PlainValue)> {
    row.inherited.as_ref().filter(|_| row.own == PlainValue::Nothing)
}

/// A choice by its name in a narrow cell; left out, the name of the choice above, the row's own text, its picker's
/// word for giving the setting back or for none, else the name of what it plays: its default, or the value in effect.
fn choice_text(row: &ResolvedRow) -> ShownValue {
    if let Some(own) = row.own.choice_key() {
        return own_text(row.cell_name(&own).unwrap_or(own));
    }
    if let Some((source, value)) = from_above(row) {
        let key = value.choice_key().unwrap_or_default();
        let text = row.value_label(&key).unwrap_or(key);
        return ShownValue { text, source: Some(*source) };
    }
    if let Some(text) = &row.unset_text {
        return own_text(text.clone());
    }
    if let Some(word) = row.picker.reset.map(|reset| reset.label).or(row.picker.none_label) {
        return own_text(word.to_string());
    }
    let plays = row.default.as_ref().unwrap_or(&row.effective);
    let default = plays.choice_key().unwrap_or_default();
    own_text(row.cell_name(&default).unwrap_or(default))
}

/// A switch by its format's word, else no text, its mark being the front end's to draw; on as the object holds it, as the level above gives it, or as it
/// plays left out.
fn switch_text(row: &ResolvedRow) -> ShownValue {
    let above = from_above(row);
    let text = row.format.flag_word(row.is_on()).unwrap_or_default().to_string();
    ShownValue { text, source: above.map(|(source, _)| *source) }
}

/// A number as its format shows it: the object's own, the level above's, the row's own text where it plays nothing
/// left out, else what it plays left out, or none.
fn number_text(row: &ResolvedRow, setlist: &Setlist) -> ShownValue {
    let shown = |value: &PlainValue| shown_value(&row.format, value, row.measured, setlist);
    if let Some((source, value)) = from_above(row) {
        return ShownValue { text: shown(value).unwrap_or_default(), source: Some(*source) };
    }
    if row.own == PlainValue::Nothing {
        if let Some(text) = &row.unset_text {
            return own_text(text.clone());
        }
    }
    let held = Some(&row.own)
        .filter(|own| **own != PlainValue::Nothing)
        .or(row.default.as_ref())
        .or(row.unset_value.as_ref());
    own_text(held.and_then(shown).unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string()))
}

/// The texts a gauge shows at the values where they are widest, so that its column can take the room of any: each of
/// its choices by both its names, else its number at each of its format's widest numbers, with its measure as now.
pub fn gauge_texts(row: &ResolvedRow, setlist: &Setlist) -> Vec<String> {
    if let Some(keys) = row.choice_values() {
        let names = |key: &String| [row.cell_name(key), row.value_label(key)];
        return keys.iter().flat_map(names).flatten().collect();
    }
    let range = row.range.unwrap_or_default();
    let shown =
        |held| shown_measured(&row.format, ReadoutNumber { held, measured: row.measured }, setlist);
    let numbers = row.format.widest_numbers(range).into_iter().map(shown);
    numbers.chain(row.unset_text.clone()).collect()
}

/// A gauge's number that plays, as its format shows it, with its measure and the level above that gives it, if one
/// does; the row's own text where it plays no number left out.
fn gauge_text(row: &ResolvedRow, setlist: &Setlist) -> ShownValue {
    let unset = row.unset_text.as_ref().filter(|_| row.own == PlainValue::Nothing);
    if let Some(text) = unset.filter(|_| row.inherited.is_none()) {
        return own_text(text.clone());
    }
    let lowest = row.range.map_or(0, |(lowest, _)| lowest);
    let held = whole_part(row.played()).unwrap_or(lowest);
    let number = ReadoutNumber { held, measured: row.measured };
    let text = shown_measured(&row.format, number, setlist);
    ShownValue { text, source: from_above(row).map(|(source, _)| *source) }
}
