// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person's edit of a setting's field stores, worked out from the row's facts for every front end: a number
//! stepped by its strides, a choice, chosen or stepped to in its picker's order, a switch flipped, a text typed, or the setting given back to what it plays when
//! left out. A value equal to what the object plays when it leaves the setting out is left out. An object held apart
//! from the set, such as a dialog's, has its rows and its edits stored the same way.

use llamatron_core::data::Data;
use llamatron_core::editing::control::{ControlKind, Strides};
use llamatron_core::editing::described::HasLayout;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::value_error::ValueError;

use crate::fields::picker::FieldPicker;
use crate::fields::shown_numbers::{held_number, held_text, numbered, whole_part};

/// A person's edit of a field: `[` or `]` a number of steps, a choice by its key (none for the choice that leaves the
/// setting out), a switch flipped, one of a row of names' switches flipped by its name, a text typed, or `Bksp`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FieldEdit<'a> {
    Step(i64),
    Choose(Option<&'a str>),
    Flip,
    Switch(&'a str),
    Type(&'a str),
    Clear,
}

/// A person's edit of one of an object's settings: the setting and the edit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SettingEdit<'a> {
    pub setting: SettingId,
    pub edit: FieldEdit<'a>,
}

/// What an edit does to a row: stores a value, none leaving the setting out; leaves it as it is; or is refused, and why.
#[derive(Clone, Debug, PartialEq)]
pub enum Edited {
    Stores(Option<Data>),
    Keeps,
    Refused(String),
}

/// What an edit of a row's field stores; the value of a row that is locked or switched off does not change.
pub fn edited(row: &ResolvedRow, edit: FieldEdit<'_>) -> Edited {
    if !row.can_be_changed() {
        return Edited::Keeps;
    }
    match edit {
        FieldEdit::Step(offset) if row.choices.is_some() => stepped_choice(row, offset),
        FieldEdit::Step(offset) => stepped(row, offset),
        FieldEdit::Choose(key) => chosen(row, key),
        FieldEdit::Flip if row.control == ControlKind::Toggle => {
            Edited::Stores(unless_left_out(row, Data::Bool(!row.is_on())))
        }
        FieldEdit::Switch(name) if row.control == ControlKind::MultiPicker => switched(row, name),
        FieldEdit::Type(text) => typed(row, text),
        FieldEdit::Clear if can_clear(row) => cleared(row),
        FieldEdit::Flip | FieldEdit::Switch(_) | FieldEdit::Clear => Edited::Keeps,
    }
}

/// What `Bksp` stores: the value above that a new object copies, else nothing, the setting left out.
fn cleared(row: &ResolvedRow) -> Edited {
    let copied = row.value_to_copy.clone().and_then(PlainValue::into_data);
    let value = copied.and_then(|value| unless_left_out(row, value));
    if PlainValue::of(value.as_ref()) == row.own {
        return Edited::Keeps;
    }
    Edited::Stores(value)
}

/// Stores in a new object each value above that its settings copy, the object being where a context puts it.
pub(crate) fn copy_values_above<O, C>(object: &mut O, context: &C) -> Result<(), ValueError>
where
    O: HasLayout<C> + Clone + 'static,
{
    for entry in O::layout().into_settings() {
        if let Some(value) = entry.value_to_copy(object, context) {
            entry.value().store(object, &value)?;
        }
    }
    Ok(())
}

/// The row of one of an object's settings, the object standing where a context puts it; None where it has no such
/// setting.
pub fn object_row<O, C>(object: &O, context: &C, setting: SettingId) -> Option<ResolvedRow>
where
    O: HasLayout<C> + Clone + 'static,
{
    let entry = O::layout().into_setting(setting)?;
    Some(ResolvedRow::of(&entry, object, context, object))
}

/// A value stored through an object's row of a setting, none leaving the setting out; refused, and nothing changed,
/// where the row or the object refuses it. A setting the object does not have changes nothing.
pub fn store_value<O, C>(
    object: &mut O,
    context: &C,
    setting: SettingId,
    value: Option<&Data>,
) -> Result<(), Refused>
where
    O: HasLayout<C> + Clone + 'static,
{
    let Some(entry) = O::layout().into_setting(setting) else { return Ok(()) };
    let value = PlainValue::of(value);
    if let Some(refusal) = entry.refusal(object, context, &value) {
        return Err(refusal);
    }
    Ok(entry.value().store(object, &value)?)
}

/// A person's edit of one of an object's settings stored through its row, as a page's field stores it; refused, and
/// nothing changed, where the edit or the value is. A setting the object does not have changes nothing.
pub fn edit_object<O, C>(object: &mut O, context: &C, edit: SettingEdit<'_>) -> Result<(), Refused>
where
    O: HasLayout<C> + Clone + 'static,
{
    let Some(row) = object_row(object, context, edit.setting) else { return Ok(()) };
    match edited(&row, edit.edit) {
        Edited::Stores(value) => store_value(object, context, edit.setting, value.as_ref()),
        Edited::Keeps => Ok(()),
        Edited::Refused(line) => Err(Refused::said(line)),
    }
}

/// What a choice by its key stores, none leaving the setting out.
fn chosen(row: &ResolvedRow, key: Option<&str>) -> Edited {
    Edited::Stores(key.and_then(|key| unless_left_out(row, chosen_value(row, key))))
}

/// A choice stepped to the next in its picker's order; a gauge's step out from either end keeps the value.
fn stepped_choice(row: &ResolvedRow, offset: i64) -> Edited {
    match FieldPicker::of(row).stepped_key(row, offset) {
        Some(key) => chosen(row, key.as_deref()),
        None => Edited::Keeps,
    }
}

/// A number stepped by its gauge's strides, else by ones, in the numbering its field shows, from the value in effect,
/// limited to its range: a step that would pass either end stops there, and one out from an end changes nothing.
fn stepped(row: &ResolvedRow, offset: i64) -> Edited {
    let Some((lowest, highest)) = row.range else {
        return Edited::Keeps;
    };
    let strides = row.gauge().map_or(Strides::ONES, |gauge| gauge.strides);
    let shown = |held: i64| numbered(&row.format, held);
    let from = shown(in_effect(row).unwrap_or(lowest));
    let kept = strides.stepped(from, offset, (shown(lowest), shown(highest)));
    if kept == from {
        return Edited::Keeps;
    }
    let held = held_number(&row.format, kept);
    Edited::Stores(unless_left_out(row, Data::whole(held)))
}

/// The number in effect, which `[` and `]` step from: the object's own, else the value from above, else what it plays
/// left out.
pub fn in_effect(row: &ResolvedRow) -> Option<i64> {
    let above = row.inherited.as_ref().map(|(_, value)| value);
    let held = [Some(&row.own), above, row.default.as_ref(), row.unset_value.as_ref()];
    let found = held.into_iter().flatten().find_map(whole_part);
    found.or_else(|| whole_part(&row.effective))
}

/// A row of names with one name's switch flipped: the names then on, in the order offered; none where none is.
fn switched(row: &ResolvedRow, name: &str) -> Edited {
    let on: Vec<String> = match &row.own {
        PlainValue::List(names) => names.iter().filter_map(PlainValue::choice_text).collect(),
        _ => Vec::new(),
    };
    let is_on_after = |value: &PlainValue| {
        value.choice_text().is_some_and(|each| (each == name) != on.contains(&each))
    };
    let offered = row.choices.iter().flatten().map(|choice| choice.value.clone());
    let after: Vec<Data> = offered.filter(is_on_after).filter_map(PlainValue::into_data).collect();
    Edited::Stores((!after.is_empty()).then_some(Data::List(after)))
}

/// What an empty text typed stores: no text, where the setting takes that and would play one of its own left out; else
/// none, the setting left out.
fn emptied(row: &ResolvedRow) -> Option<Data> {
    row.default.as_ref()?;
    let no_text = row.typed("").ok()?.into_data()?;
    unless_left_out(row, no_text)
}

/// A typed text as the row reads it, a number typed in the numbering its field shows; the text the object has, left as
/// its box opened on it, changes nothing, however long it is; a text the row does not take is refused.
fn typed(row: &ResolvedRow, text: &str) -> Edited {
    let text = text.trim();
    if row.own == PlainValue::Text(text.to_string()) {
        return Edited::Keeps;
    }
    if text.is_empty() {
        return Edited::Stores(emptied(row));
    }
    match row.typed(&held_text(&row.format, text)) {
        Ok(value) => {
            Edited::Stores(value.into_data().and_then(|value| unless_left_out(row, value)))
        }
        Err(refusal) => Edited::Refused(ValueError::into_message(refusal)),
    }
}

/// Whether `Bksp` gives the setting back once it has a value of its own: where its row takes `Bksp` and can be changed,
/// and a switch, a choice or a gauge has a value to go back to.
pub fn can_clear(row: &ResolvedRow) -> bool {
    let has_value_to_give = row.default.is_some()
        || row.inherited.is_some()
        || row.value_to_copy.is_some()
        || row.unset_text.is_some()
        || row.picker.none_label.is_some()
        || row.picker.reset.is_some();
    let needs_something =
        row.choices.is_some() || matches!(row.control, ControlKind::Toggle | ControlKind::Gauge(_));
    row.can_clear && row.can_be_changed() && (has_value_to_give || !needs_something)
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

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::facts::ResolvedRow;
    use llamatron_midi::{MAX_CHANNEL, MIN_CHANNEL};

    use super::{edit_object, edited, object_row, Edited, FieldEdit, SettingEdit};
    use crate::objects::global::midi_input::MIDI_INPUT_CHANNEL;
    use crate::objects::global::GlobalSettings;

    /// The MIDI input's Channel, a whole number from 1 to 16, its row once a number is typed into it.
    fn channel_typed(number: i64) -> ResolvedRow {
        let mut global = GlobalSettings::default();
        let typed = number.to_string();
        let edit = SettingEdit { setting: MIDI_INPUT_CHANNEL.id(), edit: FieldEdit::Type(&typed) };
        edit_object(&mut global, &(), edit).expect("a channel in range is taken");
        object_row(&global, &(), MIDI_INPUT_CHANNEL.id()).expect("the channel's row")
    }

    #[test]
    fn a_step_out_from_either_end_of_a_number_keeps_it_with_no_refusal() {
        for (end, outward) in [(MAX_CHANNEL, 1), (MIN_CHANNEL, -1)] {
            let row = channel_typed(end);
            assert_eq!(edited(&row, FieldEdit::Step(outward)), Edited::Keeps, "at {end}");
        }
    }

    #[test]
    fn a_step_inward_from_either_end_of_a_number_moves_it_one() {
        for (end, inward) in [(MAX_CHANNEL, -1), (MIN_CHANNEL, 1)] {
            let row = channel_typed(end);
            let moved = Edited::Stores(Some(Data::whole(end + inward)));
            assert_eq!(edited(&row, FieldEdit::Step(inward)), moved, "from {end}");
        }
    }

    #[test]
    fn a_number_typed_past_either_end_takes_that_end() {
        let past = 100;
        let row = channel_typed(MAX_CHANNEL);
        let beyond = (MAX_CHANNEL + past).to_string();
        let highest = Edited::Stores(Some(Data::whole(MAX_CHANNEL)));
        assert_eq!(edited(&row, FieldEdit::Type(&beyond)), highest);
        let below = (MIN_CHANNEL - past).to_string();
        let lowest = Edited::Stores(Some(Data::whole(MIN_CHANNEL)));
        assert_eq!(edited(&row, FieldEdit::Type(&below)), lowest);
    }
}
