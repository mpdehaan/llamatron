// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a row says of a setting where its object stands, worked out once, so that a front end draws it with no object
//! of its own: its labels, what the object holds, its choices, its default, its range and its value from above.

use llamatron_math::Rational;
use llamatron_strings::{fill, named, ValueText};

use crate::editing::allowed::LabeledChoice;
use crate::editing::control::{ControlKind, Gauge, Strides};
use crate::editing::described::{HasSettings, ObjectSetting};
use crate::editing::format::Format;
use crate::editing::inherited::InheritedFrom;
use crate::editing::picker::PickerText;
use crate::editing::plain::{AsPlain as _, PlainValue};
use crate::editing::row::CellLine;
use crate::editing::setting::SettingId;
use crate::editing::text_limit::TextLimit;
use crate::editing::value::{TypedReading, ValueAccess};
use crate::editing::value_error::ValueError;

/// A row's facts, worked out for one object where it stands.
#[derive(Clone)]
pub struct ResolvedRow {
    pub label: &'static str,
    pub short_label: Option<&'static str>,
    /// The line shown directly under the row's field, where it has one.
    pub remark: Option<String>,
    pub setting: Option<&'static str>,
    pub line: Option<CellLine>,
    /// The number of the item the row is one of, counted from 1; None for a row of the object itself.
    pub number: Option<usize>,
    /// What the object itself holds; nothing where it leaves the setting out.
    pub own: PlainValue,
    /// Whether the object sets the setting itself, also to a value that is no one plain value, such as a progression's
    /// chords.
    pub is_set: bool,
    /// The values the setting allows, each shown by its name; None for a setting that is not one of a list.
    pub choices: Option<Vec<LabeledChoice>>,
    /// The value the object plays with the setting left out; None where it comes from above or plays nothing.
    pub default: Option<PlainValue>,
    /// What an optional setting shows and steps from while the object leaves it out; None where it names nothing.
    pub unset_value: Option<PlainValue>,
    /// The value in effect.
    pub effective: PlainValue,
    /// The lowest and highest whole number the setting takes; None for a setting that is not a number.
    pub range: Option<(i64, i64)>,
    /// Where the value comes from when the object leaves the setting out, and the value there.
    pub inherited: Option<(InheritedFrom, PlainValue)>,
    pub format: Format,
    pub control: ControlKind,
    /// Whether the row shows for the object as it is, where it stands.
    pub is_visible: bool,
    /// The text the row shows fixed in place of its value; None where it is free.
    pub locked: Option<&'static str>,
    /// The text the row shows in place of a value the object leaves out; None where it shows what it then plays.
    pub unset_text: Option<String>,
    /// What a text typed into the row's box may hold.
    pub text_limit: TextLimit,
    /// The choices that cannot be taken where the object stands.
    pub unavailable: Vec<PlainValue>,
    /// Whether Bksp puts the setting back to what it plays when left out.
    pub can_clear: bool,
    /// Whether the row's setting declares that `[` and `]` pressed one after another are one undo step.
    pub joins_steps: bool,
    /// The measure the format's second field shows, where the row has one.
    pub measured: Option<f64>,
    /// What a person hears at each number of the range, from the lowest; empty where the number itself is shown and
    /// typed.
    heard: Vec<f64>,
    /// The title of the prompt or picker the row opens.
    pub title: Option<String>,
    pub picker: PickerText,
    /// The title over the list of `choices`, where it has one.
    pub list_title: Option<String>,
    /// The text under the list for each of `choices`, in the same order: what it is, or why it cannot be taken where the
    /// object stands; None for a list with none.
    pub footnotes: Option<Vec<String>>,
    /// The setting whose field stands beside the row's on its line, where one does.
    pub second_field: Option<SettingId>,
    /// The text beside each of `choices` in its picker, in the same order; None where the choices stand alone.
    pub choice_details: Option<Vec<String>>,
    /// The value as the object where it stands words it; None where it shows as itself.
    pub shown: Option<String>,
    reading: TypedReading,
}

/// The text beside each of a row's choices, where the object words them.
fn detail_texts<O: HasSettings, C>(
    row: &ObjectSetting<O, C>,
    object: &O,
    context: &C,
    choices: &[LabeledChoice],
) -> Option<Vec<String>> {
    let detail = row.choice_details?;
    let text = |choice: &LabeledChoice| {
        detail(object, context, &choice.value.choice_key().unwrap_or_default())
    };
    Some(choices.iter().map(text).collect())
}

/// The text under the list for each of a row's choices, where the row has one: why the choice cannot be taken where the
/// object stands, else what the object says of it.
fn footnote_texts<O: HasSettings, C>(
    row: &ObjectSetting<O, C>,
    object: &O,
    context: &C,
    choices: &[LabeledChoice],
) -> Option<Vec<String>> {
    let footnote = row.footnote_by?;
    let text = |choice: &LabeledChoice| {
        let refused = row.refusal(object, context, &choice.value);
        let reason = refused.and_then(|refused| refused.lines.into_iter().next());
        let key = choice.value.choice_key().unwrap_or_default();
        reason.unwrap_or_else(|| footnote(object, context, &key))
    };
    Some(choices.iter().map(text).collect())
}

/// The line shown directly under a row's field; None where it has none, or an empty one.
fn remark_text<O: HasSettings, C>(
    row: &ObjectSetting<O, C>,
    object: &O,
    context: &C,
) -> Option<String> {
    let fixed = row.remark.map(str::to_string);
    let remark = row.remark_by.map_or(fixed, |remark| Some(remark(object, context)));
    remark.filter(|remark| !remark.is_empty())
}

impl ResolvedRow {
    /// The facts of an object's row, the object standing where its context says, its default worked out on a copy of
    /// its own settings alone.
    pub fn of<O: HasSettings, C>(
        row: &ObjectSetting<O, C>,
        object: &O,
        context: &C,
        settings_only: &O,
    ) -> ResolvedRow {
        let (value, allowed) = (row.value(), row.allowed());
        let own = value.own(object);
        let choices = row_choices(row, object, context);
        let listed = choices.as_deref();
        let list_title = row.list_title_by.map(|title| title(object, context));
        let title = row.title_by.map(|title| title(object, context));
        let default = row.default_by.map_or_else(
            || effective_when_unset(&value, settings_only),
            |default| Some(default(settings_only, context)),
        );
        let range = allowed.range(object, context);
        let heard = row.heard_by.zip(range.clone()).map_or_else(Vec::new, |(heard, range)| {
            range.map(|number| heard(object, context, number)).collect()
        });
        ResolvedRow {
            label: row.label_by.map_or(row.label, |label| label(object, context)),
            short_label: row.short_label,
            remark: remark_text(row, object, context),
            setting: Some(row.file_key()),
            line: row.line,
            number: row.number,
            own,
            is_set: object.settings().held(row.file_key()).is_some(),
            choice_details: listed.and_then(|each| detail_texts(row, object, context, each)),
            footnotes: listed.and_then(|each| footnote_texts(row, object, context, each)),
            choices,
            effective: effective_or_default(value.effective(object), default.as_ref()),
            default,
            unset_value: row.unset_value.clone(),
            range: range.map(|range| (*range.start(), *range.end())),
            inherited: row.inherited.iter().find_map(|above| above.value_for(object, context)),
            format: row.format,
            control: row.control,
            is_visible: row.visibility.is_visible(object, context),
            locked: row.locked.and_then(|locked| locked(object, context)),
            unset_text: row.unset_text.and_then(|text| text(object, context)),
            text_limit: row.text_limit(object, context),
            unavailable: row.unavailable.map_or_else(Vec::new, |choices| choices(object, context)),
            can_clear: row.can_clear,
            joins_steps: row.joins_steps,
            measured: row.measured.as_ref().map(|measured| measured(object, context)),
            heard,
            title: title.or_else(|| row.title.clone()),
            picker: row.picker,
            list_title: list_title.filter(|title| !title.is_empty()),
            second_field: row.second_field_by.and_then(|second| second(object, context)),
            shown: row.shown_by.map(|shown| shown(object, context)),
            reading: value.reading(),
        }
    }

    /// The value a person's typed text stands for, made to fit the row's box, a number past the row's limits where the
    /// object stands taking the nearest of them, and what a person hears standing for the number that is heard nearest
    /// to it; refused where the row takes no such text.
    pub fn typed(&self, text: &str) -> Result<PlainValue, ValueError> {
        let text = self.text_limit.fit(text);
        if !self.heard.is_empty() {
            return Ok(PlainValue::Whole(self.number_heard_nearest(Rational::typed(&text)?)));
        }
        let value = (self.reading)(&text)?;
        Ok(match self.range {
            Some(range) => value.clamped(range),
            None => value,
        })
    }

    /// What a person hears at a number of the range; None where the number itself is shown and typed.
    pub fn heard_at(&self, number: i64) -> Option<f64> {
        let place = usize::try_from(number - self.lowest_number()).ok()?;
        self.heard.get(place).copied()
    }

    /// The number of the range at which what a person hears is nearest to an amount.
    fn number_heard_nearest(&self, amount: Rational) -> i64 {
        let distance = |heard: f64| (heard - amount.to_float()).abs();
        let numbers = self.lowest_number()..;
        numbers
            .zip(&self.heard)
            .min_by(|(_, first), (_, second)| distance(**first).total_cmp(&distance(**second)))
            .map_or_else(|| self.lowest_number(), |(number, _)| number)
    }

    /// The lowest number of the range; zero for a setting that is not a number.
    fn lowest_number(&self) -> i64 {
        self.range.map_or(0, |(lowest, _)| lowest)
    }

    /// The value that plays where the object stands: its own, else the level above's, else what it plays with the
    /// setting left out.
    pub fn played(&self) -> &PlainValue {
        match (&self.own, &self.inherited) {
            (PlainValue::Nothing, Some((_, above))) => above,
            (PlainValue::Nothing, None) => &self.effective,
            (own, _) => own,
        }
    }

    /// Whether a switch is on where the object stands, as it plays.
    pub fn is_on(&self) -> bool {
        *self.played() == PlainValue::Flag(true)
    }

    /// The name a value shows by among the choices; None where no choice has the value.
    pub fn value_label(&self, value: &str) -> Option<String> {
        Some(self.choice(value)?.label.clone())
    }

    /// A label of the row filled with its item's number where the row is one item's of several, such as a track's CC 2.
    pub fn label_with_number(&self, label: &str) -> String {
        match self.number {
            Some(number) => named(label, &[(fill::NUMBER, number.into())]),
            None => label.to_string(),
        }
    }

    /// The name a value shows by in a narrow cell: its choice's shorter name, else its name; None where no choice has
    /// the value.
    pub fn cell_name(&self, value: &str) -> Option<String> {
        let choice = self.choice(value)?;
        Some(choice.short.clone().unwrap_or_else(|| choice.label.clone()))
    }

    /// The text a choice shows as a field's value, in a narrow cell: its number and its unit where it is a measured
    /// value, else its name there, or the value itself where no choice has it.
    pub fn choice_text(&self, value: &str) -> ValueText {
        let measured = self.choice(value).and_then(|choice| choice.measured.clone());
        let name = || self.cell_name(value).unwrap_or_else(|| value.to_string());
        measured.unwrap_or_else(|| ValueText::from_word(name()))
    }

    /// The choice that has a key.
    fn choice(&self, key: &str) -> Option<&LabeledChoice> {
        let choices = self.choices.as_ref()?;
        choices.iter().find(|choice| choice.value.choice_key().as_deref() == Some(key))
    }

    /// The keys of the choices, in their order.
    pub fn choice_values(&self) -> Option<Vec<String>> {
        let choices = self.choices.as_ref()?;
        Some(choices.iter().filter_map(|choice| choice.value.choice_key()).collect())
    }

    /// Where a gauge of choices stands: the place among them of the value that plays, with the first and last places;
    /// None for a row with no choices or a value off them.
    pub fn choice_place(&self) -> Option<(i64, (i64, i64))> {
        let keys = self.choice_values()?;
        let key = self.played().choice_key()?;
        let place = keys.iter().position(|each| *each == key)?;
        Some((place as i64, (0, keys.len() as i64 - 1)))
    }

    /// The gauge the row's number is drawn as: the one its setting declares, else, for a percentage over a range,
    /// one that steps a twentieth of its range (the user, 2026-12-14); none for any other row.
    pub fn gauge(&self) -> Option<Gauge> {
        match self.control {
            ControlKind::Gauge(gauge) => Some(gauge),
            ControlKind::Stepped if self.format.is_percent() => {
                let (lowest, highest) = self.range?;
                let longest = ((highest - lowest) / PERCENT_GAUGE_STEPS).max(1);
                Some(Gauge::even(Strides { bounds: &[], longest }))
            }
            _ => None,
        }
    }
}

/// The steps of `[` and `]` across a percentage's range, where its setting declares no gauge of its own.
const PERCENT_GAUGE_STEPS: i64 = 20;

/// The values a row offers where its object stands, each shown by its name: those around its own value where the row
/// works them out so, else its choices; None for a row that is not one of a list.
pub(crate) fn row_choices<O: Clone + 'static, C>(
    row: &ObjectSetting<O, C>,
    object: &O,
    context: &C,
) -> Option<Vec<LabeledChoice>> {
    let allowed = row.allowed();
    match row.offering_around {
        Some(around) => Some(around(&row.value().own(object))),
        None => allowed.is_one_of().then(|| allowed.choices(object, context)),
    }
}

/// The value in effect: the object's own, else the default a row works out from its object where the setting stores
/// none of its own, so that a field shows what plays.
fn effective_or_default(effective: PlainValue, default: Option<&PlainValue>) -> PlainValue {
    match (effective, default) {
        (PlainValue::Nothing, Some(default)) => default.clone(),
        (effective, _) => effective,
    }
}

/// The value an object plays with a setting left out; None where it then plays nothing of its own.
fn effective_when_unset<O: Clone + 'static>(
    value: &ValueAccess<O>,
    object: &O,
) -> Option<PlainValue> {
    let mut unset = object.clone();
    value.store(&mut unset, &PlainValue::Nothing).ok()?;
    let effective = value.effective(&unset);
    (effective != PlainValue::Nothing).then_some(effective)
}
