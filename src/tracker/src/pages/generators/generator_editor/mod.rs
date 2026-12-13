// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits a generator's settings.

use llamatron_model::objects::generators::constants::generators;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_session::document::history::Renames;
use llamatron_strings::messages;

use crate::dialogs::rename::NameQuestion;
use crate::fields::field::Field;
use crate::fields::field_page::{FieldPageContent, Node};
use crate::fields::settings_target::SettingsTarget;
use crate::fields::tab_box::{FieldTab, TabBox};
use crate::keybindings::{Binding, GeneratorEditor as Keys, KeyClass};
use crate::page_core::page::{
    editing_caption, follow_name, item_crumb, named_exists, HasKeyClass, Identity,
};
use crate::pages::generators::editors::TABBED_PAGES;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::generators_page::listed_kinds;
use crate::prelude::*;
use crate::screen::themes::{self, Color};

#[derive(Clone)]
pub(crate) struct GeneratorEditor {
    pub(crate) kind: &'static str,
    pub(crate) name: String,
}

pub(crate) fn caption_word(kind: &str) -> &'static str {
    use llamatron_model::objects::generators::{
        accompaniment, arp, chords, drift, hocket, musician, phrasing, shapes, timing,
    };
    match kind {
        generators::ARP => arp::MSG_CAPTION_WORD,
        generators::CHORDS => chords::MSG_CAPTION_WORD,
        generators::DRIFT => drift::MSG_CAPTION_WORD,
        generators::ACCOMPANIMENT => accompaniment::MSG_CAPTION_WORD,
        generators::HOCKET => hocket::MSG_CAPTION_WORD,
        generators::MUSICIAN => musician::MSG_CAPTION_WORD,
        generators::PHRASING => phrasing::MSG_CAPTION_WORD,
        generators::SHAPES => shapes::MSG_CAPTION_WORD,
        _ => timing::MSG_CAPTION_WORD,
    }
}

impl GeneratorEditor {
    fn generator_ref(&self) -> GeneratorRef {
        GeneratorRef::Named { section: self.section(), name: self.name.clone() }
    }

    fn section(&self) -> &'static str {
        GENERATOR_REGISTRY
            .iter()
            .find(|entry| entry.name == self.kind)
            .map_or("", |entry| entry.section)
    }
}

impl HasKeyClass for GeneratorEditor {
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
        vec![labels::Crumb::GENERATORS.to_string(), item_crumb(self.name.as_str())]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        Some(editing_caption(&caption_word(self.kind).to_uppercase(), self.name.as_str()))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }
}

impl FieldPageContent for GeneratorEditor {
    fn rename(&self, app: &mut App) -> Option<()> {
        let prompt = named(
            messages::MSG_RENAME_GENERATOR_PROMPT,
            &[(fill::LABEL, self.kind_label().into())],
        );
        NameQuestion::renaming_item(app, self.section(), &self.name, &prompt).ask(app);
        Some(())
    }

    fn edited_kind(&self) -> String {
        self.kind.to_string()
    }

    fn slot_keys(&self) -> Option<(&'static Binding, &'static Binding)> {
        Some((&Keys::SLOT_LESS, &Keys::SLOT_MORE))
    }

    fn form(&self, app: &App) -> Vec<Node> {
        if let Some(tab) = self.tabbed(app) {
            return vec![Node::TabBox(self.tab_box(tab))];
        }
        let fields = self.rows(app).unwrap_or_default();
        fields.into_iter().map(|field| Node::Field(Box::new(field))).collect()
    }

    /// The labels of a page of rows; a page of a tab box keeps its labels in its tab box.
    fn every_label(&self, app: &App) -> Vec<String> {
        if self.is_tabbed() {
            return Vec::new();
        }
        let fields = self.rows(app).unwrap_or_default();
        fields.iter().map(Field::display_label).collect()
    }

    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        Vec::new()
    }
}

impl GeneratorEditor {
    /// The name the Generators page lists the generator's kind by.
    fn kind_label(&self) -> &'static str {
        listed_kinds()
            .into_iter()
            .find(|(kind, ..)| *kind == self.kind)
            .map_or("", |(_, _, label)| label)
    }

    /// Whether the page shows its kind's tab whole, in a tab box.
    fn is_tabbed(&self) -> bool {
        TABBED_PAGES.contains(&self.kind)
    }

    /// The fields of a page of rows, one under another: its Name, then the rows its page shows; None where the set
    /// holds no such generator.
    fn rows(&self, app: &App) -> Option<Vec<Field>> {
        let generator_ref = self.generator_ref();
        if !generator_ref.exists(&app.session.document) {
            return None;
        }
        let mut fields = vec![Field::name(&self.name)];
        fields.extend(generator_ref.declared_rows(app)?);
        Some(fields)
    }

    /// The kind's tab of a page that shows it whole; None for a page of rows, or where the set holds no such generator.
    fn tabbed(&self, app: &App) -> Option<FieldTab> {
        let generator_ref = self.generator_ref();
        let is_shown = self.is_tabbed() && generator_ref.exists(&app.session.document);
        is_shown.then(|| generator_ref.declared_tab(app)).flatten()
    }

    /// The kind's tab, named as the Generators page lists the kind, its Name at the top, its Enabled field standing in
    /// for the tab's mark.
    fn tab_box(&self, mut tab: FieldTab) -> TabBox {
        tab.label = self.kind_label().to_string();
        tab.top.insert(0, Field::name(&self.name));
        tab.on = None;
        TabBox { label: labels::MSG_TABS_LABEL.to_string(), tabs: vec![tab] }
    }
}

#[cfg(test)]
mod tests;
