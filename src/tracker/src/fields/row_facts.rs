// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What an object's row says of a setting where the object stands, as a settings page draws it: the setting's labels,
//! its choices shown by name, its default and its value from above.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::allowed::ShownChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::format::Format;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::row::{CellLine, SettingRow};

use crate::widgets::controls::from_above::Above;

/// A row's facts, worked out for one object where it stands.
pub struct RowFacts {
    pub label: &'static str,
    /// The shorter label its column shows, where it has one.
    pub short_label: Option<&'static str>,
    /// The number of the item the row is one of, counted from 1; None for a row of the object itself.
    pub number: Option<usize>,
    /// The line of cells the row is drawn in; None for a row drawn as a field of its own.
    pub line: Option<CellLine>,
    /// What the object itself holds; nothing where it leaves the setting out.
    pub own: PlainValue,
    /// The value in effect.
    pub played: PlainValue,
    /// The values the setting allows, each shown by its name; None for a setting that is not one of a list.
    pub choices: Option<Vec<ShownChoice>>,
    /// The value the object plays with the setting left out; None where it comes from above or plays nothing.
    pub default: Option<PlainValue>,
    /// The lowest and highest whole number the setting takes; None for a setting that is not a number.
    pub range: Option<(i64, i64)>,
    /// Where the value comes from when the object leaves the setting out, and the value there.
    pub above: Option<(Above, PlainValue)>,
    /// How the field shows the value where it is a whole number.
    pub format: Format,
    /// The control that suits the row.
    pub control: ControlKind,
    /// Whether the field shows for the object as it is, where it stands.
    pub is_shown: bool,
    /// The text the field shows fixed in place of its value; None where the field is free.
    pub locked: Option<&'static str>,
    /// The choices that cannot be taken where the object stands, as the file writes them, which the field draws dim.
    pub unavailable: Vec<String>,
    /// Whether Bksp puts the setting back to what it plays when left out.
    pub can_clear: bool,
    /// The measure the format's second field shows, where the row has one.
    pub measured: Option<f64>,
    /// The title of the prompt a prompted row opens.
    pub prompt: Option<String>,
}

impl RowFacts {
    /// The facts of an object's row, the object standing where its context says, its default worked out on a copy of
    /// its own settings alone.
    pub fn of<O: Clone + 'static, C>(
        row: &SettingRow<O, C>,
        object: &O,
        context: &C,
        settings_only: &O,
    ) -> RowFacts {
        RowFacts::from(ResolvedRow::of(row, object, context, settings_only))
    }

    /// The name a value shows by among the choices; None where no choice has the value.
    pub fn shown_name(&self, value: &str) -> Option<String> {
        Some(self.choice(value)?.shown.clone())
    }

    /// The name a value shows by in a narrow cell: its choice's shorter name, else its name; None where no choice has
    /// the value.
    pub fn cell_name(&self, value: &str) -> Option<String> {
        let choice = self.choice(value)?;
        Some(choice.short.clone().unwrap_or_else(|| choice.shown.clone()))
    }

    /// The choice that has a value.
    fn choice(&self, value: &str) -> Option<&ShownChoice> {
        let choices = self.choices.as_ref()?;
        choices.iter().find(|choice| choice_text(&choice.value).as_deref() == Some(value))
    }

    /// The values of the choices, as the file writes them, a number in its digits.
    pub fn choice_values(&self) -> Option<Vec<String>> {
        let choices = self.choices.as_ref()?;
        Some(choices.iter().filter_map(|choice| choice_text(&choice.value)).collect())
    }

    /// Whether the setting is one of a list of numbers, such as an organ's footages.
    pub fn chooses_numbers(&self) -> bool {
        let choices = self.choices.as_deref().unwrap_or_default();
        choices.first().is_some_and(|choice| matches!(choice.value, PlainValue::Whole(_)))
    }
}

impl From<ResolvedRow> for RowFacts {
    fn from(facts: ResolvedRow) -> RowFacts {
        RowFacts {
            label: facts.label,
            short_label: facts.short_label,
            number: facts.number,
            line: facts.line,
            own: facts.own,
            played: facts.played,
            choices: facts.choices,
            default: facts.default,
            range: facts.range,
            above: facts.above.map(|(source, value)| (above_of(source), value)),
            format: facts.format,
            control: facts.control,
            is_shown: facts.is_shown,
            locked: facts.locked,
            unavailable: facts.unavailable.iter().filter_map(choice_text).collect(),
            can_clear: facts.can_clear,
            measured: facts.measured,
            prompt: facts.prompt,
        }
    }
}

/// A choice's value as the file writes it: a word as it is, a number in its digits; None for any other value.
fn choice_text(value: &PlainValue) -> Option<String> {
    match value {
        PlainValue::Text(text) => Some(text.clone()),
        PlainValue::Whole(whole) => Some(whole.to_string()),
        _ => None,
    }
}

/// The mark a page shows for where a value comes from.
fn above_of(source: InheritedFrom) -> Above {
    match source {
        InheritedFrom::Pattern => Above::Pattern,
        InheritedFrom::Instrument => Above::Instrument,
        InheritedFrom::Scene => Above::Scene,
        InheritedFrom::Song => Above::Song,
        InheritedFrom::Set => Above::Set,
    }
}
