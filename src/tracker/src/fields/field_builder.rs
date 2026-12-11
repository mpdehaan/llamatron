// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds fields from settings. A setting's schema decides the kind of field, and its spec decides
//! the labels and other text.

use std::rc::Rc;

use llamatron_core::data::Data;
use llamatron_core::editing::control::{ControlKind, Gauge};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::plain;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_model::schema::tables::settings::{Check, Described, Plain};
use llamatron_model::schema::validation::plain_data;

use crate::dialogs::rename::{ask_new_name, ask_rename, SongRename};
use crate::document::settings::sorted_names;
use crate::fields::controls::number::TypedWith;
use crate::fields::field::{self, ChoiceField, ChoiceStepper, Clearing, Edit, NumberField};
use crate::fields::field_page::Node;
use crate::fields::handlers::{OnEdit, OnEvent};
use crate::fields::layout::{
    ButtonLayout, ColumnLayout, FieldLayout, NameLayout, PageLayout, TabLayout,
};
use crate::fields::name_list;
use crate::fields::number_format::{
    held_number, numbered, shown_measured, shown_value, whole_part, ReadoutNumber,
};
use crate::fields::pickers::{
    align_descriptions, name_or_above_question, name_question, FROM_ABOVE,
};
use crate::fields::question::Question;
use crate::fields::row_facts::RowFacts;
use crate::fields::setting_spec::{ResetOption, SettingSpec};
use crate::fields::settings_target::{FieldLabels, SettingsTarget};
use crate::fields::tab_box::{self, TabBox, TabColumn};
use crate::prelude::*;
use crate::screen::text::cell_width;
use crate::widgets::controls::from_above::{Above, InheritedLabel};
use crate::widgets::controls::horizontal_gauge::{
    gauge_origin, GaugeLayout, HorizontalGauge, TextGauge,
};

/// The cells of a gauge standing in a line of cells, narrow enough for the line to fit.
const GAUGE_CELLS_IN_A_LINE: usize = 3;

pub(crate) struct TargetContext<'a, T> {
    pub(crate) app: &'a App,
    pub(crate) target: &'a T,
}

/// The lowest and highest number a gauge reaches.
#[derive(Clone, Copy)]
struct GaugeLimits {
    lowest: i64,
    highest: i64,
}

#[derive(Clone)]
struct SettingWriter<T: SettingsTarget> {
    target: T,
    spec: SettingSpec<T>,
    omitted_default: Option<Data>,
    format: Format,
    /// Whether the setting is one of a list of numbers, so that a choice is stored as its number.
    chooses_numbers: bool,
}

impl<T: SettingsTarget> SettingWriter<T> {
    fn write(&self, app: &mut App, value: Option<Data>) {
        self.spec.store(app, &self.target, value);
    }

    fn unless_default(&self, value: Data) -> Option<Data> {
        (Some(&value) != self.omitted_default.as_ref()).then_some(value)
    }

    /// A choice as the setting stores it: a number where it is one of a list of numbers, else its word.
    fn chosen_value(&self, chosen: &str) -> Data {
        let number = chosen.parse::<i64>().ok().filter(|_| self.chooses_numbers);
        number.map_or_else(|| Data::text(chosen), Data::whole)
    }

    fn text_to_store(&self, text: &str) -> Option<Data> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        self.unless_default(Data::text(text))
    }

    fn change(&self, app: &mut App, change: &Edit) {
        match change {
            Edit::Number(number) => {
                let held = held_number(&self.format, *number, app.document.setlist());
                self.write(app, self.unless_default(Data::whole(held)));
            }
            Edit::Choice(chosen) if chosen == FROM_ABOVE => self.write(app, None),
            Edit::Choice(chosen) => self.write(app, self.unless_default(self.chosen_value(chosen))),
            Edit::Text(text) => self.write(app, self.text_to_store(text)),
            _ => {}
        }
    }

    fn on_change(&self) -> OnEdit {
        let writer = self.clone();
        Rc::new(move |app, change| writer.change(app, change))
    }

    fn on_event(&self, value: Option<Data>) -> OnEvent {
        let writer = self.clone();
        Rc::new(move |app| writer.write(app, value.clone()))
    }
}

struct BoundSetting<'a, T: SettingsTarget> {
    context: &'a TargetContext<'a, T>,
    writer: SettingWriter<T>,
    schema: Option<&'static Described>,
    current: Option<Data>,
    /// What the object's own row says of the setting, where it describes it.
    facts: Option<RowFacts>,
}

fn schema_default(schema: Option<&Described>) -> Option<Plain> {
    match schema {
        Some(Described::Choice { default, .. }) => *default,
        _ => None,
    }
}

fn cut_name(name: String) -> String {
    let most = MAX_NAME_LENGTH as usize;
    if cell_width(&name) <= most {
        return name;
    }
    let cut: String = name.chars().take(most - 1).collect();
    format!("{cut}{}", marks::MSG_NAME_CUT)
}

fn stored_choices(choices: &[Plain]) -> Vec<String> {
    let mut texts = Vec::new();
    for choice in choices {
        if let Plain::Text(text) = choice {
            texts.push(text.to_string());
        }
    }
    texts
}

impl<'a, T: SettingsTarget> BoundSetting<'a, T> {
    fn of(
        field: &FieldLayout<T::SettingId>,
        context: &'a TargetContext<'a, T>,
    ) -> BoundSetting<'a, T> {
        let spec = context.target.setting_spec(field.setting);
        let schema = context.target.described(field.setting);
        let document = &context.app.document;
        let facts = context.target.row_facts(document, field.setting);
        let row_default = facts.as_ref().and_then(|facts| facts.default.clone());
        let spec_default = spec.omitted_default.or(schema_default(schema));
        let default = row_default.map_or_else(
            || spec_default.map(|plain| plain_data(&plain)),
            plain::PlainValue::into_data,
        );
        let format = facts.as_ref().map_or(Format::plain(), |facts| facts.format);
        let writer = SettingWriter {
            target: context.target.clone(),
            spec,
            omitted_default: default,
            format,
            chooses_numbers: facts.as_ref().is_some_and(RowFacts::chooses_numbers),
        };
        BoundSetting {
            context,
            writer,
            schema,
            current: context.target.stored_value(document, field.setting),
            facts,
        }
    }

    fn spec(&self) -> SettingSpec<T> {
        self.writer.spec
    }

    /// The setting's label: its row's, else its spec's.
    fn label(&self) -> &'static str {
        let spec_label = self.writer.spec.label;
        self.facts.as_ref().map_or(spec_label, |facts| facts.label)
    }

    /// The title of the setting's picker or prompt: its spec's, else its label.
    fn title(&self) -> &'static str {
        self.writer.spec.title.unwrap_or_else(|| self.label())
    }

    /// The name a value of the setting shows by: its row's choice's, else as its spec names it.
    fn shown_name(&self, value: &str) -> String {
        let named = self.facts.as_ref().and_then(|facts| facts.shown_name(value));
        named.unwrap_or_else(|| self.spec().choice_labels.label(value))
    }

    /// Where the setting's value comes from when the object leaves it out, and the value there, as text.
    fn above_value(&self) -> Option<(Above, String)> {
        if let Some((above, value)) = self.facts.as_ref().and_then(|facts| facts.above.clone()) {
            return Some((above, plain_text(&value)));
        }
        let inherited = self.spec().inherited?;
        Some((inherited.source, (inherited.value)(self.context.app, self.context.target)))
    }

    /// The names the setting is picked from where its row picks a name from the set's items, else where its spec finds
    /// them; None for a setting chosen otherwise.
    fn listed_names(&self) -> Option<Vec<String>> {
        let facts = self.facts.as_ref();
        let is_picked = facts.is_some_and(|facts| facts.control == ControlKind::Picked);
        let from_row = facts.and_then(RowFacts::choice_values);
        if let Some(names) = from_row.filter(|_| is_picked) {
            return Some(names);
        }
        let find_names = self.spec().choices?;
        Some(find_names(self.context.app, self.context.target))
    }

    fn current_text(&self) -> Option<String> {
        self.choice_word(self.current.as_ref()?)
    }

    /// A value as the field's choices name it: a word as it is, and a number in its digits where the setting is one
    /// of a list of numbers.
    fn choice_word(&self, value: &Data) -> Option<String> {
        match value {
            Data::Text(text) => Some(text.clone()),
            Data::Whole(whole) if self.writer.chooses_numbers => Some(whole.to_string()),
            _ => None,
        }
    }

    fn inherited_value(&self) -> Option<String> {
        self.above_value().map(|(_, value)| value)
    }

    fn unset_text(&self) -> String {
        let spec = self.spec();
        let text =
            spec.absent_text.and_then(|absent| absent(self.context.app, self.context.target));
        if let Some(text) = text {
            return text;
        }
        if let Some((above, value)) = self.above_value() {
            let from_above = InheritedLabel { value: &self.shown_name(&value), above };
            return from_above.shown();
        }
        match spec.reset {
            Some(reset) => reset.option.to_string(),
            None => self.shown_name(&self.default_text()),
        }
    }

    fn attach_reset(&self, field: &mut field::Field) {
        if self.spec().reset.is_none() {
            return;
        }
        field.clear = Some(Clearing::Reset);
        field.handlers.clear = Some(self.writer.on_event(None));
    }

    /// `Bksp` returns the setting to what it plays when left out, its value from above or its default, wherever it has
    /// one and its spec gives no reset of its own; the legend shows the source's word, else the plain word.
    fn attach_default_clear(&self, field: &mut field::Field) {
        let has_default = self.default_value().is_some() || self.writer.omitted_default.is_some();
        let returns = has_default || self.above_value().is_some();
        if self.spec().reset.is_some() || field.handlers.clear.is_some() || !returns {
            return;
        }
        field.clear = Some(Clearing::Reset);
        field.handlers.clear = Some(self.writer.on_event(None));
    }

    fn attach_question(field: &mut field::Field, question: Question) {
        field.handlers.question = Some(Rc::new(move |_| Ok(question.clone())));
    }

    fn toggle_field(&self) -> field::Field {
        let on_by_default = self.writer.omitted_default == Some(Data::Bool(true));
        let on = self.current.as_ref().map_or(on_by_default, Data::is_truthy);
        let mut field = field::Field::toggle(self.label(), on);
        let toggled = self.writer.unless_default(Data::Bool(!on));
        field.handlers.press = Some(self.writer.on_event(toggled));
        self.attach_default_clear(&mut field);
        field
    }

    fn number_field(&self, lowest: Option<i64>, highest: Option<i64>) -> field::Field {
        let format = self.writer.format;
        let setlist = self.context.app.document.setlist();
        let numbered = |held: i64| numbered(&format, held, setlist);
        let default = self.default_value();
        let above = self.value_from_above();
        let own = self.own_value();
        let left_out = above.clone().map(|(_, value)| value).or(default.clone());
        let held = own.clone().or(left_out.clone());
        let shown = match (&own, &above) {
            (None, Some((source, value))) => {
                let value = shown_value(&format, value, setlist).unwrap_or_default();
                InheritedLabel { value: &value, above: *source }.shown()
            }
            _ => held
                .as_ref()
                .and_then(|held| shown_value(&format, held, setlist))
                .unwrap_or_default(),
        };
        let held_number = held.as_ref().and_then(whole_part);
        let start = left_out.as_ref().and_then(whole_part).or(lowest);
        let mut field = field::Field::number(NumberField {
            label: self.label(),
            number: held_number.map(numbered),
            lowest: lowest.map(numbered),
            highest: highest.map(numbered),
            start: numbered(start.unwrap_or(0)),
            shown: held_number.map(|_| shown),
            typed_with: self.typed_with(),
            prompt: self.number_prompt(),
            ..NumberField::default()
        });
        field.handlers.change = Some(self.writer.on_change());
        if (above.is_some() || default.is_some()) && self.spec().reset.is_none() {
            field.clear = Some(Clearing::Reset);
            field.handlers.clear = Some(self.writer.on_event(None));
        }
        field
    }

    /// A number its row draws as a gauge: the bar from where zero stands to the value in effect, and the value shown as
    /// the row's format says, `[` and `]` stepping it by the gauge's strides.
    fn gauge_field(&self, range: GaugeLimits, gauge: Gauge) -> field::Field {
        let GaugeLimits { lowest, highest } = range;
        let facts = self.facts.as_ref();
        let number = facts.and_then(|facts| whole_part(&facts.played)).unwrap_or(lowest);
        let measured = facts.and_then(|facts| facts.measured);
        let setlist = self.context.app.document.setlist();
        let value =
            shown_measured(&self.writer.format, ReadoutNumber { held: number, measured }, setlist);
        let bar =
            HorizontalGauge { number, lowest, highest, unit: "", growth: gauge.growth, divisor: 1 };
        // A gauge standing in a line of cells is drawn narrow, so that the line fits.
        let in_a_line = facts.is_some_and(|facts| facts.line.is_some());
        let cells =
            if in_a_line { Some(GAUGE_CELLS_IN_A_LINE) } else { self.context.target.gauge_cells() };
        let layout = cells.map_or(GaugeLayout::Field, GaugeLayout::InARow);
        let drawn = TextGauge {
            origin: gauge_origin(lowest, highest),
            share: bar.share(),
            value: &value,
            layout,
        };
        let mut field = field::Field::number(NumberField {
            label: self.label(),
            number: Some(number),
            lowest: Some(lowest),
            highest: Some(highest),
            start: lowest,
            shown: Some(drawn.shown()),
            strides: Some(gauge.strides),
            prompt: self.number_prompt(),
            ..NumberField::default()
        });
        field.handlers.change = Some(self.writer.on_change());
        self.attach_default_clear(&mut field);
        field
    }

    /// Text typed in a prompt that ENTER opens, titled as its row says, `(none)` shown where it is empty.
    fn prompted_field(&self, facts: &RowFacts) -> field::Field {
        let typed = plain_text(&facts.played);
        let shown = if typed.is_empty() { marks::MSG_NONE_SHOWN } else { typed.as_str() };
        let mut field = field::Field::opener(self.label(), shown).with_clear(Clearing::Clear);
        let title = facts.prompt.clone().unwrap_or_default();
        Self::attach_question(&mut field, Question::Text { title, value: typed });
        field.handlers.change = Some(self.writer.on_change());
        field.handlers.clear = Some(self.writer.on_event(None));
        field
    }

    /// The number the object holds of its own, from its row where it has one, else as the file holds it.
    fn own_value(&self) -> Option<plain::PlainValue> {
        if let Some(facts) = &self.facts {
            return (facts.own != plain::PlainValue::Nothing).then(|| facts.own.clone());
        }
        let own = self.current.as_ref().and_then(Data::as_i64)?;
        Some(plain::PlainValue::Whole(own))
    }

    /// The number the object plays with the setting left out, where it plays one.
    fn default_value(&self) -> Option<plain::PlainValue> {
        if let Some(default) = self.facts.as_ref().and_then(|facts| facts.default.clone()) {
            return Some(default);
        }
        let default = self.writer.omitted_default.as_ref().and_then(Data::as_i64)?;
        Some(plain::PlainValue::Whole(default))
    }

    /// Where a value the object leaves out comes from, and the value there; None where it plays its default.
    fn value_from_above(&self) -> Option<(Above, plain::PlainValue)> {
        self.facts.as_ref()?.above.clone()
    }

    /// The title of the prompt a number is typed in, where its row names one; else its label titles it.
    fn number_prompt(&self) -> Option<String> {
        self.facts.as_ref()?.prompt.clone()
    }

    /// The key that types the number: none for a row only stepped.
    fn typed_with(&self) -> TypedWith {
        match self.facts.as_ref().map(|facts| facts.control) {
            Some(ControlKind::StepOnly) => TypedWith::NoKey,
            _ => TypedWith::Enter,
        }
    }

    fn choice_field(&self, choices: Vec<String>) -> field::Field {
        let spec = self.spec();
        let own = self.current_text().filter(|text| !text.is_empty());
        let shown = match &own {
            Some(own) => self.shown_name(own),
            None if self.above_value().is_some() => self.unset_text(),
            None => self.unset_choice_label(),
        };
        let current =
            own.or_else(|| self.inherited_value()).unwrap_or_else(|| self.fallback_text());
        let mut names = Vec::new();
        for choice in &choices {
            names.push(self.shown_name(choice));
        }
        let mut choices = choices;
        if let Some(none) = spec.none_label {
            choices.insert(0, FROM_ABOVE.to_string());
            names.insert(0, none.to_string());
        }
        let mut field = field::Field::choice(ChoiceField {
            label: self.label(),
            choices,
            names: Some(names),
            current: &current,
            shown: Some(shown),
            ..ChoiceField::default()
        });
        field.handlers.change = Some(self.writer.on_change());
        self.attach_default_clear(&mut field);
        field
    }

    fn unset_choice_label(&self) -> String {
        let spec = self.spec();
        match spec.none_label {
            Some(none) => none.to_string(),
            None => self.shown_name(&self.fallback_text()),
        }
    }

    fn fallback_text(&self) -> String {
        let assumed = self.spec().fallback.map(|plain| plain_data(&plain));
        match assumed.as_ref().and_then(Data::as_str) {
            Some(assumed) => assumed.to_string(),
            None => self.default_text(),
        }
    }

    fn text_field(&self) -> field::Field {
        let current = self.current_text().unwrap_or_default();
        let mut field = field::Field::text(self.label(), &current, "");
        field.handlers.change = Some(self.writer.on_change());
        field
    }

    fn default_text(&self) -> String {
        let default =
            self.writer.omitted_default.as_ref().and_then(|value| self.choice_word(value));
        default.unwrap_or_default()
    }

    fn picker_field(&self, choices: &[String], reset: ResetOption) -> field::Field {
        let spec = self.spec();
        let shown = match self.current_text() {
            Some(own) => self.shown_name(&own),
            None => self.unset_text(),
        };
        let question = self.choices_question(choices, reset);
        let mut field = field::Field::stepped_picker(self.label(), &shown);
        if let Some(mut steps) = ChoiceStepper::from_question(question.clone()) {
            steps.ends = spec.at_ends;
            field.handlers.step = Some(Rc::new(move |_, offset| steps.stepped(offset)));
        }
        Self::attach_question(&mut field, question);
        self.attach_reset(&mut field);
        field.handlers.change = Some(self.writer.on_change());
        field
    }

    fn choices_question(&self, choices: &[String], reset: ResetOption) -> Question {
        let spec = self.spec();
        let mut options = vec![reset.option.to_string()];
        options.extend(choices.iter().map(|each| self.shown_name(each)));
        if let Some(descriptions) = spec.descriptions {
            let mut text = vec![reset.description.to_string()];
            text.extend(choices.iter().map(|each| descriptions(each).unwrap_or(each).to_string()));
            let rows: Vec<(String, String)> = options.into_iter().zip(text).collect();
            options = align_descriptions(&rows);
        }
        let mut values = vec![FROM_ABOVE.to_string()];
        values.extend(choices.iter().cloned());
        let current = self.current_text().unwrap_or_default();
        Question::choice_starting_at(self.title(), options, values, &current)
    }

    fn named_field(&self, names: &[String]) -> field::Field {
        let spec = self.spec();
        let own = self.current_text();
        let shown = own.clone().unwrap_or_else(|| self.unset_text());
        let mut field = field::Field::picker(self.label(), &shown);
        let names = sorted_names(names);
        match spec.no_choices_explanation {
            Some(explanation) if names.is_empty() => {
                field.handlers.open = Some(Rc::new(move |app| explanation.show(app)));
            }
            _ => {
                let title = self.title();
                let question = match spec.reset {
                    Some(reset) => {
                        name_or_above_question(title, reset.option, names, own.as_deref())
                    }
                    None => name_question(title, names, own.as_deref()),
                };
                Self::attach_question(&mut field, question);
            }
        }
        self.attach_reset(&mut field);
        field.handlers.change = Some(self.writer.on_change());
        field
    }

    fn name_text(&self) -> String {
        match self.current_text().filter(|name| !name.is_empty()) {
            Some(name) => cut_name(name),
            None => self.unset_text(),
        }
    }

    fn name_field(&self) -> field::Field {
        let mut field = field::Field::name(&self.name_text());
        self.attach_reset(&mut field);
        field
    }

    fn with_default_store_handlers(&self, mut field: field::Field) -> field::Field {
        if field.handlers.change.is_none() {
            field.handlers.change = Some(self.writer.on_change());
        }
        if field.clear.is_some() && field.handlers.clear.is_none() {
            field.handlers.clear = Some(self.writer.on_event(None));
        }
        field
    }

    /// The setting's field, labeled as its target says.
    fn field(&self) -> field::Field {
        let field = self.drawn_field();
        let labels = self.facts.as_ref().and_then(|facts| self.context.target.field_labels(facts));
        let Some(FieldLabels { full, shown }) = labels else {
            return field;
        };
        let mut field = field.with_label_override(&shown);
        field.label = full;
        field
    }

    fn drawn_field(&self) -> field::Field {
        let spec = self.spec();
        if let Some(made) = spec.build_with {
            return self.with_default_store_handlers(made(self.context.app, self.context.target));
        }
        let facts = self.facts.as_ref();
        if let Some(text) = facts.and_then(|facts| facts.locked) {
            return field::Field::fixed(self.label(), text);
        }
        if let Some(facts) = facts.filter(|facts| facts.control == ControlKind::Prompted) {
            return self.prompted_field(facts);
        }
        if let Some(names) = self.listed_names() {
            return self.named_field(&names);
        }
        if let Some(choices) = facts.and_then(RowFacts::choice_values) {
            return match spec.reset {
                Some(reset) => self.picker_field(&choices, reset),
                None => self.choice_field(choices),
            };
        }
        if facts.is_some_and(|facts| facts.control == ControlKind::Toggle) {
            return self.toggle_field();
        }
        if let Some((lowest, highest)) = facts.and_then(|facts| facts.range) {
            if let Some(ControlKind::Gauge(gauge)) = facts.map(|facts| facts.control) {
                return self.gauge_field(GaugeLimits { lowest, highest }, gauge);
            }
            return self.number_field(Some(lowest), Some(highest));
        }
        let is_typed = facts.is_some_and(|facts| facts.control == ControlKind::Typed);
        match self.schema {
            None if is_typed => self.text_field(),
            Some(Described::Flag { .. }) => self.toggle_field(),
            Some(Described::Text { .. }) => self.text_field(),
            Some(Described::WholeNumber { lowest, highest, .. }) => {
                self.number_field(*lowest, *highest)
            }
            Some(Described::Choice { choices, .. }) => {
                let choices = stored_choices(choices);
                match spec.reset {
                    Some(reset) => self.picker_field(&choices, reset),
                    None => self.choice_field(choices),
                }
            }
            Some(Described::Checked { check: Check::Name, .. }) => self.name_field(),
            _ => field::Field::fixed(self.label(), &self.unset_text()),
        }
    }
}

pub(crate) enum RenameAction<T: SettingsTarget> {
    Setting(Box<NamePrompt<T>>),
    Listed { section: &'static str, name: String, prompt: &'static str },
}

impl<T: SettingsTarget> RenameAction<T> {
    pub(crate) fn of(
        layout: PageLayout<T>,
        context: &TargetContext<'_, T>,
    ) -> Option<RenameAction<T>> {
        match layout.name? {
            NameLayout::Setting(setting) => {
                let question = NamePrompt::of(&FieldLayout::new(setting), context);
                Some(RenameAction::Setting(Box::new(question)))
            }
            NameLayout::Listed { section, name, prompt } => {
                Some(RenameAction::Listed { section, name, prompt })
            }
        }
    }

    pub(crate) fn ask(self, app: &mut App) {
        match self {
            RenameAction::Setting(question) => question.ask(app),
            RenameAction::Listed { section, name, prompt } => {
                ask_rename(app, section, &name, prompt);
            }
        }
    }
}

pub(crate) struct NamePrompt<T: SettingsTarget> {
    prompt: &'static str,
    name: String,
    most: usize,
    taken: Vec<String>,
    writer: SettingWriter<T>,
}

impl<T: SettingsTarget> NamePrompt<T> {
    fn of(name: &FieldLayout<T::SettingId>, context: &TargetContext<'_, T>) -> NamePrompt<T> {
        let bound = BoundSetting::of(name, context);
        let spec = bound.spec();
        let prompt_initial = spec.prompt_initial;
        let taken = spec.taken_names;
        NamePrompt {
            prompt: bound.title(),
            name: prompt_initial
                .map_or_else(|| bound.name_text(), |name| name(context.app, context.target)),
            most: spec.max_length,
            taken: taken.map_or(Vec::new(), |taken| taken(context.app, context.target)),
            writer: bound.writer,
        }
    }

    fn ask(self, app: &mut App) {
        let writer = self.writer;
        let rename = SongRename {
            prompt: self.prompt,
            name: &self.name,
            max_length: self.most,
            taken: self.taken,
            store: Box::new(move |app, new| writer.write(app, Some(Data::text(new)))),
        };
        ask_new_name(app, rename);
    }
}

/// The field of one of a target's settings, as its row and its spec say it is drawn.
pub(crate) fn setting_field<T: SettingsTarget>(
    setting: T::SettingId,
    context: &TargetContext<'_, T>,
) -> field::Field {
    BoundSetting::of(&FieldLayout::new(setting), context).field()
}

fn build_column<T: SettingsTarget>(
    column: &ColumnLayout<T::SettingId>,
    context: &TargetContext<'_, T>,
) -> TabColumn {
    let mut fields = Vec::new();
    for field in &column.fields {
        fields.push(BoundSetting::of(field, context).field());
    }
    TabColumn::new(column.heading, fields)
}

fn build_tab<T: SettingsTarget>(
    tab: TabLayout<T::SettingId>,
    context: &TargetContext<'_, T>,
) -> tab_box::FieldTab {
    match tab {
        TabLayout::Custom(tab) => tab,
        TabLayout::Columns { label, columns } => {
            let mut built = Vec::new();
            for column in columns {
                built.push(build_column(&column, context));
            }
            tab_box::FieldTab::new(label, built)
        }
    }
}

fn build_button<T: SettingsTarget>(
    button: ButtonLayout<T>,
    context: &TargetContext<'_, T>,
) -> field::Field {
    let ButtonLayout { mut face, press } = button;
    let target = context.target.clone();
    face.handlers.press = Some(Rc::new(move |app| press(app, &target)));
    face
}

fn node(field: field::Field) -> Node {
    Node::Field(Box::new(field))
}

fn name_field<T: SettingsTarget>(
    layout: &PageLayout<T>,
    context: &TargetContext<'_, T>,
) -> Option<field::Field> {
    match layout.name.as_ref()? {
        NameLayout::Setting(setting) => {
            Some(BoundSetting::of(&FieldLayout::new(*setting), context).name_field())
        }
        NameLayout::Listed { name, .. } => Some(field::Field::name(name)),
    }
}

/// The name goes at the top of the first tab, or first on the page if there are no tabs. Putting it
/// above the tabs would take lines from every tab.
pub(crate) fn build_nodes<T: SettingsTarget>(
    layout: PageLayout<T>,
    context: &TargetContext<'_, T>,
) -> Vec<Node> {
    let mut nodes = Vec::new();
    let mut name = name_field(&layout, context);
    if layout.tabs.is_empty() {
        nodes.extend(name.take().map(node));
    }
    if let Some(list) = &layout.list {
        nodes.extend(name_list::rows(list, context).into_iter().map(node));
    }
    for field in &layout.fields {
        nodes.push(node(BoundSetting::of(field, context).field()));
    }
    let mut tabs = Vec::new();
    for tab in layout.tabs {
        let mut built = build_tab(tab, context);
        if let Some(name) = name.take() {
            built.top.insert(0, name);
        }
        tabs.push(built);
    }
    if !tabs.is_empty() {
        nodes.push(Node::TabBox(TabBox { label: labels::MSG_TABS_LABEL.to_string(), tabs }));
    }
    for button in layout.buttons {
        nodes.push(node(build_button(button, context)));
    }
    nodes
}

/// A plain value as a field shows it: a word as it is, a number in digits.
fn plain_text(value: &plain::PlainValue) -> String {
    match value {
        plain::PlainValue::Text(text) => text.clone(),
        plain::PlainValue::Whole(whole) => whole.to_string(),
        _ => String::new(),
    }
}
