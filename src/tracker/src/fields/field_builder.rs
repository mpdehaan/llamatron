// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a settings page says it shows, built into the fields the settings framework draws and presses. Each field is
//! made from its setting alone: the schema gives its kind, its range, its choices and its default, its presentation
//! its label and names, and its owner the value it has now; what every key does to it, and how it is stored, is said
//! here once for the whole program.

use std::rc::Rc;

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_model::schema::tables::settings::{Check, Described, Plain};
use llamatron_model::schema::validation::plain_data;
use llamatron_strings::{labels, marks};

use crate::dialogs::rename::{ask_rename, ask_song_name, SongRename};
use crate::document::settings::{named_in, sorted_names};
use crate::fields::field::{self, ChoiceField, Edit, Enter, NumberField, Steps};
use crate::fields::field_page::Node;
use crate::fields::handlers::{with_default_edit_handlers, OnEdit, OnEvent};
use crate::fields::layout::{
    ButtonLayout, ColumnLayout, FieldLayout, NameLayout, PageLayout, TabLayout,
};
use crate::fields::name_list;
use crate::fields::owner::Owner;
use crate::fields::pickers::{lined_up, name_or_above_question, name_question, FROM_ABOVE};
use crate::fields::question::Question;
use crate::fields::setting_spec::{ResetOption, SettingSpec};
use crate::fields::tab_box::{self, TabBox, TabColumn};
use crate::page_core::app::App;
use crate::screen::text::cell_width;
use crate::widgets::controls::from_above::FromAbove;

/// Where a layout is built: the app it reads, and the owner whose settings it shows.
pub(crate) struct OwnerContext<'a, O> {
    pub(crate) app: &'a App,
    pub(crate) owner: &'a O,
}

/// A setting of an owner as it is stored: the value left out of the file, and what storing does.
#[derive(Clone)]
struct SettingWriter<O> {
    owner: O,
    spec: SettingSpec<O>,
    omitted_default: Option<Data>,
}

impl<O: Owner> SettingWriter<O> {
    fn write(&self, app: &mut App, value: Option<Data>) {
        self.spec.store(app, &self.owner, value);
    }

    /// A value as the file keeps it: None for the value the file leaves out.
    fn unless_default(&self, value: Data) -> Option<Data> {
        (Some(&value) != self.omitted_default.as_ref()).then_some(value)
    }

    /// A text typed as the file keeps it: trimmed, and None for an empty one.
    fn text_to_store(&self, text: &str) -> Option<Data> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        self.unless_default(Data::text(text))
    }

    /// Store what a key made of the setting: a number, a choice, or the picker's first row, which gives it back.
    fn change(&self, app: &mut App, change: &Edit) {
        match change {
            Edit::Number(number) => self.write(app, self.unless_default(Data::whole(*number))),
            Edit::Choice(chosen) if chosen == FROM_ABOVE => self.write(app, None),
            Edit::Choice(chosen) => self.write(app, self.unless_default(Data::text(chosen))),
            Edit::Text(text) => self.write(app, self.text_to_store(text)),
            _ => {}
        }
    }

    fn on_change(&self) -> OnEdit {
        let writer = self.clone();
        Rc::new(move |app, change| writer.change(app, change))
    }

    /// What an event that stores one value does, None taking the setting out of the file.
    fn on_event(&self, value: Option<Data>) -> OnEvent {
        let writer = self.clone();
        Rc::new(move |app| writer.write(app, value.clone()))
    }
}

/// A setting of an owner as it stands now: where it is built, how it is stored, what the schema
/// says of it, and the value its owner has written.
struct BoundSetting<'a, O> {
    context: &'a OwnerContext<'a, O>,
    writer: SettingWriter<O>,
    schema: Option<&'static Described>,
    current: Option<Data>,
}

/// The value the schema leaves out of the file, where it names one.
fn schema_default(schema: Option<&Described>) -> Option<Plain> {
    match schema {
        Some(Described::Choice { default, .. }) => *default,
        _ => None,
    }
}

/// A name cut to the most cells a name is shown in, an ellipsis in place of what is cut.
fn cut_name(name: String) -> String {
    let most = MAX_NAME_LENGTH as usize;
    if cell_width(&name) <= most {
        return name;
    }
    let cut: String = name.chars().take(most - 1).collect();
    format!("{cut}{}", marks::MSG_NAME_CUT)
}

/// The choices the schema lists, as the file writes them.
fn stored_choices(choices: &[Plain]) -> Vec<String> {
    let mut texts = Vec::new();
    for choice in choices {
        if let Plain::Text(text) = choice {
            texts.push(text.to_string());
        }
    }
    texts
}

impl<'a, O: Owner> BoundSetting<'a, O> {
    fn of(field: &FieldLayout, context: &'a OwnerContext<'a, O>) -> BoundSetting<'a, O> {
        let spec = context.owner.setting_spec(field.setting);
        let schema = context.owner.described(field.setting);
        let default = spec.omitted_default.or(schema_default(schema));
        let writer = SettingWriter {
            owner: context.owner.clone(),
            spec,
            omitted_default: default.map(|plain| plain_data(&plain)),
        };
        let document = &context.app.document;
        BoundSetting {
            context,
            writer,
            schema,
            current: context.owner.stored_value(document, field.setting).cloned(),
        }
    }

    fn spec(&self) -> SettingSpec<O> {
        self.writer.spec
    }

    /// The owner's own value as text, where it has written one.
    fn current_text(&self) -> Option<String> {
        let text = self.current.as_ref()?.as_str()?;
        Some(text.to_string())
    }

    /// The value from above, as the file writes it, where the setting takes one.
    fn inherited_value(&self) -> Option<String> {
        let inherited = self.spec().inherited?;
        Some((inherited.value)(self.context.app, self.context.owner))
    }

    /// What the field shows where its owner has no value of its own: what it says for itself, the value from above
    /// with where it comes from, or what Bksp gives back.
    fn unset_text(&self) -> String {
        let spec = self.spec();
        let text = spec
            .absent_text
            .and_then(|absent| absent(self.context.app, self.context.owner));
        if let Some(text) = text {
            return text;
        }
        if let Some(inherited) = spec.inherited {
            let value = (inherited.value)(self.context.app, self.context.owner);
            let from_above = FromAbove {
                value: &spec.choice_labels.label(&value),
                above: inherited.source,
            };
            return from_above.shown();
        }
        let given = spec.reset;
        given.map_or("", |given| given.option).to_string()
    }

    /// The field with Bksp giving the setting back, where its presentation says what Bksp gives back.
    fn attach_reset(&self, field: &mut field::Field) {
        let Some(given) = self.spec().reset else {
            return;
        };
        field.clear = Some(given.legend.to_string());
        field.handlers.clear = Some(self.writer.on_event(None));
    }

    /// The field with ENTER opening a picker.
    fn attach_question(field: &mut field::Field, asked: Question) {
        field.enter = Some(Enter::OpensPicker);
        field.handlers.question = Some(Rc::new(move |_| Ok(asked.clone())));
    }

    fn toggle_field(&self) -> field::Field {
        let on_by_default = self.writer.omitted_default == Some(Data::Bool(true));
        let on = self.current.as_ref().map_or(on_by_default, Data::is_truthy);
        let mut field = field::Field::toggle(self.spec().label, on);
        let switched = self.writer.unless_default(Data::Bool(!on));
        field.handlers.press = Some(self.writer.on_event(switched));
        field
    }

    fn number_field(&self, lowest: Option<i64>, highest: Option<i64>) -> field::Field {
        let default = self.writer.omitted_default.as_ref().and_then(Data::as_i64);
        let own = self.current.as_ref().and_then(Data::as_i64);
        let mut field = field::Field::number(NumberField {
            label: self.spec().label,
            number: own.or(default),
            lowest,
            highest,
            start: default.or(lowest).unwrap_or(0),
            shown: None,
            ..NumberField::default()
        });
        field.handlers.change = Some(self.writer.on_change());
        field
    }

    /// One of the schema's choices, stepped and picked among them alone.
    fn choice_field(&self, choices: Vec<String>) -> field::Field {
        let spec = self.spec();
        let own = self.current_text().filter(|text| !text.is_empty());
        let shown = match &own {
            Some(own) => spec.choice_labels.label(own),
            None if spec.inherited.is_some() => self.unset_text(),
            None => self.unset_choice_label(),
        };
        let current = own
            .or_else(|| self.inherited_value())
            .unwrap_or_else(|| self.fallback_text());
        let mut names = Vec::new();
        for choice in &choices {
            names.push(spec.choice_labels.label(choice));
        }
        let mut choices = choices;
        if let Some(none) = spec.none_label {
            choices.insert(0, FROM_ABOVE.to_string());
            names.insert(0, none.to_string());
        }
        let made = field::Field::choice(ChoiceField {
            label: spec.label,
            choices,
            current: &current,
            shown: Some(shown),
            ..ChoiceField::default()
        });
        let mut field = made.with_choice_labels(names);
        field.handlers.change = Some(self.writer.on_change());
        field
    }

    /// What a choice shows where its owner has written none: the choice that leaves it out, or the value the file
    /// leaves out.
    fn unset_choice_label(&self) -> String {
        let spec = self.spec();
        match spec.none_label {
            Some(none) => none.to_string(),
            None => spec.choice_labels.label(&self.fallback_text()),
        }
    }

    /// The value the setting has where its owner has written none: the one its presentation says it is assumed to
    /// have, or the one the file leaves out.
    fn fallback_text(&self) -> String {
        let assumed = self.spec().fallback.map(|plain| plain_data(&plain));
        match assumed.as_ref().and_then(Data::as_str) {
            Some(assumed) => assumed.to_string(),
            None => self.default_text(),
        }
    }

    /// A line of text, typed with ENTER and blanked with Bksp.
    fn text_field(&self) -> field::Field {
        let current = self.current_text().unwrap_or_default();
        let mut field = field::Field::text(self.spec().label, &current, "");
        field.handlers.change = Some(self.writer.on_change());
        field
    }

    /// The value the file leaves out, as text.
    fn default_text(&self) -> String {
        let default = self.writer.omitted_default.as_ref().and_then(Data::as_str);
        default.unwrap_or_default().to_string()
    }

    /// One of the schema's choices or the value from above, which the picker's first row and Bksp give back: `[` and
    /// `]` step through the picker's rows.
    fn picker_field(&self, choices: &[String], given: ResetOption) -> field::Field {
        let spec = self.spec();
        let shown = match self.current_text() {
            Some(own) => spec.choice_labels.label(&own),
            None => self.unset_text(),
        };
        let asked = self.choices_question(choices, given);
        let mut field = field::Field::custom(spec.label, &shown).with_adjust();
        if let Some(mut steps) = Steps::of_picker(asked.clone()) {
            steps.ends = spec.at_ends;
            field.handlers.step = Some(Rc::new(move |_, offset| steps.stepped(offset)));
        }
        Self::attach_question(&mut field, asked);
        self.attach_reset(&mut field);
        field.handlers.change = Some(self.writer.on_change());
        field
    }

    /// The picker of the schema's choices after the row that gives the setting back, each row saying what it does where
    /// the presentation describes the choices.
    fn choices_question(&self, choices: &[String], given: ResetOption) -> Question {
        let spec = self.spec();
        let mut options = vec![given.option.to_string()];
        options.extend(choices.iter().map(|each| spec.choice_labels.label(each)));
        if let Some(descriptions) = spec.descriptions {
            let mut text = vec![given.description.to_string()];
            text.extend(choices.iter().map(|each| named_in(descriptions, each)));
            let rows: Vec<(String, String)> = options.into_iter().zip(text).collect();
            options = lined_up(&rows);
        }
        let mut values = vec![FROM_ABOVE.to_string()];
        values.extend(choices.iter().cloned());
        let current = self.current_text().unwrap_or_default();
        Question::choice_starting_at(spec.title(), options, values, &current)
    }

    /// A name of something of the set, picked among the names offered after the row that gives the setting back; where
    /// nothing is offered and the presentation says why, ENTER says so in a dialog.
    fn named_field(&self, offered: fn(&App, &O) -> Vec<String>) -> field::Field {
        let spec = self.spec();
        let own = self.current_text();
        let shown = own.clone().unwrap_or_else(|| self.unset_text());
        let mut field = field::Field::custom(spec.label, &shown);
        let names = sorted_names(&offered(self.context.app, self.context.owner));
        match spec.no_choices_explanation {
            Some(explained) if names.is_empty() => {
                field.enter = Some(Enter::OpensPicker);
                field.handlers.open = Some(Rc::new(move |app| explained.show(app)));
            }
            _ => {
                let title = spec.title();
                let asked = match spec.reset {
                    Some(given) => {
                        name_or_above_question(title, given.option, names, own.as_deref())
                    }
                    None => name_question(title, names, own.as_deref()),
                };
                Self::attach_question(&mut field, asked);
            }
        }
        self.attach_reset(&mut field);
        field.handlers.change = Some(self.writer.on_change());
        field
    }

    /// The owner's name as shown: its own, cut where long, or what it shows without one.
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

    /// A field its presentation made, storing what its keys make of it as any setting is stored, a number or a choice
    /// written unless it is the value the file leaves out and Bksp taking it out of the file, where the field says
    /// nothing else of them.
    fn with_default_store_handlers(&self, mut field: field::Field) -> field::Field {
        if field.handlers.change.is_none() {
            field.handlers.change = Some(self.writer.on_change());
        }
        if field.clear.is_some() && field.handlers.clear.is_none() {
            field.handlers.clear = Some(self.writer.on_event(None));
        }
        field
    }

    /// The field of the setting's kind.
    fn field(&self) -> field::Field {
        let spec = self.spec();
        if let Some(made) = spec.build_with {
            return self.with_default_store_handlers(made(self.context.app, self.context.owner));
        }
        if let Some(offered) = spec.choices {
            return self.named_field(offered);
        }
        match self.schema {
            Some(Described::Flag { .. }) => self.toggle_field(),
            Some(Described::Text { .. }) => self.text_field(),
            Some(Described::WholeNumber {
                lowest, highest, ..
            }) => self.number_field(*lowest, *highest),
            Some(Described::Choice { choices, .. }) => {
                let choices = stored_choices(choices);
                match spec.reset {
                    Some(given) => self.picker_field(&choices, given),
                    None => self.choice_field(choices),
                }
            }
            Some(Described::Checked {
                check: Check::Name, ..
            }) => self.name_field(),
            _ => field::Field::custom(spec.label, &self.unset_text()),
        }
    }
}

/// A new name asked for the page's owner: its setting's, or the name it is listed by in a section of the set.
pub(crate) enum RenameAction<O> {
    Setting(Box<NamePrompt<O>>),
    Listed {
        section: &'static str,
        name: String,
        prompt: &'static str,
    },
}

impl<O: Owner> RenameAction<O> {
    /// What ENTER on a layout's name asks, where the layout has one.
    pub(crate) fn of(
        layout: PageLayout<O>,
        context: &OwnerContext<'_, O>,
    ) -> Option<RenameAction<O>> {
        match layout.name? {
            NameLayout::Setting(setting) => {
                let asked = NamePrompt::of(&FieldLayout::of(setting), context);
                Some(RenameAction::Setting(Box::new(asked)))
            }
            NameLayout::Listed {
                section,
                name,
                prompt,
            } => Some(RenameAction::Listed {
                section,
                name,
                prompt,
            }),
        }
    }

    /// Ask for the name and store what is typed.
    pub(crate) fn ask(self, app: &mut App) {
        match self {
            RenameAction::Setting(asked) => asked.ask(app),
            RenameAction::Listed {
                section,
                name,
                prompt,
            } => ask_rename(app, section, &name, prompt),
        }
    }
}

/// A new name asked for a setting that names the page's owner: the prompt's title, the name the prompt opens on, the
/// most characters a name takes, the names it cannot be, and how it is stored.
pub(crate) struct NamePrompt<O> {
    prompt: &'static str,
    name: String,
    most: usize,
    taken: Vec<String>,
    writer: SettingWriter<O>,
}

impl<O: Owner> NamePrompt<O> {
    /// What ENTER on the field of a setting that names the owner asks.
    fn of(name: &FieldLayout, context: &OwnerContext<'_, O>) -> NamePrompt<O> {
        let bound = BoundSetting::of(name, context);
        let spec = bound.spec();
        let prompt_initial = spec.prompt_initial;
        let taken = spec.taken_names;
        NamePrompt {
            prompt: spec.title(),
            name: prompt_initial.map_or_else(
                || bound.name_text(),
                |name| name(context.app, context.owner),
            ),
            most: spec.max_length,
            taken: taken.map_or(Vec::new(), |taken| taken(context.app, context.owner)),
            writer: bound.writer,
        }
    }

    /// Ask for the name and store what is typed.
    fn ask(self, app: &mut App) {
        let writer = self.writer;
        let rename = SongRename {
            prompt: self.prompt,
            name: &self.name,
            most: self.most,
            taken: self.taken,
            store: Box::new(move |app, new| writer.write(app, Some(Data::text(new)))),
        };
        ask_song_name(app, rename);
    }
}

fn build_column<O: Owner>(column: &ColumnLayout, context: &OwnerContext<'_, O>) -> TabColumn {
    let mut fields = Vec::new();
    for field in &column.fields {
        fields.push(BoundSetting::of(field, context).field());
    }
    TabColumn::new(column.heading, fields)
}

/// A field of a tab that lays out its own fields, storing in the page's owner the setting it names: each of its
/// events that has no handler writes what the event makes of the field, and so do its cells'.
fn store_in_owner<O: Owner>(mut field: field::Field, owner: &O) -> field::Field {
    field.control.map_cells(&|cell| store_in_owner(cell, owner));
    let Some(setting) = field.writes.clone() else {
        return field;
    };
    let control = field.control.cloned();
    let owner = owner.clone();
    let store: OnEdit = Rc::new(move |app, edit| {
        if let Some(value) = control.value_to_store(edit) {
            owner.write(app, &setting, value);
        }
    });
    with_default_edit_handlers(field, store)
}

/// Fields of a tab that lays out its own, each storing in the page's owner the setting it names.
fn store_fields_in_owner<O: Owner>(fields: Vec<field::Field>, owner: &O) -> Vec<field::Field> {
    fields
        .into_iter()
        .map(|field| store_in_owner(field, owner))
        .collect()
}

/// A tab that lays out its own fields, each of them storing in the page's owner the setting it names.
fn build_custom_tab<O: Owner>(mut tab: tab_box::Tab, owner: &O) -> tab_box::Tab {
    tab.top = store_fields_in_owner(tab.top, owner);
    for column in &mut tab.columns {
        column.fields = store_fields_in_owner(std::mem::take(&mut column.fields), owner);
        for beside in &mut column.beside {
            let field = beside.field.take();
            beside.field = field.map(|field| store_in_owner(field, owner));
        }
    }
    tab
}

fn build_tab<O: Owner>(tab: TabLayout, context: &OwnerContext<'_, O>) -> tab_box::Tab {
    match tab {
        TabLayout::Custom(made) => build_custom_tab(made, context.owner),
        TabLayout::Columns { label, columns } => {
            let mut built = Vec::new();
            for column in columns {
                built.push(build_column(&column, context));
            }
            tab_box::Tab::new(label, built)
        }
    }
}

fn build_button<O: Owner>(button: ButtonLayout<O>, context: &OwnerContext<'_, O>) -> field::Field {
    let ButtonLayout { mut face, press } = button;
    let owner = context.owner.clone();
    face.handlers.press = Some(Rc::new(move |app| press(app, &owner)));
    face
}

fn node(field: field::Field) -> Node {
    Node::Field(Box::new(field))
}

/// A layout's Name field, where it has one.
fn name_field<O: Owner>(
    layout: &PageLayout<O>,
    context: &OwnerContext<'_, O>,
) -> Option<field::Field> {
    match layout.name.as_ref()? {
        NameLayout::Setting(setting) => {
            Some(BoundSetting::of(&FieldLayout::of(setting), context).name_field())
        }
        NameLayout::Listed { name, .. } => Some(field::Field::name(name)),
    }
}

/// A layout as the settings framework's nodes: the list's rows, the settings outside any tab, the tab box, then the
/// buttons. The name stands at the top of the first tab, so that every tab has the rows it would take above the box,
/// or first on a page without tabs.
pub(crate) fn build_nodes<O: Owner>(
    layout: PageLayout<O>,
    context: &OwnerContext<'_, O>,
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
        nodes.push(Node::TabBox(TabBox {
            label: labels::MSG_TABS_LABEL.to_string(),
            tabs,
        }));
    }
    for button in layout.buttons {
        nodes.push(node(build_button(button, context)));
    }
    nodes
}
