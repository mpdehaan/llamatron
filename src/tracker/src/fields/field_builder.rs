// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds fields from settings. A setting's row decides the kind of field, and its spec decides
//! the labels and other text.

use std::rc::Rc;

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::{ControlKind, Gauge};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::format::Format;
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::picker::{PickerGroup, PickerPage, PickerText, ResetChoice};
use llamatron_core::editing::plain;
use llamatron_session::document::settings::sorted_names;
use llamatron_session::document::shown_numbers::{
    held_number, held_text, numbered, shown_measured, shown_value, whole_part, ReadoutNumber,
};
use llamatron_session::drawing::text::cut_name;

use crate::dialogs::rename::NameQuestion;
use crate::dialogs::{grouped_grid, MessageDialog};
use crate::fields::controls::number::TypedWith;
use crate::fields::field::{self, ChoiceField, ChoiceStepper, Clearing, Edit, NumberField};
use crate::fields::field_page::Node;
use crate::fields::handlers::{OnEdit, OnEvent};
use crate::fields::layout::{
    ButtonLayout, ColumnLayout, FieldLayout, NameLayout, PageLayout, TabLayout,
};
use crate::fields::name_list;
use crate::fields::pickers::{
    align_descriptions, name_or_above_question, name_question, FROM_ABOVE,
};
use crate::fields::question::Question;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{FieldLabels, SettingsTarget};
use crate::fields::tab_box::{self, TabBox, TabColumn};
use crate::pages::generators::editors::own_editor_field;
use crate::prelude::*;
use crate::widgets::controls::from_above::InheritedLabel;
use crate::widgets::controls::horizontal_gauge::{
    gauge_origin, GaugeLayout, HorizontalGauge, TextGauge,
};
use crate::widgets::controls::toggle_mark::toggle_mark;
use crate::widgets::panels::grid_picker::GridPickerPage;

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
    /// The setting's choices, each stored as its own value.
    choices: Vec<LabeledChoice>,
}

impl<T: SettingsTarget> SettingWriter<T> {
    fn write(&self, app: &mut App, value: Option<Data>) {
        self.spec.store(app, &self.target, value);
    }

    fn unless_default(&self, value: Data) -> Option<Data> {
        (Some(&value) != self.omitted_default.as_ref()).then_some(value)
    }

    /// A choice as the setting stores it: the value of the choice with its key, else the word picked, such as a name
    /// picked from the set's items.
    fn chosen_value(&self, chosen: &str) -> Data {
        let choice =
            self.choices.iter().find(|choice| choice.value.choice_key().as_deref() == Some(chosen));
        choice
            .and_then(|choice| choice.value.clone().into_data())
            .unwrap_or_else(|| Data::text(chosen))
    }

    /// Stores a typed text as the setting's row reads it, a number typed in the numbering the field shows; an empty
    /// text leaves the setting out, and a text the row refuses is said on the status line.
    fn write_typed(&self, app: &mut App, text: &str) {
        let text = text.trim();
        if text.is_empty() {
            return self.write(app, None);
        }
        let Some(facts) = self.target.row_facts(&app.session.document, self.spec.setting) else {
            return;
        };
        let held = held_text(&self.format, text, app.session.document.setlist());
        if let Some(value) = app.taken(facts.typed(&held)) {
            self.write(app, value.into_data().and_then(|value| self.unless_default(value)));
        }
    }

    fn change(&self, app: &mut App, change: &Edit) {
        match change {
            Edit::Number(number) => {
                let held = held_number(&self.format, *number, app.session.document.setlist());
                self.write(app, self.unless_default(Data::whole(held)));
            }
            Edit::Choice(chosen) if chosen == FROM_ABOVE => self.write(app, None),
            Edit::Choice(chosen) => self.write(app, self.unless_default(self.chosen_value(chosen))),
            Edit::Text(text) => self.write_typed(app, text),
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
    current: Option<Data>,
    /// What the object's own row says of the setting, where it describes it.
    facts: Option<ResolvedRow>,
}

impl<'a, T: SettingsTarget> BoundSetting<'a, T> {
    fn of(
        field: &FieldLayout<T::SettingId>,
        context: &'a TargetContext<'a, T>,
    ) -> BoundSetting<'a, T> {
        let spec = context.target.setting_spec(field.setting);
        let document = &context.app.session.document;
        let facts = context.target.row_facts(document, field.setting);
        let default = facts.as_ref().and_then(|facts| facts.default.clone()?.into_data());
        let format = facts.as_ref().map_or(Format::plain(), |facts| facts.format);
        let writer = SettingWriter {
            target: context.target.clone(),
            spec,
            // A value is left out at the default only where leaving it out plays the default, not a value from above.
            omitted_default: default
                .filter(|_| facts.as_ref().is_none_or(|facts| facts.inherited.is_none())),
            format,
            choices: facts.as_ref().and_then(|facts| facts.choices.clone()).unwrap_or_default(),
        };
        BoundSetting {
            context,
            writer,
            current: context.target.stored_value(document, field.setting),
            facts,
        }
    }

    fn spec(&self) -> SettingSpec<T> {
        self.writer.spec
    }

    /// The setting's label, as its row gives it, filled with its item's number where the row is one item's of several,
    /// such as a track's CC 2.
    fn label(&self) -> String {
        let Some(facts) = self.facts.as_ref() else { return String::new() };
        match facts.number {
            Some(number) => named(facts.label, &[(fill::NUMBER, number.into())]),
            None => facts.label.to_string(),
        }
    }

    /// What the setting's picker says beside its values, as its row declares it.
    fn picker(&self) -> PickerText {
        self.facts.as_ref().map(|facts| facts.picker).unwrap_or_default()
    }

    /// The title of the setting's picker or prompt: its row's, else its label.
    fn title(&self) -> String {
        let title = self.facts.as_ref().and_then(|facts| facts.title.clone());
        title.unwrap_or_else(|| self.label())
    }

    /// The name a value of the setting shows by: its row's choice's, else as it is stored.
    fn shown_name(&self, value: &str) -> String {
        let named = self.facts.as_ref().and_then(|facts| facts.value_label(value));
        named.unwrap_or_else(|| value.to_string())
    }

    /// The name a value of the setting shows by in its field's cell: its row's choice's shorter name, else its name.
    fn cell_name(&self, value: &str) -> String {
        let named = self.facts.as_ref().and_then(|facts| facts.cell_name(value));
        named.unwrap_or_else(|| self.shown_name(value))
    }

    /// Where the setting's value comes from when the object leaves it out, and the value there, as text.
    fn above_value(&self) -> Option<(InheritedFrom, String)> {
        let (above, value) = self.facts.as_ref()?.inherited.clone()?;
        Some((above, value.choice_text().unwrap_or_default()))
    }

    /// The names the setting is picked from where its row picks a name from the set's items; None for a setting chosen
    /// otherwise.
    fn listed_names(&self) -> Option<Vec<String>> {
        let facts = self.facts.as_ref().filter(|facts| facts.control == ControlKind::Picked)?;
        facts.choice_values()
    }

    fn current_text(&self) -> Option<String> {
        Self::choice_word(self.current.as_ref()?)
    }

    /// A value by the key its choice is told apart by: a word as it is, a number in its digits, a yes or no by its key.
    fn choice_word(value: &Data) -> Option<String> {
        plain::PlainValue::of(Some(value)).choice_key()
    }

    fn inherited_value(&self) -> Option<String> {
        self.above_value().map(|(_, value)| value)
    }

    fn unset_text(&self) -> String {
        if let Some(text) = self.facts.as_ref().and_then(|facts| facts.unset_text.clone()) {
            return text;
        }
        if let Some((above, value)) = self.above_value() {
            let from_above = InheritedLabel { value: &self.shown_name(&value), above };
            return from_above.shown();
        }
        match self.picker().reset {
            Some(reset) => reset.label.to_string(),
            None => self.shown_name(&self.default_text()),
        }
    }

    fn attach_reset(&self, field: &mut field::Field) {
        if self.picker().reset.is_none() {
            return;
        }
        field.clear = Some(Clearing::Reset);
        field.handlers.clear = Some(self.writer.on_event(None));
    }

    /// `Bksp` returns the setting to what it plays when left out, its value from above, its default or the choice that
    /// stands for it left out, wherever it has one and its spec gives no reset of its own; the legend shows the source's
    /// word, else the plain word.
    fn attach_default_clear(&self, field: &mut field::Field) {
        let has_default = self.default_value().is_some() || self.writer.omitted_default.is_some();
        let offers_left_out = self.picker().none_label.is_some();
        let has_left_out_text = self.facts.as_ref().is_some_and(|facts| facts.unset_text.is_some());
        let returns =
            has_default || offers_left_out || has_left_out_text || self.above_value().is_some();
        let can_clear = self.can_clear();
        if self.picker().reset.is_some() || field.handlers.clear.is_some() || !returns || !can_clear
        {
            return;
        }
        field.clear = Some(Clearing::Reset);
        field.handlers.clear = Some(self.writer.on_event(None));
    }

    /// Whether its row takes `Bksp` at all: not one whose every value is a choice of its own.
    fn can_clear(&self) -> bool {
        self.facts.as_ref().is_none_or(|facts| facts.can_clear)
    }

    fn attach_question(field: &mut field::Field, question: Question) {
        field.handlers.question = Some(Rc::new(move |_| Ok(question.clone())));
    }

    fn toggle_field(&self) -> field::Field {
        let on_by_default = self.writer.omitted_default == Some(Data::Bool(true));
        let above = self.value_from_above().filter(|_| self.own_value().is_none());
        let left_out_on = above
            .as_ref()
            .map_or(on_by_default, |(_, value)| *value == plain::PlainValue::Flag(true));
        let on = self.current.as_ref().map_or(left_out_on, Data::is_truthy);
        let word = self.writer.format.flag_word(on);
        let mut field = match (above, word) {
            (Some((source, _)), _) => {
                let value = word.unwrap_or(toggle_mark(on));
                let shown = InheritedLabel { value, above: source }.shown();
                field::Field::toggle_from(&self.label(), on, &shown)
            }
            (None, Some(word)) => field::Field::toggle_from(&self.label(), on, word),
            (None, None) => field::Field::toggle(&self.label(), on),
        };
        let toggled = self.writer.unless_default(Data::Bool(!on));
        field.handlers.press = Some(self.writer.on_event(toggled));
        self.attach_default_clear(&mut field);
        field
    }

    fn number_field(&self, lowest: Option<i64>, highest: Option<i64>) -> field::Field {
        let format = self.writer.format;
        let setlist = self.context.app.session.document.setlist();
        let numbered = |held: i64| numbered(&format, held, setlist);
        let above = self.value_from_above();
        let own = self.own_value();
        let resting = self.facts.as_ref().and_then(|facts| facts.unset_value.clone());
        let left_out = above.clone().map(|(_, value)| value).or(self.default_value()).or(resting);
        let held = own.clone().or(left_out.clone());
        let measured = self.facts.as_ref().and_then(|facts| facts.measured);
        let shown_as_row =
            |value: &plain::PlainValue| shown_value(&format, value, measured, setlist);
        let row_left_out = self.facts.as_ref().and_then(|facts| facts.unset_text.clone());
        let shown = match (&own, &above, row_left_out) {
            (None, Some((source, value)), _) => {
                let value = shown_as_row(value).unwrap_or_default();
                InheritedLabel { value: &value, above: *source }.shown()
            }
            (None, None, Some(text)) => text,
            _ => held.as_ref().and_then(shown_as_row).unwrap_or_else(|| self.left_out_text()),
        };
        let held_number = held.as_ref().and_then(whole_part);
        let start = left_out.as_ref().and_then(whole_part).or(lowest);
        let mut field = field::Field::number(NumberField {
            label: &self.label(),
            number: held_number.map(numbered),
            lowest: lowest.map(numbered),
            highest: highest.map(numbered),
            start: numbered(start.unwrap_or(0)),
            shown: Some(shown),
            typed_with: self.typed_with(),
            prompt: self.number_prompt(),
            ..NumberField::default()
        });
        field.handlers.change = Some(self.writer.on_change());
        if self.picker().reset.is_none() && self.can_clear() {
            // A number that plays something when left out returns to it; one that plays nothing is cleared.
            field.clear = Some(if left_out.is_some() { Clearing::Reset } else { Clearing::Clear });
            field.handlers.clear = Some(self.writer.on_event(None));
        }
        field
    }

    /// What a number shows while the object leaves it out and it plays nothing: its row's text, else none.
    fn left_out_text(&self) -> String {
        let text = self.facts.as_ref().and_then(|facts| facts.unset_text.clone());
        text.unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string())
    }

    /// A number its row draws as a gauge: the bar from where zero stands to the value in effect, and the value shown as
    /// the row's format says, `[` and `]` stepping it by the gauge's strides.
    fn gauge_field(&self, range: GaugeLimits, gauge: Gauge) -> field::Field {
        let GaugeLimits { lowest, highest } = range;
        let facts = self.facts.as_ref();
        let above = self.value_from_above().filter(|_| self.own_value().is_none());
        let in_effect = facts.and_then(|facts| whole_part(&facts.effective));
        let from_above = above.as_ref().and_then(|(_, value)| whole_part(value));
        let number = from_above.or(in_effect).unwrap_or(lowest);
        let measured = facts.and_then(|facts| facts.measured);
        let setlist = self.context.app.session.document.setlist();
        let value =
            shown_measured(&self.writer.format, ReadoutNumber { held: number, measured }, setlist);
        let value = match above {
            Some((source, _)) => InheritedLabel { value: &value, above: source }.shown(),
            None => value,
        };
        let bar = HorizontalGauge { number, lowest, highest, unit: "", growth: gauge.growth };
        // A gauge standing in a line of cells is drawn narrow, so that the line fits.
        let in_a_line = facts.is_some_and(|facts| facts.line.is_some());
        let layout = if in_a_line {
            GaugeLayout::InARow(GAUGE_CELLS_IN_A_LINE)
        } else {
            let own = facts.and_then(|facts| self.context.target.gauge_layout(facts));
            own.unwrap_or(GaugeLayout::Field)
        };
        let drawn = TextGauge {
            origin: gauge_origin(lowest, highest),
            share: bar.share(),
            value: &value,
            layout,
        };
        let mut field = field::Field::number(NumberField {
            label: &self.label(),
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
    fn prompted_field(&self, facts: &ResolvedRow) -> field::Field {
        let typed = facts.effective.choice_text().unwrap_or_default();
        let shown = if typed.is_empty() { marks::MSG_NONE_SHOWN } else { typed.as_str() };
        let mut field = field::Field::opener(&self.label(), shown).with_clear(Clearing::Clear);
        let title = facts.title.clone().unwrap_or_default();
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

    /// Where a value the object leaves out comes from, and the value there; None where it plays its default or where
    /// nothing above holds one.
    fn value_from_above(&self) -> Option<(InheritedFrom, plain::PlainValue)> {
        self.facts.as_ref()?.inherited.clone()
    }

    /// The title of the prompt a number is typed in, where its row names one; else its label titles it.
    fn number_prompt(&self) -> Option<String> {
        self.facts.as_ref()?.title.clone()
    }

    /// The key that types the number: none for a row only stepped.
    fn typed_with(&self) -> TypedWith {
        match self.facts.as_ref().map(|facts| facts.control) {
            Some(ControlKind::StepOnly) => TypedWith::NoKey,
            _ => TypedWith::Enter,
        }
    }

    fn choice_field(&self, choices: Vec<String>) -> field::Field {
        let own = self.current_text().filter(|text| !text.is_empty());
        let shown = match &own {
            Some(own) => self.cell_name(own),
            None if self.above_value().is_some() => self.unset_text(),
            None => self.unset_choice_label(),
        };
        let mut entries: Vec<(String, String)> =
            choices.into_iter().map(|choice| (self.shown_name(&choice), choice)).collect();
        // Left out with nothing above, a field offering the choice that leaves it out steps from that choice.
        let left_out = self.picker().none_label.map(|_| FROM_ABOVE.to_string());
        let current = match self.inherited_value() {
            // The value from above stands first, marked with its source, and is not listed again unless held as the
            // object's own.
            Some(given) => {
                entries.retain(|(_, value)| *value != given || own.as_ref() == Some(&given));
                entries.insert(0, (self.unset_text(), FROM_ABOVE.to_string()));
                own.unwrap_or_else(|| FROM_ABOVE.to_string())
            }
            None => own.or(left_out).unwrap_or_else(|| self.default_text()),
        };
        if let Some(none) = self.picker().none_label {
            entries.insert(0, (none.to_string(), FROM_ABOVE.to_string()));
        }
        let (names, choices): (Vec<String>, Vec<String>) = entries.into_iter().unzip();
        let grouped = self.grouped_question(&names, &choices, &current);
        let title = self.facts.as_ref().and_then(|facts| facts.title.clone());
        let mut field = field::Field::choice(ChoiceField {
            label: &self.label(),
            title: title.as_deref(),
            choices,
            names: Some(names),
            current: &current,
            shown: Some(shown),
            leaves_out: self.above_value().map(|_| FROM_ABOVE),
            unavailable: self.facts.as_ref().map_or_else(Vec::new, |facts| {
                facts.unavailable.iter().filter_map(plain::PlainValue::choice_text).collect()
            }),
        });
        if let Some(question) = grouped {
            Self::attach_question(&mut field, question);
        }
        field.handlers.change = Some(self.writer.on_change());
        self.attach_default_clear(&mut field);
        field
    }

    /// The picker a row whose choices are grouped opens, on the current choice: a sound picker's families, each
    /// opening beside the list, else a grid of the declared pages, each choice by its shorter name with its text beside
    /// it; None for a row of a plain list. A choice no group holds, such as none, stands above a sound picker's families.
    fn grouped_question(
        &self,
        names: &[String],
        keys: &[String],
        current: &str,
    ) -> Option<Question> {
        let facts = self.facts.as_ref()?;
        let pages = facts.picker.pages?();
        let place = |key: &String| keys.iter().position(|each| each == key);
        if facts.control == ControlKind::SoundPicker {
            let sound = |key: &String| Some((names[place(key)?].clone(), key.clone()));
            let groups: Vec<PickerGroup> =
                pages.into_iter().flat_map(|page| page.columns).flatten().collect();
            let grouped = |key: &&String| groups.iter().any(|group| group.keys.contains(key));
            let family = |group: PickerGroup| {
                let heading = group.heading.unwrap_or_default().to_string();
                (heading, group.keys.iter().filter_map(sound).collect())
            };
            return Some(Question::Sound {
                title: self.title(),
                top: keys.iter().filter(|key| !grouped(key)).filter_map(sound).collect(),
                groups: groups.clone().into_iter().map(family).collect(),
                current: current.to_string(),
            });
        }
        let grid_page = |page: PickerPage| {
            let group = |group: PickerGroup| {
                (group.heading.map(str::to_string), group.keys.iter().filter_map(place).collect())
            };
            let columns: Vec<Vec<_>> = page
                .columns
                .into_iter()
                .map(|groups| groups.into_iter().map(group).collect())
                .collect();
            let rows = grouped_grid(&columns);
            match page.label {
                Some(label) => GridPickerPage::named(label, rows),
                None => GridPickerPage::unnamed(rows),
            }
        };
        Some(Question::Grid {
            title: self.title(),
            options: keys.iter().map(|key| self.cell_name(key)).collect(),
            current: place(&current.to_string()).unwrap_or(0),
            choices: keys.to_vec(),
            pages: pages.into_iter().map(grid_page).collect(),
            details: facts.choice_details.clone(),
        })
    }

    fn unset_choice_label(&self) -> String {
        if let Some(text) = self.facts.as_ref().and_then(|facts| facts.unset_text.clone()) {
            return text;
        }
        match self.picker().none_label {
            Some(none) => none.to_string(),
            None => self.cell_name(&self.default_text()),
        }
    }

    fn text_field(&self) -> field::Field {
        let current = self.current_text().unwrap_or_default();
        let mut field = field::Field::text(&self.label(), &current, "");
        field.handlers.change = Some(self.writer.on_change());
        if self.facts.as_ref().is_some_and(|facts| !facts.can_clear) {
            field.clear = None;
        }
        field
    }

    fn default_text(&self) -> String {
        let default = self.writer.omitted_default.as_ref().and_then(Self::choice_word);
        default.unwrap_or_default()
    }

    fn picker_field(&self, choices: &[String], reset: ResetChoice) -> field::Field {
        let shown = match self.current_text() {
            Some(own) => self.cell_name(&own),
            None => self.unset_text(),
        };
        let question = self.choices_question(choices, reset);
        let mut field = field::Field::stepped_picker(&self.label(), &shown);
        if let Some(mut steps) = ChoiceStepper::from_question(question.clone()) {
            steps.ends = self.picker().ends;
            field.handlers.step = Some(Rc::new(move |_, offset| steps.stepped(offset)));
        }
        Self::attach_question(&mut field, question);
        self.attach_reset(&mut field);
        field.handlers.change = Some(self.writer.on_change());
        field
    }

    fn choices_question(&self, choices: &[String], reset: ResetChoice) -> Question {
        let mut options = vec![reset.label.to_string()];
        options.extend(choices.iter().map(|each| self.shown_name(each)));
        if let Some(descriptions) = self.picker().descriptions {
            let mut text = vec![reset.description.to_string()];
            text.extend(choices.iter().map(|each| descriptions(each).unwrap_or(each).to_string()));
            let rows: Vec<(String, String)> = options.into_iter().zip(text).collect();
            options = align_descriptions(&rows);
        }
        let mut values = vec![FROM_ABOVE.to_string()];
        values.extend(choices.iter().cloned());
        let current = self.current_text().unwrap_or_default();
        Question::choice_starting_at(&self.title(), options, values, &current)
    }

    fn named_field(&self, names: &[String]) -> field::Field {
        let own = self.current_text();
        let shown = own.clone().unwrap_or_else(|| self.unset_text());
        let mut field = field::Field::picker(&self.label(), &shown);
        let names = sorted_names(names);
        match self.picker().empty {
            Some(empty) if names.is_empty() => {
                let lines = vec![empty.line.to_string()];
                field.handlers.open = Some(Rc::new(move |app| {
                    app.show_dialog(Box::new(MessageDialog::new(empty.title, lines.clone())));
                }));
            }
            _ => {
                let title = self.title();
                let question = match self.picker().reset {
                    Some(reset) => {
                        name_or_above_question(&title, reset.label, names, own.as_deref())
                    }
                    None => name_question(&title, names, own.as_deref()),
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
            Some(name) => cut_name(&name),
            None => self.unset_text(),
        }
    }

    fn name_field(&self) -> field::Field {
        let mut field = field::Field::name(&self.name_text());
        self.attach_reset(&mut field);
        self.drop_idle_clear(&mut field);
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

    /// The setting's fields: a switch for each name a multi picker offers, else its one field.
    fn fields(&self) -> Vec<field::Field> {
        match self.facts.as_ref().filter(|facts| facts.control == ControlKind::MultiPicker) {
            Some(facts) => self.switches(facts),
            None => vec![self.field()],
        }
    }

    /// A switch, under its choice's name, for each name the row offers that can be taken, on where the object holds the
    /// name; pressing it stores the names then on, in the order offered.
    fn switches(&self, facts: &ResolvedRow) -> Vec<field::Field> {
        let held = match &facts.own {
            plain::PlainValue::Names(names) => names.clone(),
            _ => Vec::new(),
        };
        let offered = facts.choices.clone().unwrap_or_default();
        let names: Vec<String> =
            offered.iter().filter_map(|choice| choice.value.choice_text()).collect();
        let takeable = offered.iter().filter(|choice| !facts.unavailable.contains(&choice.value));
        let mut switches = Vec::new();
        for (choice, name) in
            takeable.filter_map(|choice| Some((choice, choice.value.choice_text()?)))
        {
            let on = held.contains(&name);
            let is_on_after = |each: &&String| (**each == name) != held.contains(each);
            let after: Vec<Data> =
                names.iter().filter(is_on_after).map(|each| Data::text(each)).collect();
            let stored = (!after.is_empty()).then_some(Data::List(after));
            let mut switch = field::Field::toggle(&choice.label, on);
            switch.handlers.press = Some(self.writer.on_event(stored));
            switches.push(switch);
        }
        switches
    }

    /// The field of a setting edited on a page of its own, which ENTER opens and `Bksp` clears; None for any other.
    fn own_editor_field(&self, facts: &ResolvedRow) -> Option<field::Field> {
        if facts.control != ControlKind::OwnEditor {
            return None;
        }
        let owner = self.context.target.generator_owner()?;
        let mut field =
            own_editor_field(self.context.app, facts, owner)?.with_clear(Clearing::Clear);
        field.handlers.clear = Some(self.writer.on_event(None));
        Some(field)
    }

    /// Whether `Bksp` has something to give back or empty: a value the object holds of its own, since a setting left
    /// out already plays what `Bksp` gives back.
    fn has_something_to_clear(&self) -> bool {
        self.facts
            .as_ref()
            .map_or(self.current.is_some(), |facts| facts.own != plain::PlainValue::Nothing)
    }

    /// Takes `Bksp` off a field whose setting it would leave as it is.
    fn drop_idle_clear(&self, field: &mut field::Field) {
        if field.clear != Some(Clearing::Remove) && !self.has_something_to_clear() {
            field.clear = None;
        }
    }

    /// The setting's field, labeled as its target says.
    fn field(&self) -> field::Field {
        let mut field = self.drawn_field();
        self.drop_idle_clear(&mut field);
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
            return field::Field::fixed(&self.label(), text);
        }
        if let Some(facts) = facts.filter(|facts| facts.control == ControlKind::Prompted) {
            return self.prompted_field(facts);
        }
        if let Some(field) = facts.and_then(|facts| self.own_editor_field(facts)) {
            return field;
        }
        if let Some(names) = self.listed_names() {
            return self.named_field(&names);
        }
        if let Some(choices) = facts.and_then(ResolvedRow::choice_values) {
            return match self.picker().reset {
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
        if facts.is_some_and(|facts| facts.control == ControlKind::Typed) {
            return self.text_field();
        }
        field::Field::fixed(&self.label(), &self.unset_text())
    }
}

/// The question that renames what a page shows, where its layout names it: by its name setting, or as an item of a
/// section of the set.
pub(crate) fn rename_question<T: SettingsTarget>(
    layout: PageLayout<T>,
    context: &TargetContext<'_, T>,
) -> Option<NameQuestion> {
    match layout.name? {
        NameLayout::Setting(setting) => {
            Some(name_setting_question(&FieldLayout::new(setting), context))
        }
        NameLayout::Listed { section, name, prompt } => {
            Some(NameQuestion::renaming_item(context.app, section, &name, prompt))
        }
    }
}

fn name_setting_question<T: SettingsTarget>(
    name: &FieldLayout<T::SettingId>,
    context: &TargetContext<'_, T>,
) -> NameQuestion {
    let bound = BoundSetting::of(name, context);
    let spec = bound.spec();
    let old = spec
        .prompt_initial
        .map_or_else(|| bound.name_text(), |initial| initial(context.app, context.target));
    let facts = bound.facts.as_ref();
    let taken = facts.map_or_else(Vec::new, |facts| facts.names_taken.clone());
    let longest = facts.and_then(|facts| facts.longest);
    let title = bound.title();
    let writer = bound.writer;
    let store = move |app: &mut App, new: &str| writer.write(app, Some(Data::text(new)));
    let question = NameQuestion::renaming(&title, &old, taken, store);
    match longest {
        Some(most) => question.at_most(most),
        None => question,
    }
}

/// The field of one of a target's settings, as its row and its spec say it is drawn.
pub(crate) fn setting_field<T: SettingsTarget>(
    setting: T::SettingId,
    context: &TargetContext<'_, T>,
) -> field::Field {
    BoundSetting::of(&FieldLayout::new(setting), context).field()
}

/// The fields of those settings that show for the object as it is.
fn shown_fields<T: SettingsTarget>(
    fields: &[FieldLayout<T::SettingId>],
    context: &TargetContext<'_, T>,
) -> Vec<field::Field> {
    let mut shown = Vec::new();
    for field in fields {
        let bound = BoundSetting::of(field, context);
        if bound.facts.as_ref().is_none_or(|facts| facts.is_visible) {
            shown.extend(bound.fields());
        }
    }
    shown
}

/// The remarks under a tab: the text each multi picker of its own shows in place of the names it leaves out, where it
/// has one, such as that there are no draws to start again.
fn multi_picker_remarks<T: SettingsTarget>(
    fields: &[&FieldLayout<T::SettingId>],
    context: &TargetContext<'_, T>,
) -> Vec<String> {
    let remark = |field: &&FieldLayout<T::SettingId>| {
        let facts = BoundSetting::of(field, context).facts?;
        facts.unset_text.filter(|_| facts.control == ControlKind::MultiPicker)
    };
    fields.iter().filter_map(remark).collect()
}

pub(crate) fn build_tab<T: SettingsTarget>(
    tab: TabLayout<T::SettingId>,
    context: &TargetContext<'_, T>,
) -> tab_box::FieldTab {
    match tab {
        TabLayout::Custom(tab) => tab,
        TabLayout::Columns { label, top, columns } => {
            let column = |column: &ColumnLayout<T::SettingId>| {
                TabColumn::new(column.heading, shown_fields(&column.fields, context))
            };
            let mut built = tab_box::FieldTab::new(label, columns.iter().map(column).collect());
            built.top = shown_fields(&top, context);
            let placed: Vec<_> =
                top.iter().chain(columns.iter().flat_map(|column| &column.fields)).collect();
            built.remarks = multi_picker_remarks(&placed, context);
            built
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
