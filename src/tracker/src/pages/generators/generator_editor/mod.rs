// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's page: its name,
//! whether it is enabled, its mode where it has one, then each column of its kind's view as fields.

mod generator_fields;
mod tables;
mod view_fields;
mod views;
mod writing;

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_names::{fill, generator_names, spec};
use llamatron_strings::{labels, messages, named};

use self::generator_fields::shows_in;
pub use self::generator_fields::GeneratorFieldBuilder;
pub(crate) use self::views::{acting, ROMAN_NUMERALS};
pub(crate) use self::writing::octave_limits;
use crate::dialogs::rename::ask_rename;
use crate::document::history::Renames;
use crate::fields::field::Field;
use crate::fields::field_page::{Form, Node};
use crate::fields::settings_target::SettingsTarget;
use crate::keybindings::{Binding, GeneratorEditor as Keys, KeyClass};
use crate::page_core::app::App;
use crate::page_core::page::{
    editing_caption, follow_name, item_crumb, named_exists, Identity, Named,
};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::generators_page::listed_kinds;
use crate::screen::text::Text;
use crate::screen::themes::{self, Color};

/// The shapes' least and most percent where a shape names none of its own.
const LEAST_SHAPE_PERCENT: i64 = 10;
const MOST_SHAPE_PERCENT: i64 = 200;

/// The highest a shape's start or end may be, in percent, for Density and for Swell.
const MOST_DENSITY_PERCENT: i64 = 100;
const MOST_SWELL_PERCENT: i64 = 200;

/// How many steps an arpeggiator's offsets start with when its Offsets field first opens them.
const NEW_OFFSET_STEPS: usize = 8;

#[derive(Clone)]
pub struct GeneratorEditor {
    pub kind: &'static str,
    pub name: String,
}

/// A generator kind's word for what its page edits.
pub fn caption_word(kind: &str) -> &'static str {
    use llamatron_strings::generator_texts::{
        arp, chords, drift, guitarify, hocket, musician, phrasing, shapes, timing,
    };
    match kind {
        generator_names::ARP => arp::MSG_CAPTION_WORD,
        generator_names::CHORDS => chords::MSG_CAPTION_WORD,
        spec::DRIFT => drift::MSG_CAPTION_WORD,
        generator_names::GUITARIFY => guitarify::MSG_CAPTION_WORD,
        generator_names::HOCKET => hocket::MSG_CAPTION_WORD,
        generator_names::MUSICIAN => musician::MSG_CAPTION_WORD,
        generator_names::PHRASING => phrasing::MSG_CAPTION_WORD,
        generator_names::SHAPES => shapes::MSG_CAPTION_WORD,
        _ => timing::MSG_CAPTION_WORD,
    }
}

impl GeneratorEditor {
    /// Where the generator lives: the set's section of its kind, by its name.
    fn generator_ref(&self) -> GeneratorRef {
        GeneratorRef::Named {
            section: self.section(),
            name: self.name.clone(),
        }
    }

    fn section(&self) -> &'static str {
        GENERATOR_REGISTRY
            .iter()
            .find(|entry| entry.name == self.kind)
            .map_or("", |entry| entry.section)
    }
}

impl Named for GeneratorEditor {
    fn name(&self) -> &'static str {
        "GeneratorEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for GeneratorEditor {
    fn follow_renames(&mut self, renames: &Renames) {
        let section = self.section();
        follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        named_exists(app, self.section(), &self.name)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::GENERATORS.to_string(),
            item_crumb(self.name.as_str()),
        ]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        Some(editing_caption(
            &caption_word(self.kind).to_uppercase(),
            self.name.as_str(),
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }
}

impl Form for GeneratorEditor {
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

    fn slot_keys(&self) -> Option<(&'static Binding, &'static Binding)> {
        Some((&Keys::SLOT_LESS, &Keys::SLOT_MORE))
    }

    fn form(&self, app: &App) -> Vec<Node> {
        self.made(app)
            .into_iter()
            .map(|field| Node::Field(Box::new(field)))
            .collect()
    }

    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        Vec::new()
    }
}

/// Give a generator a row of offsets, each moving nothing, where it has none.
fn give_offsets(app: &mut App, generator_ref: &GeneratorRef, setting: &str) {
    let written = generator_ref.stored_value(&app.document, setting);
    if written.is_some_and(|value| !value.is_null()) {
        return;
    }
    let row = Data::List(vec![Data::Whole(0); NEW_OFFSET_STEPS]);
    generator_ref.write(app, setting, Some(row));
}

impl GeneratorEditor {
    /// The page's fields: the generator's name, whether it is on, its mode where it has one, then the settings of
    /// each column its mode shows.
    fn made(&self, app: &App) -> Vec<Field> {
        let setlist = app.document.setlist();
        let Some(settings) = setlist.generator(self.section(), &self.name) else {
            return Vec::new();
        };
        let data = settings.written_data();
        let Some(mut made) = GeneratorFieldBuilder::of(app, self.kind, data, &self.generator_ref())
        else {
            return Vec::new();
        };
        let view = made.view;
        let mut fields = vec![Field::name(&self.name), made.enabled_field()];
        let mode = made.mode();
        if let Some(mode_view) = view.mode {
            fields.extend(made.fields_of(mode_view));
        }
        for column in view.columns {
            if shows_in(column, mode.as_deref()) {
                fields.extend(made.column_fields(column));
            }
        }
        fields
    }
}

#[cfg(test)]
mod tests;
