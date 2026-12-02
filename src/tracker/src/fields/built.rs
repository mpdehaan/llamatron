// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a settings page says it shows, built into the fields the settings framework draws and presses. Each field is
//! made from its setting alone: the schema gives its kind, its range, its choices and its default, its presentation
//! its label and names, and its owner the value it has now; what every key does to it, and how it is stored, is said
//! here once for the whole program.

use std::rc::Rc;

use llamatron_model::file::data::Data;
use llamatron_model::schema::checking::plain_data;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_model::schema::tables::settings::{Check, Described, Plain};
use llamatron_strings::{labels, marks};

use crate::dialogs::rename::{ask_rename, ask_song_name, SongRename};
use crate::document::settings::{named_in, sorted_names};
use crate::fields::field::{self, ChoiceField, Edit, Enter, NumberField, Steps};
use crate::fields::field_page::Node;
use crate::fields::handlers::{with_default_edit_handlers, OnEdit, OnEvent};
use crate::fields::layout::{Button, Column, Field, Layout, Name, Tab};
use crate::fields::name_list;
use crate::fields::owner::Owner;
use crate::fields::pickers::{lined_up, name_asked, name_or_above_asked, FROM_ABOVE};
use crate::fields::presentation::{GivenBack, Presentation};
use crate::fields::question::Question;
use crate::fields::tab_box::{self, TabBox, TabColumn};
use crate::page_core::app::App;
use crate::screen::text::cell_width;
use crate::widgets::controls::from_above::FromAbove;

/// Where a layout is built: the app it reads, and the owner whose settings it shows.
pub(crate) struct At<'a, O> {
    pub(crate) app: &'a App,
    pub(crate) owner: &'a O,
}

/// A setting of an owner as it is stored: the value left out of the file, and what storing does.
#[derive(Clone)]
struct Stored<O> {
    owner: O,
    presentation: Presentation<O>,
    left_out: Option<Data>,
}

impl<O: Owner> Stored<O> {
    fn write(&self, app: &mut App, value: Option<Data>) {
        self.presentation.store(app, &self.owner, value);
    }

    /// A value as the file keeps it: None for the value the file leaves out.
    fn kept(&self, value: Data) -> Option<Data> {
        (Some(&value) != self.left_out.as_ref()).then_some(value)
    }

    /// A text typed as the file keeps it: trimmed, and None for an empty one.
    fn typed(&self, text: &str) -> Option<Data> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        self.kept(Data::text(text))
    }

    /// Store what a key made of the setting: a number, a choice, or the picker's first row, which gives it back.
    fn change(&self, app: &mut App, change: &Edit) {
        match change {
            Edit::Number(number) => self.write(app, self.kept(Data::whole(*number))),
            Edit::Choice(chosen) if chosen == FROM_ABOVE => self.write(app, None),
            Edit::Choice(chosen) => self.write(app, self.kept(Data::text(chosen))),
            Edit::Text(text) => self.write(app, self.typed(text)),
            _ => {}
        }
    }

    fn on_change(&self) -> OnEdit {
        let stored = self.clone();
        Rc::new(move |app, change| stored.change(app, change))
    }

    /// What an event that stores one value does, None taking the setting out of the file.
    fn on_event(&self, value: Option<Data>) -> OnEvent {
        let stored = self.clone();
        Rc::new(move |app| stored.write(app, value.clone()))
    }
}

/// A setting of an owner as it stands now: where it is built, how it is stored, what the schema
/// says of it, and the value its owner has written.
struct Bound<'a, O> {
    at: &'a At<'a, O>,
    stored: Stored<O>,
    described: Option<&'static Described>,
    written: Option<Data>,
}

/// The value the schema leaves out of the file, where it names one.
fn schema_default(described: Option<&Described>) -> Option<Plain> {
    match described {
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
fn written_choices(choices: &[Plain]) -> Vec<String> {
    let mut written = Vec::new();
    for choice in choices {
        if let Plain::Text(text) = choice {
            written.push(text.to_string());
        }
    }
    written
}

impl<'a, O: Owner> Bound<'a, O> {
    fn of(field: &Field, at: &'a At<'a, O>) -> Bound<'a, O> {
        let presentation = at.owner.presentation(field.setting);
        let described = at.owner.described(field.setting);
        let default = presentation.left_out.or(schema_default(described));
        let stored = Stored {
            owner: at.owner.clone(),
            presentation,
            left_out: default.map(|plain| plain_data(&plain)),
        };
        let document = &at.app.document;
        Bound {
            at,
            stored,
            described,
            written: at.owner.written(document, field.setting).cloned(),
        }
    }

    fn presentation(&self) -> Presentation<O> {
        self.stored.presentation
    }

    /// The owner's own value as text, where it has written one.
    fn written_text(&self) -> Option<String> {
        let text = self.written.as_ref()?.as_str()?;
        Some(text.to_string())
    }

    /// The value from above, as the file writes it, where the setting takes one.
    fn inherited_value(&self) -> Option<String> {
        let inherited = self.presentation().inherited?;
        Some((inherited.value)(self.at.app, self.at.owner))
    }

    /// What the field shows where its owner has no value of its own: what it says for itself, the value from above
    /// with where it comes from, or what Bksp gives back.
    fn absent_shown(&self) -> String {
        let presentation = self.presentation();
        let said = presentation
            .absent
            .and_then(|absent| absent(self.at.app, self.at.owner));
        if let Some(said) = said {
            return said;
        }
        if let Some(inherited) = presentation.inherited {
            let value = (inherited.value)(self.at.app, self.at.owner);
            let from_above = FromAbove {
                value: &presentation.names.shown(&value),
                above: inherited.above,
            };
            return from_above.shown();
        }
        let given = presentation.given_back;
        given.map_or("", |given| given.option).to_string()
    }

    /// The field with Bksp giving the setting back, where its presentation says what Bksp gives back.
    fn gives_back(&self, field: &mut field::Field) {
        let Some(given) = self.presentation().given_back else {
            return;
        };
        field.clear = Some(given.legend.to_string());
        field.handlers.clear = Some(self.stored.on_event(None));
    }

    /// The field with ENTER opening a picker.
    fn asks(field: &mut field::Field, asked: Question) {
        field.enter = Some(Enter::OpensPicker);
        field.handlers.question = Some(Rc::new(move |_| Ok(asked.clone())));
    }

    fn toggle_field(&self) -> field::Field {
        let on_unless_written = self.stored.left_out == Some(Data::Bool(true));
        let on = self
            .written
            .as_ref()
            .map_or(on_unless_written, Data::is_truthy);
        let mut field = field::Field::toggle(self.presentation().label, on);
        let switched = self.stored.kept(Data::Bool(!on));
        field.handlers.press = Some(self.stored.on_event(switched));
        field
    }

    fn number_field(&self, lowest: Option<i64>, highest: Option<i64>) -> field::Field {
        let default = self.stored.left_out.as_ref().and_then(Data::as_i64);
        let own = self.written.as_ref().and_then(Data::as_i64);
        let mut field = field::Field::number(NumberField {
            label: self.presentation().label,
            number: own.or(default),
            lowest,
            highest,
            start: default.or(lowest).unwrap_or(0),
            shown: None,
            ..NumberField::default()
        });
        field.handlers.change = Some(self.stored.on_change());
        field
    }

    /// One of the schema's choices, stepped and picked among them alone.
    fn choice_field(&self, choices: Vec<String>) -> field::Field {
        let presentation = self.presentation();
        let own = self.written_text().filter(|text| !text.is_empty());
        let shown = match &own {
            Some(own) => presentation.names.shown(own),
            None if presentation.inherited.is_some() => self.absent_shown(),
            None => self.left_out_shown(),
        };
        let current = own
            .or_else(|| self.inherited_value())
            .unwrap_or_else(|| self.unwritten_text());
        let mut names = Vec::new();
        for choice in &choices {
            names.push(presentation.names.shown(choice));
        }
        let mut choices = choices;
        if let Some(none) = presentation.none_shown {
            choices.insert(0, FROM_ABOVE.to_string());
            names.insert(0, none.to_string());
        }
        let made = field::Field::choice(ChoiceField {
            label: presentation.label,
            choices,
            current: &current,
            shown: Some(shown),
            ..ChoiceField::default()
        });
        let mut field = made.with_choice_labels(names);
        field.handlers.change = Some(self.stored.on_change());
        field
    }

    /// What a choice shows where its owner has written none: the choice that leaves it out, or the value the file
    /// leaves out.
    fn left_out_shown(&self) -> String {
        let presentation = self.presentation();
        match presentation.none_shown {
            Some(none) => none.to_string(),
            None => presentation.names.shown(&self.unwritten_text()),
        }
    }

    /// The value the setting has where its owner has written none: the one its presentation says it is assumed to
    /// have, or the one the file leaves out.
    fn unwritten_text(&self) -> String {
        let assumed = self.presentation().assumed.map(|plain| plain_data(&plain));
        match assumed.as_ref().and_then(Data::as_str) {
            Some(assumed) => assumed.to_string(),
            None => self.default_text(),
        }
    }

    /// A line of text, typed with ENTER and blanked with Bksp.
    fn text_field(&self) -> field::Field {
        let current = self.written_text().unwrap_or_default();
        let mut field = field::Field::text(self.presentation().label, &current, "");
        field.handlers.change = Some(self.stored.on_change());
        field
    }

    /// The value the file leaves out, as text.
    fn default_text(&self) -> String {
        let default = self.stored.left_out.as_ref().and_then(Data::as_str);
        default.unwrap_or_default().to_string()
    }

    /// One of the schema's choices or the value from above, which the picker's first row and Bksp give back: `[` and
    /// `]` step through the picker's rows.
    fn picked_field(&self, choices: &[String], given: GivenBack) -> field::Field {
        let presentation = self.presentation();
        let shown = match self.written_text() {
            Some(own) => presentation.names.shown(&own),
            None => self.absent_shown(),
        };
        let asked = self.choices_asked(choices, given);
        let mut field = field::Field::custom(presentation.label, &shown).with_adjust();
        if let Some(mut steps) = Steps::of_picker(asked.clone()) {
            steps.ends = presentation.ends;
            field.handlers.step = Some(Rc::new(move |_, offset| steps.stepped(offset)));
        }
        Self::asks(&mut field, asked);
        self.gives_back(&mut field);
        field.handlers.change = Some(self.stored.on_change());
        field
    }

    /// The picker of the schema's choices after the row that gives the setting back, each row saying what it does where
    /// the presentation describes the choices.
    fn choices_asked(&self, choices: &[String], given: GivenBack) -> Question {
        let presentation = self.presentation();
        let mut options = vec![given.option.to_string()];
        options.extend(choices.iter().map(|each| presentation.names.shown(each)));
        if let Some(descriptions) = presentation.descriptions {
            let mut said = vec![given.described.to_string()];
            said.extend(choices.iter().map(|each| named_in(descriptions, each)));
            let rows: Vec<(String, String)> = options.into_iter().zip(said).collect();
            options = lined_up(&rows);
        }
        let mut values = vec![FROM_ABOVE.to_string()];
        values.extend(choices.iter().cloned());
        let current = self.written_text().unwrap_or_default();
        Question::choice_starting_at(presentation.title(), options, values, &current)
    }

    /// A name of something of the set, picked among the names offered after the row that gives the setting back; where
    /// nothing is offered and the presentation says why, ENTER says so in a dialog.
    fn named_field(&self, offered: fn(&App, &O) -> Vec<String>) -> field::Field {
        let presentation = self.presentation();
        let own = self.written_text();
        let shown = own.clone().unwrap_or_else(|| self.absent_shown());
        let mut field = field::Field::custom(presentation.label, &shown);
        let names = sorted_names(&offered(self.at.app, self.at.owner));
        match presentation.nothing_offered {
            Some(explained) if names.is_empty() => {
                field.enter = Some(Enter::OpensPicker);
                field.handlers.open = Some(Rc::new(move |app| explained.show(app)));
            }
            _ => {
                let title = presentation.title();
                let asked = match presentation.given_back {
                    Some(given) => name_or_above_asked(title, given.option, names, own.as_deref()),
                    None => name_asked(title, names, own.as_deref()),
                };
                Self::asks(&mut field, asked);
            }
        }
        self.gives_back(&mut field);
        field.handlers.change = Some(self.stored.on_change());
        field
    }

    /// The owner's name as shown: its own, cut where long, or what it shows without one.
    fn name_shown(&self) -> String {
        match self.written_text().filter(|name| !name.is_empty()) {
            Some(name) => cut_name(name),
            None => self.absent_shown(),
        }
    }

    fn name_field(&self) -> field::Field {
        let mut field = field::Field::name(&self.name_shown());
        self.gives_back(&mut field);
        field
    }

    /// A field its presentation made, storing what its keys make of it as any setting is stored, a number or a choice
    /// written unless it is the value the file leaves out and Bksp taking it out of the file, where the field says
    /// nothing else of them.
    fn stored_unless_handled(&self, mut field: field::Field) -> field::Field {
        if field.handlers.change.is_none() {
            field.handlers.change = Some(self.stored.on_change());
        }
        if field.clear.is_some() && field.handlers.clear.is_none() {
            field.handlers.clear = Some(self.stored.on_event(None));
        }
        field
    }

    /// The field of the setting's kind.
    fn field(&self) -> field::Field {
        let presentation = self.presentation();
        if let Some(made) = presentation.made {
            return self.stored_unless_handled(made(self.at.app, self.at.owner));
        }
        if let Some(offered) = presentation.offered {
            return self.named_field(offered);
        }
        match self.described {
            Some(Described::Flag { .. }) => self.toggle_field(),
            Some(Described::Text { .. }) => self.text_field(),
            Some(Described::WholeNumber {
                lowest, highest, ..
            }) => self.number_field(*lowest, *highest),
            Some(Described::Choice { choices, .. }) => {
                let choices = written_choices(choices);
                match presentation.given_back {
                    Some(given) => self.picked_field(&choices, given),
                    None => self.choice_field(choices),
                }
            }
            Some(Described::Checked {
                check: Check::Name, ..
            }) => self.name_field(),
            _ => field::Field::custom(presentation.label, &self.absent_shown()),
        }
    }
}

/// A new name asked for the page's owner: its setting's, or the name it is listed by in a section of the set.
pub(crate) enum Renamed<O> {
    Setting(Box<NameAsked<O>>),
    Listed {
        section: &'static str,
        name: String,
        prompt: &'static str,
    },
}

impl<O: Owner> Renamed<O> {
    /// What ENTER on a layout's name asks, where the layout has one.
    pub(crate) fn of(layout: Layout<O>, at: &At<'_, O>) -> Option<Renamed<O>> {
        match layout.name? {
            Name::Setting(setting) => {
                let asked = NameAsked::of(&Field::of(setting), at);
                Some(Renamed::Setting(Box::new(asked)))
            }
            Name::Listed {
                section,
                name,
                prompt,
            } => Some(Renamed::Listed {
                section,
                name,
                prompt,
            }),
        }
    }

    /// Ask for the name and store what is typed.
    pub(crate) fn ask(self, app: &mut App) {
        match self {
            Renamed::Setting(asked) => asked.ask(app),
            Renamed::Listed {
                section,
                name,
                prompt,
            } => ask_rename(app, section, &name, prompt),
        }
    }
}

/// A new name asked for a setting that names the page's owner: the prompt's title, the name the prompt opens on, the
/// most characters a name takes, the names it cannot be, and how it is stored.
pub(crate) struct NameAsked<O> {
    prompt: &'static str,
    name: String,
    most: usize,
    taken: Vec<String>,
    stored: Stored<O>,
}

impl<O: Owner> NameAsked<O> {
    /// What ENTER on the field of a setting that names the owner asks.
    fn of(name: &Field, at: &At<'_, O>) -> NameAsked<O> {
        let bound = Bound::of(name, at);
        let presentation = bound.presentation();
        let typed_over = presentation.typed_over;
        let taken = presentation.taken;
        NameAsked {
            prompt: presentation.title(),
            name: typed_over.map_or_else(|| bound.name_shown(), |name| name(at.app, at.owner)),
            most: presentation.longest,
            taken: taken.map_or(Vec::new(), |taken| taken(at.app, at.owner)),
            stored: bound.stored,
        }
    }

    /// Ask for the name and store what is typed.
    fn ask(self, app: &mut App) {
        let stored = self.stored;
        let rename = SongRename {
            prompt: self.prompt,
            name: &self.name,
            most: self.most,
            taken: self.taken,
            store: Box::new(move |app, new| stored.write(app, Some(Data::text(new)))),
        };
        ask_song_name(app, rename);
    }
}

fn built_column<O: Owner>(column: &Column, at: &At<'_, O>) -> TabColumn {
    let mut fields = Vec::new();
    for field in &column.fields {
        fields.push(Bound::of(field, at).field());
    }
    TabColumn::new(column.heading, fields)
}

/// A field of a tab that lays out its own fields, storing in the page's owner the setting it names: each of its
/// events that has no handler writes what the event makes of the field, and so do its cells'.
fn stored_in_owner<O: Owner>(mut field: field::Field, owner: &O) -> field::Field {
    field.cells = stored_fields(field.cells, owner);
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
fn stored_fields<O: Owner>(fields: Vec<field::Field>, owner: &O) -> Vec<field::Field> {
    let stored = fields.into_iter();
    stored.map(|field| stored_in_owner(field, owner)).collect()
}

/// A tab that lays out its own fields, each of them storing in the page's owner the setting it names.
fn made_tab<O: Owner>(mut tab: tab_box::Tab, owner: &O) -> tab_box::Tab {
    tab.top = stored_fields(tab.top, owner);
    for column in &mut tab.columns {
        column.fields = stored_fields(std::mem::take(&mut column.fields), owner);
        for beside in &mut column.beside {
            let field = beside.field.take();
            beside.field = field.map(|field| stored_in_owner(field, owner));
        }
    }
    tab
}

fn built_tab<O: Owner>(tab: Tab, at: &At<'_, O>) -> tab_box::Tab {
    match tab {
        Tab::Made(made) => made_tab(made, at.owner),
        Tab::Columns { label, columns } => {
            let mut built = Vec::new();
            for column in columns {
                built.push(built_column(&column, at));
            }
            tab_box::Tab::new(label, built)
        }
    }
}

fn built_button<O: Owner>(button: Button<O>, at: &At<'_, O>) -> field::Field {
    let Button { mut face, press } = button;
    let owner = at.owner.clone();
    face.handlers.press = Some(Rc::new(move |app| press(app, &owner)));
    face
}

fn node(field: field::Field) -> Node {
    Node::Field(Box::new(field))
}

/// A layout's Name field, where it has one.
fn name_field<O: Owner>(layout: &Layout<O>, at: &At<'_, O>) -> Option<field::Field> {
    match layout.name.as_ref()? {
        Name::Setting(setting) => Some(Bound::of(&Field::of(setting), at).name_field()),
        Name::Listed { name, .. } => Some(field::Field::name(name)),
    }
}

/// A layout as the settings framework's nodes: the list's rows, the settings outside any tab, the tab box, then the
/// buttons. The name stands at the top of the first tab, so that every tab has the rows it would take above the box,
/// or first on a page without tabs.
pub(crate) fn nodes<O: Owner>(layout: Layout<O>, at: &At<'_, O>) -> Vec<Node> {
    let mut nodes = Vec::new();
    let mut name = name_field(&layout, at);
    if layout.tabs.is_empty() {
        nodes.extend(name.take().map(node));
    }
    if let Some(list) = &layout.list {
        nodes.extend(name_list::rows(list, at).into_iter().map(node));
    }
    for field in &layout.fields {
        nodes.push(node(Bound::of(field, at).field()));
    }
    let mut tabs = Vec::new();
    for tab in layout.tabs {
        let mut built = built_tab(tab, at);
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
        nodes.push(node(built_button(button, at)));
    }
    nodes
}
