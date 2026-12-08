// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits a generator's settings.

mod generator_fields;
mod tables;
mod view_fields;
mod views;
mod writing;

use llamatron_model::objects::generators::arp::ArpSettings;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_names::{fill, generator_names, spec};
use llamatron_strings::{labels, messages, named};

use self::generator_fields::shows_in;
pub use self::generator_fields::GeneratorFieldBuilder;
pub(crate) use self::views::{view_behavior, ROMAN_NUMERALS};
pub(crate) use self::writing::octave_limits;
use crate::dialogs::rename::ask_rename;
use crate::document::history::Renames;
use crate::fields::field::Field;
use crate::fields::field_page::{Form, Node};
use crate::fields::settings_target::SettingsTarget;
use crate::fields::tab_box::TabBox;
use crate::keybindings::{Binding, GeneratorEditor as Keys, KeyClass};
use crate::page_core::app::App;
use crate::page_core::page::{
    editing_caption, follow_name, item_crumb, named_exists, Identity, Named,
};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::generators_page::listed_kinds;
use crate::screen::text::Text;
use crate::screen::themes::{self, Color};
use crate::tables::generator_views::PageLayout;

const LEAST_SHAPE_PERCENT: i64 = 10;
const MOST_SHAPE_PERCENT: i64 = 200;

const MOST_DENSITY_PERCENT: i64 = 100;
const MOST_SWELL_PERCENT: i64 = 200;

const NEW_OFFSET_STEPS: usize = 8;

#[derive(Clone)]
pub struct GeneratorEditor {
    pub kind: &'static str,
    pub name: String,
}

pub fn caption_word(kind: &str) -> &'static str {
    use llamatron_strings::generator_texts::{
        accompaniment, arp, chords, drift, hocket, musician, phrasing, shapes, timing,
    };
    match kind {
        generator_names::ARP => arp::MSG_CAPTION_WORD,
        generator_names::CHORDS => chords::MSG_CAPTION_WORD,
        spec::DRIFT => drift::MSG_CAPTION_WORD,
        generator_names::ACCOMPANIMENT => accompaniment::MSG_CAPTION_WORD,
        generator_names::HOCKET => hocket::MSG_CAPTION_WORD,
        generator_names::MUSICIAN => musician::MSG_CAPTION_WORD,
        generator_names::PHRASING => phrasing::MSG_CAPTION_WORD,
        generator_names::SHAPES => shapes::MSG_CAPTION_WORD,
        _ => timing::MSG_CAPTION_WORD,
    }
}

impl GeneratorEditor {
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
    fn rename(&self, app: &mut App) -> Option<()> {
        let prompt = named(
            messages::MSG_RENAME_GENERATOR_PROMPT,
            &[(fill::LABEL, self.kind_label().into())],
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
        let nodes = self.built(app, |editor, builder| editor.nodes(builder));
        nodes.unwrap_or_default()
    }

    fn every_label(&self, app: &App) -> Vec<String> {
        let labels = self.built(app, |editor, builder| editor.every_label_in_rows(builder));
        labels.unwrap_or_default()
    }

    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        Vec::new()
    }
}

/// Gives an Arp with no offsets a row of steps left where they are, for its offsets editor to open on.
fn add_missing_offsets(app: &mut App, generator_ref: &GeneratorRef) {
    let settings = generator_ref.settings(&app.document);
    if settings.is_some_and(|settings| settings.offsets().is_some()) {
        return;
    }
    let row = vec![Some(0); NEW_OFFSET_STEPS];
    generator_ref.change(app, |settings| settings.set_offsets(Some(row)));
}

impl GeneratorEditor {
    /// The name the Generators page lists the generator's kind by.
    fn kind_label(&self) -> &'static str {
        listed_kinds()
            .into_iter()
            .find(|(kind, ..)| *kind == self.kind)
            .map_or("", |(_, _, label)| label)
    }

    /// What a build makes from the generator's settings, or None where the set holds no such generator.
    fn built<T>(
        &self,
        app: &App,
        build: impl FnOnce(&Self, &mut GeneratorFieldBuilder<'_>) -> T,
    ) -> Option<T> {
        let generator_ref = self.generator_ref();
        if !generator_ref.exists(&app.document) {
            return None;
        }
        let mut builder = GeneratorFieldBuilder::of(app, self.kind, &generator_ref)?;
        Some(build(self, &mut builder))
    }

    /// The page's parts: its fields one under another, or its Name, Enabled and Mode above its columns in a tab box.
    fn nodes(&self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Node> {
        match builder.view.page_layout {
            PageLayout::Rows => self
                .rows(builder)
                .into_iter()
                .map(|field| Node::Field(Box::new(field)))
                .collect(),
            PageLayout::Columns => vec![Node::TabBox(self.tab_box(builder))],
        }
    }

    fn rows(&self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let mut fields = vec![Field::name(&self.name), builder.enabled_field()];
        fields.extend(builder.mode_fields());
        let chosen = builder.mode();
        for column in builder.view.columns {
            if shows_in(column, chosen.as_deref()) {
                fields.extend(builder.column_fields(column));
            }
        }
        fields
    }

    /// One tab of the generator's kind, its Name at the top, its Enabled field standing in for the tab's mark.
    fn tab_box(&self, builder: &mut GeneratorFieldBuilder<'_>) -> TabBox {
        let mut tab = builder.tab(self.kind_label());
        tab.top.insert(0, Field::name(&self.name));
        tab.on = None;
        TabBox {
            label: labels::MSG_TABS_LABEL.to_string(),
            tabs: vec![tab],
        }
    }

    /// The labels of every field of a page of rows, in any mode; a page of columns keeps its labels in its tab box.
    fn every_label_in_rows(&self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<String> {
        if builder.view.page_layout == PageLayout::Columns {
            return Vec::new();
        }
        let mut labels = vec![Field::name(&self.name).display_label()];
        labels.extend(builder.every_label());
        labels
    }
}

#[cfg(test)]
mod tests;
