// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What an object's row says of a setting where the object stands, as a settings page draws it: the setting's label,
//! its choices shown by name, its default and its value from above.

use llamatron_description::above::Source;
use llamatron_description::allowed::Choice;
use llamatron_description::control::Control;
use llamatron_description::format::Format;
use llamatron_description::plain::Plain;
use llamatron_description::row::Row;

use crate::widgets::controls::from_above::Above;

/// A row's facts, worked out for one object where it stands.
pub struct RowFacts {
    pub label: &'static str,
    /// What the object itself holds; nothing where it leaves the setting out.
    pub own: Plain,
    /// The values the setting allows, each shown by its name; None for a setting that is not one of a list.
    pub choices: Option<Vec<Choice>>,
    /// The value the object plays with the setting left out; None where it comes from above or plays nothing.
    pub default: Option<Plain>,
    /// The lowest and highest whole number the setting takes; None for a setting that is not a number.
    pub range: Option<(i64, i64)>,
    /// Where the value comes from when the object leaves the setting out, and the value there.
    pub above: Option<(Above, Plain)>,
    /// How the field shows the value where it is a whole number.
    pub format: Format,
    /// The control that suits the row.
    pub control: Control,
    /// The text the field shows fixed in place of its value; None where the field is free.
    pub locked: Option<&'static str>,
}

impl RowFacts {
    /// The facts of an object's row, the object standing where its context says, its default worked out on a copy of
    /// its own settings alone.
    pub fn of<O: Clone + 'static, C>(
        row: &Row<O, C>,
        object: &O,
        context: &C,
        settings_only: &O,
    ) -> RowFacts {
        let choices = row
            .allowed
            .is_one_of()
            .then(|| row.allowed.choices(object, context));
        RowFacts {
            label: row.label,
            own: row.value.own(object),
            choices,
            default: played_left_out(row, settings_only),
            range: row
                .allowed
                .range(object, context)
                .map(|range| (*range.start(), *range.end())),
            above: row
                .above
                .as_ref()
                .map(|above| (above_of(above.source), above.value_for(object, context))),
            format: row.format,
            control: row.control,
            locked: row
                .locked
                .as_ref()
                .and_then(|locked| locked.text_for(object)),
        }
    }

    /// The name a value shows by among the choices; None where no choice has the value.
    pub fn shown_name(&self, value: &str) -> Option<String> {
        let choices = self.choices.as_ref()?;
        let found = choices
            .iter()
            .find(|choice| choice.value == Plain::Text(value.to_string()))?;
        Some(found.shown.clone())
    }

    /// The values of the choices, as the file writes them.
    pub fn choice_values(&self) -> Option<Vec<String>> {
        let choices = self.choices.as_ref()?;
        let values = choices.iter().filter_map(|choice| match &choice.value {
            Plain::Text(text) => Some(text.clone()),
            _ => None,
        });
        Some(values.collect())
    }
}

/// The value an object plays with a row's setting left out; None where it then plays nothing of its own.
fn played_left_out<O: Clone + 'static, C>(row: &Row<O, C>, object: &O) -> Option<Plain> {
    let mut left_out = object.clone();
    row.value.store(&mut left_out, &Plain::Nothing).ok()?;
    let played = row.value.played(&left_out);
    (played != Plain::Nothing).then_some(played)
}

/// The mark a page shows for where a value comes from.
fn above_of(source: Source) -> Above {
    match source {
        Source::Pattern => Above::Pattern,
        Source::Instrument => Above::Instrument,
        Source::Scene => Above::Scene,
        Source::Song => Above::Song,
        Source::Set => Above::Set,
    }
}
