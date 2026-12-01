// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's page: its name,
//! whether it is enabled, its mode where it has one, then each column of its plugin's view as fields.

mod made;
mod tables;
mod view_fields;
mod writing;

use std::rc::Rc;

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::plugins::PLUGINS;
use llamatron_names::{fill, spec, words};
use llamatron_strings::{labels, marks, messages, named};

pub use self::made::Made;
pub use self::view_fields::ROMAN_NUMERALS;
pub(crate) use self::writing::octave_limits;
pub use self::writing::view_write;
use self::writing::{drift_choices, plain_text, setting_limits};
use crate::dialogs::rename::ask_rename;
use crate::fields::field::{Edit, Field};
use crate::fields::handlers::with_edit_handlers;
use crate::fields::question::Question;
use crate::keybindings::{KeyClass, PluginEditor as Keys};
use crate::pages::field_page::{map_fields, Form, Node};
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::generators_page::listed_kinds;
use crate::tables::generator_views::SettingView;
use crate::ui::app::App;
use crate::ui::page::{Identity, Named};
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};

/// The shapes' least and most percent where a shape names none of its own, and the percent that leaves a note as it is;
/// and a scale's third and fifth, two and four steps above a degree.
const LEAST_SHAPE_PERCENT: i64 = 10;
const MOST_SHAPE_PERCENT: i64 = 200;
const THIRD_STEPS: i64 = 2;
const FIFTH_STEPS: i64 = 4;

/// The highest a shape's start or end may be, in percent, for Density and for Swell.
const MOST_DENSITY_PERCENT: i64 = 100;
const MOST_SWELL_PERCENT: i64 = 200;

/// How many steps an arpeggiator's offsets start with when its Offsets field first opens them.
const NEW_OFFSET_STEPS: usize = 8;

#[derive(Clone)]
pub struct PluginEditor {
    pub kind: &'static str,
    pub name: String,
}

/// A plugin's word for what its page edits.
pub fn caption_word(kind: &str) -> &'static str {
    use llamatron_strings::plugin_texts::{
        arp, chords, drift, guitarify, hocket, musician, phrasing, shapes, timing,
    };
    match kind {
        words::ARP => arp::MSG_CAPTION_WORD,
        words::CHORDS => chords::MSG_CAPTION_WORD,
        spec::DRIFT => drift::MSG_CAPTION_WORD,
        words::GUITARIFY => guitarify::MSG_CAPTION_WORD,
        words::HOCKET => hocket::MSG_CAPTION_WORD,
        words::MUSICIAN => musician::MSG_CAPTION_WORD,
        words::PHRASING => phrasing::MSG_CAPTION_WORD,
        words::SHAPES => shapes::MSG_CAPTION_WORD,
        _ => timing::MSG_CAPTION_WORD,
    }
}

/// A cell of a generator's table, which no view shows: the field it is made as and the setting it writes.
struct Cell {
    field: Field,
    setting: String,
}

impl PluginEditor {
    /// A cell of a table, which no view shows, with handlers writing the setting it names; any other field as it is.
    fn cell_handled(&self, field: Field) -> Field {
        if field.handlers.change.is_some() {
            return field;
        }
        let Some(setting) = field.writes.clone() else {
            return field;
        };
        let editor = self.clone();
        let asker = self.clone();
        let label = field.label.clone();
        let asked = setting.clone();
        let cell = Cell {
            field: field.clone(),
            setting,
        };
        with_edit_handlers(
            field,
            Rc::new(move |app: &mut App, edit: &Edit| editor.edit_cell(app, &cell, edit.clone())),
        )
        .asks(move |app| asker.cell_asked(app, &label, &asked))
    }

    /// Write one of the generator's settings, or take it out of the file with None.
    fn write(&self, app: &mut App, setting: &str, value: Option<Data>) {
        let (section, name) = (self.section(), self.name.clone());
        app.document.change_set(|setlist| {
            if let Some(settings) = setlist.get_generator_mut(section, &name) {
                settings.set_written(setting, value);
            }
        });
    }

    /// Where the generator lives: the set's section of its kind, by its name.
    fn home(&self) -> GeneratorHome {
        GeneratorHome::Named {
            section: self.section(),
            name: self.name.clone(),
        }
    }

    fn section(&self) -> &'static str {
        PLUGINS
            .iter()
            .find(|plugin| plugin.name == self.kind)
            .map_or("", |plugin| plugin.section)
    }
}

impl Named for PluginEditor {
    fn name(&self) -> &'static str {
        "PluginEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for PluginEditor {
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        let section = self.section();
        crate::ui::page::follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        crate::ui::page::named_exists(app, self.section(), &self.name)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::GENERATORS.to_string(),
            named(
                labels::MSG_ITEM_CRUMB,
                &[(fill::NAME, self.name.as_str().into())],
            ),
        ]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (
                    fill::WHAT,
                    caption_word(self.kind).to_uppercase().as_str().into(),
                ),
                (fill::NAME, self.name.as_str().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }
}

impl Form for PluginEditor {
    /// ENTER on the Name field and F2 ask for a new name for the generator, refusing an empty one or one already taken.
    fn rename(&self, app: &mut App) -> Option<()> {
        let label = listed_kinds()
            .into_iter()
            .find(|(kind, ..)| *kind == self.kind)
            .map_or("", |(_, _, label)| label);
        let prompt = named(
            messages::MSG_RENAME_GENERATOR_PROMPT,
            &[(fill::LABEL, label.into())],
        );
        ask_rename(app, self.section(), &self.name, &prompt);
        Some(())
    }

    fn edited_kind(&self) -> String {
        self.kind.to_string()
    }

    fn slot_keys(
        &self,
    ) -> Option<(
        &'static crate::keybindings::Binding,
        &'static crate::keybindings::Binding,
    )> {
        Some((&Keys::SLOT_LESS, &Keys::SLOT_MORE))
    }

    fn form(&self, app: &App) -> Vec<Node> {
        let nodes = self
            .made(app)
            .into_iter()
            .map(|field| Node::Field(Box::new(field)))
            .collect();
        map_fields(nodes, &|field| self.cell_handled(field))
    }

    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        Vec::new()
    }
}

/// Open the editor a view's ENTER opens on a generator of a kind wherever it lives, saying whether it had one: its
/// offsets, a row of its steps or its guitar bar, and a named generator's progression. A generator with no offsets yet
/// is given a row of them first.
pub fn open_row_editor(
    app: &mut App,
    view: &SettingView,
    kind: &'static str,
    home: GeneratorHome,
) -> bool {
    use crate::pages::generators::{
        chords_editor::ChordsEditor, guitar_bar_editor::GuitarBarEditor,
        offsets_editor::OffsetsEditor, step_row_editor::StepRowEditor,
    };
    use crate::pages::one_row_editor::OneRowEditor;
    let page: Box<dyn crate::ui::page::Page> = match *view {
        SettingView::Offsets { setting, .. } => {
            give_offsets(app, &home, setting);
            Box::new(OneRowEditor::new(OffsetsEditor { home }))
        }
        SettingView::Steps {
            setting,
            row_name,
            note,
            ..
        } => Box::new(OneRowEditor::new(StepRowEditor {
            kind,
            home,
            setting,
            row_name,
            note,
        })),
        SettingView::GuitarBar { .. } => Box::new(OneRowEditor::new(GuitarBarEditor { home })),
        // A progression is a named generator's alone: no track or clip builds one in.
        SettingView::Progression { .. } => {
            let GeneratorHome::Named { section, name } = home else {
                return false;
            };
            Box::new(OneRowEditor::new(ChordsEditor {
                section,
                name,
                edited_row: 0,
            }))
        }
        _ => return false,
    };
    app.show_page(page);
    true
}

/// Give a generator a row of offsets, each moving nothing, where it has none.
fn give_offsets(app: &mut App, home: &GeneratorHome, setting: &str) {
    let written = home.setting(app, setting);
    if written.is_some_and(|value| !value.is_null()) {
        return;
    }
    let row = Data::List(vec![Data::Whole(0); NEW_OFFSET_STEPS]);
    home.set_setting(app, setting, Some(row));
}

impl PluginEditor {
    /// A setting of the generator as written.
    fn cell_written(&self, app: &App, setting: &str) -> Option<Data> {
        let setlist = app.document.get_setlist();
        let settings = setlist.get_generator(self.section(), &self.name)?;
        settings.get_written(setting).cloned()
    }

    /// What ENTER on a cell of the table asks for, titled by its label: a picker of its scales or roots, or none, or a
    /// prompt for its number within its setting's bounds.
    fn cell_asked(&self, app: &App, label: &str, setting: &str) -> Question {
        let written = self.cell_written(app, setting);
        if Self::chooses_a_name(setting) {
            let current = written.as_ref().and_then(Data::as_str).unwrap_or("");
            return name_asked(app, label, setting, current);
        }
        let number = written.as_ref().and_then(Data::as_i64).unwrap_or(0);
        let (lowest, highest) = setting_limits(self.kind, setting);
        let words = [
            (fill::ROW, label.into()),
            (fill::LOW, lowest.into()),
            (fill::HIGH, highest.into()),
        ];
        Question::Number {
            title: named(messages::MSG_NUMBER_PROMPT, &words),
            value: number,
            lowest: Some(lowest),
            highest: Some(highest),
        }
    }

    /// Whether a cell of the table chooses a scale or a root, rather than holding a number.
    fn chooses_a_name(setting: &str) -> bool {
        setting.ends_with("_scale") || setting.ends_with("_root")
    }

    /// An edit of a cell of the table: a scale or a root chosen or stepped, or a number typed or stepped within its
    /// setting's bounds, nothing written for none or 0.
    fn edit_cell(&self, app: &mut App, cell: &Cell, edit: Edit) {
        let setting = cell.setting.as_str();
        let written = self.cell_written(app, setting);
        let name = written.as_ref().and_then(Data::as_str).map(str::to_string);
        let number = written.as_ref().and_then(Data::as_i64).unwrap_or(0);
        let (lowest, highest) = setting_limits(self.kind, setting);
        let as_number = |number: i64| (number != 0).then_some(Data::whole(number));
        match edit {
            Edit::Clear => self.write(app, setting, None),
            Edit::Choice(chosen) => {
                self.write(
                    app,
                    setting,
                    (!chosen.is_empty()).then_some(Data::Text(chosen)),
                );
            }
            Edit::Number(number) => self.write(app, setting, as_number(number)),
            Edit::Adjust(offset) if Self::chooses_a_name(setting) => {
                let mut choices = vec![None];
                choices.extend(drift_choices(app, setting).into_iter().map(Some));
                let place = choices
                    .iter()
                    .position(|choice| *choice == name)
                    .unwrap_or(0) as i64;
                let chosen =
                    choices[(place + offset).clamp(0, choices.len() as i64 - 1) as usize].clone();
                self.write(app, setting, chosen.map(Data::Text));
            }
            Edit::Adjust(offset) => {
                self.write(
                    app,
                    setting,
                    as_number((number + offset).clamp(lowest, highest)),
                );
            }
            edit => {
                if let Some(value) = cell.field.written(&edit) {
                    self.write(app, setting, value);
                }
            }
        }
    }

    /// The page's fields.
    fn made(&self, app: &App) -> Vec<Field> {
        let Some(settings) = app
            .document
            .get_setlist()
            .get_generator(self.section(), &self.name)
        else {
            return Vec::new();
        };
        let data = settings.written_data();
        let Some(mut made) = Made::of(app, self.kind, data, &self.home()) else {
            return Vec::new();
        };
        let view = made.view;
        let mut fields = vec![Field::name(&self.name), made.enabled_field()];
        let mode = view.mode.map(|mode| made.chosen(mode));
        if let Some(mode_view) = view.mode {
            fields.extend(made.fields_of(mode_view));
        }
        for column in view.columns {
            if !column.modes.is_empty()
                && !column
                    .modes
                    .iter()
                    .any(|each| Some(plain_text(each)) == mode)
            {
                continue;
            }
            for setting in column.settings {
                fields.extend(made.fields_of(setting));
            }
        }
        fields
    }
}

/// The picker of the scale or root a cell of the table takes, or none, titled by the cell's label and opening on the
/// current one.
fn name_asked(app: &App, label: &str, setting: &str, current: &str) -> Question {
    let choices = drift_choices(app, setting);
    let mut options = vec![marks::MSG_NONE_SHOWN.to_string()];
    options.extend(choices.iter().cloned());
    let mut answers = vec![String::new()];
    answers.extend(choices);
    Question::choice_on(label, options, answers, current)
}
