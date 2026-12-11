// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds and writes a generator's settings, whether it is the set's or is built into a track or a clip.

use llamatron_core::data::Data;
use llamatron_core::editing::described::SettingsTab;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::objects::generators::shapes::shape_settings;
use llamatron_model::objects::generators::{generator_setting_table, GeneratorSettings};
use llamatron_model::objects::named_choice::NamedChoice;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_model::schema::tables::settings::{Described, Setting};

use crate::document::history::Renames;
use crate::document::Document;
use crate::fields::field::Field;
use crate::fields::field_builder::{build_tab, setting_field, TargetContext};
use crate::fields::layout::TabLayout;
use crate::fields::row_facts::RowFacts;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{EditScope, GeneratorOwner, SettingsTarget, TrackRef};
use crate::fields::tab_box::FieldTab;
use crate::page_core::page::{editing_caption, follow_name, item_crumb};
use crate::pages::arrange::arrange_page::scene_name;
use crate::pages::generators::editors::{self, PAGES_OF_SECTIONS, TABLES, TOP_SETTINGS};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::view_edit::switch_enabled;
use crate::prelude::*;
use crate::widgets::controls::horizontal_gauge::GaugeLayout;

#[derive(Clone)]
pub enum GeneratorRef {
    Named { section: &'static str, name: String },
    BuiltIn { holder: GeneratorOwner, kind: &'static str, opener_crumbs: Vec<String> },
}

impl GeneratorRef {
    pub fn is_built_in(&self) -> bool {
        matches!(self, GeneratorRef::BuiltIn { .. })
    }

    /// The generator's settings; None where the set holds no such named generator. A holder's built-in generator
    /// that is not there yet reads as its kind's settings with nothing written.
    pub fn settings(&self, document: &Document) -> Option<GeneratorSettings> {
        match self {
            GeneratorRef::Named { section, name } => {
                document.setlist().generator(section, name).cloned()
            }
            GeneratorRef::BuiltIn { holder, kind, .. } => {
                holder.built_in(document.song(), kind).or_else(|| GeneratorSettings::of_kind(kind))
            }
        }
    }

    /// Changes the generator's settings through their own setters, as one step of the set's history.
    pub fn change(
        &self,
        app: &mut App,
        change: impl FnOnce(&mut GeneratorSettings) -> Result<(), Refusal>,
    ) {
        let song = app.document.current_song_name().to_string();
        app.document.change_set(|setlist| {
            let mut edited = EditScope { setlist, song: &song };
            self.change_in(&mut edited, change);
        });
    }

    pub fn mode(&self, app: &App, kind: &'static str) -> Option<String> {
        GeneratorFieldBuilder::of(app, kind, self)?.mode()
    }

    fn kind(&self) -> Option<&'static str> {
        match self {
            GeneratorRef::Named { section, .. } => kind_of_section(section),
            GeneratorRef::BuiltIn { kind, .. } => Some(kind),
        }
    }

    pub fn follow_renames(&mut self, renames: &Renames) {
        match self {
            GeneratorRef::Named { section, name } => {
                follow_name(name, section, renames);
            }
            GeneratorRef::BuiltIn { holder, .. } => holder.follow_renames(renames),
        }
    }

    pub fn crumbs(&self, editor: &str) -> Vec<String> {
        let mut crumbs = match self {
            GeneratorRef::Named { name, .. } => {
                vec![labels::Crumb::GENERATORS.to_string(), item_crumb(name.as_str())]
            }
            GeneratorRef::BuiltIn { opener_crumbs, .. } => opener_crumbs.clone(),
        };
        crumbs.push(editor.to_string());
        crumbs
    }

    pub fn caption(&self, app: &App, what: &str) -> String {
        let what = what.to_uppercase();
        match self {
            GeneratorRef::Named { name, .. } => editing_caption(&what, name.as_str()),
            GeneratorRef::BuiltIn { holder, .. } => {
                let shown = holder_display(app, holder);
                named(
                    labels::MSG_EDITING_BUILT_IN_CAPTION,
                    &[
                        (fill::KIND, shown.word.to_uppercase().as_str().into()),
                        (fill::NAME, shown.name.as_str().into()),
                        (fill::WHAT, what.as_str().into()),
                    ],
                )
            }
        }
    }
}

impl SettingsTarget for GeneratorRef {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<GeneratorRef>] {
        editors::SETTINGS
    }

    /// The kind's own spec of a setting, else the one every kind shares, so that two kinds' settings of one word, a
    /// Musician's and a Phrasing's Notes, are drawn each as its kind draws it.
    fn setting_spec(&self, setting: SettingId) -> SettingSpec<GeneratorRef> {
        editors::spec_of(self.kind(), setting).unwrap_or(SettingSpec::hints(setting))
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        let settings = self.settings(document)?;
        settings.layout()?.row(setting)?.value.own(&settings).into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, setting: SettingId, value: Option<Data>) {
        let plain = PlainValue::of(value.as_ref());
        // A page's controls offer only values the setting holds, so the generator's check passes them.
        self.change_in(edited, |settings| settings.store(setting, &plain));
    }

    fn exists(&self, document: &Document) -> bool {
        self.exists_in(document)
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<RowFacts> {
        let settings = self.settings(document)?;
        let row = settings.layout()?.row(setting)?;
        Some(RowFacts::of(&row, &settings, &(), &settings))
    }

    /// A Shapes generator's shapes, by their declarations.
    fn shape_key(&self, shape: &str, part: &str) -> Option<SettingId> {
        shape_settings(shape)?.id_of(part)
    }

    /// A generator's gauges are small, drawn bare, a cell for each step.
    fn gauge_layout(&self, facts: &RowFacts) -> Option<GaugeLayout> {
        let (lowest, highest) = facts.range?;
        Some(GaugeLayout::Bare((highest - lowest).max(0) as usize))
    }
}

/// A generator whose kind its table still describes, its settings reached by their fields.
#[derive(Clone)]
pub(crate) struct TabledGeneratorRef(pub(crate) GeneratorRef);

impl SettingsTarget for TabledGeneratorRef {
    type SettingId = GeneratorField;

    fn described(&self, field: GeneratorField) -> Option<&'static Described> {
        field.described_in(self.0.schema())
    }

    fn setting_specs(&self) -> &'static [SettingSpec<TabledGeneratorRef>] {
        &[]
    }

    fn stored_value(&self, document: &Document, field: GeneratorField) -> Option<Data> {
        let settings = self.0.settings(document)?;
        field.value().own(&settings).into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, field: GeneratorField, value: Option<Data>) {
        let plain = PlainValue::of(value.as_ref());
        // A page's controls offer only values the setting holds, so the generator's check passes them.
        self.0.change_in(edited, |settings| field.value().store(settings, &plain));
    }

    fn exists(&self, document: &Document) -> bool {
        self.0.exists_in(document)
    }
}

impl GeneratorRef {
    /// The generator's table of settings; empty for a kind no table describes.
    fn schema(&self) -> &'static [Setting] {
        self.kind().and_then(generator_setting_table).unwrap_or(&[])
    }

    /// Whether the generator plays: as it is written, else a built-in generator off and a generator of the set on.
    pub fn is_enabled(&self, document: &Document) -> bool {
        let written = self.settings(document).and_then(|settings| settings.own_switched_on());
        written.unwrap_or(!self.is_built_in())
    }

    /// The field that switches the generator on and off.
    pub fn enabled_field(&self, app: &App) -> Field {
        let on = self.is_enabled(&app.document);
        let generator_ref = self.clone();
        Field::toggle(labels::MSG_ENABLED_LABEL, on)
            .on_press(move |app| switch_enabled(app, &generator_ref, on))
    }

    /// The settings of a generator whose kind's settings are declared that its tab shows as the generator stands: those
    /// drawn at the tab's top, and the tab with its columns of the others, a column showing none left out; None for a
    /// kind its table still describes.
    fn shown_tab(&self, settings: &GeneratorSettings) -> Option<(Vec<SettingId>, SettingsTab)> {
        let layout = settings.layout()?;
        let mut placed = layout.placed().into_iter().next()?;
        let is_shown =
            |id: &SettingId| layout.row(*id).is_some_and(|row| row.shown.is_shown(settings));
        let mut top = Vec::new();
        let mut columns = Vec::new();
        for (heading, ids) in placed.columns {
            let (on_top, below): (Vec<_>, Vec<_>) =
                ids.into_iter().filter(is_shown).partition(|id| TOP_SETTINGS.contains(id));
            top.extend(on_top);
            columns.extend((!below.is_empty()).then_some((heading, below)));
        }
        placed.columns = columns;
        Some((top, placed))
    }

    /// The tab of a generator whose kind's settings are declared, as its layout places the settings it shows, a table
    /// setting drawn as its table's rows and a column left with none left out, its Enabled at its top, standing in for
    /// the tab's mark, above the settings drawn there; None for a kind its table still describes.
    pub fn declared_tab(&self, app: &App) -> Option<FieldTab> {
        let (top, placed) = self.shown_tab(&self.settings(&app.document)?)?;
        let context = TargetContext { app, target: self };
        let placed_ids: Vec<Vec<SettingId>> =
            placed.columns.iter().map(|(_, ids)| ids.clone()).collect();
        let mut tab = build_tab(TabLayout::placed(placed), &context);
        for (column, ids) in tab.columns.iter_mut().zip(placed_ids) {
            let fields = std::mem::take(&mut column.fields);
            column.fields = self.with_tables(app, &ids, fields);
        }
        tab.columns.retain(|column| !column.fields.is_empty());
        tab.top = vec![self.enabled_field(app)];
        tab.top.extend(top.into_iter().map(|id| setting_field(id, &context)));
        tab.on = Some(self.is_enabled(&app.document));
        Some(tab)
    }

    /// A column's fields, each of a setting drawn as a table in place of its field the rows of its table.
    fn with_tables(&self, app: &App, ids: &[SettingId], fields: Vec<Field>) -> Vec<Field> {
        let mut drawn = Vec::new();
        for (id, field) in ids.iter().zip(fields) {
            match TABLES.iter().find(|(table, _)| table == id) {
                Some((_, rows)) => drawn.extend(rows(app, self)),
                None => drawn.push(field),
            }
        }
        drawn
    }

    /// The fields of a generator whose kind's settings are declared, one under another as its page shows them: its
    /// Enabled, then its tab's columns in turn, or on a page of sections each headed column under its heading, marked
    /// where one of its settings is set, an unheaded column after a heading going on under it, and an unheaded column
    /// before the first heading after them all; None for a kind its table still describes.
    pub fn declared_rows(&self, app: &App) -> Option<Vec<Field>> {
        let settings = self.settings(&app.document)?;
        let layout = settings.layout()?;
        let tab = self.declared_tab(app)?;
        let mut rows = tab.top;
        if !self.kind().is_some_and(|kind| PAGES_OF_SECTIONS.contains(&kind)) {
            rows.extend(tab.columns.into_iter().flat_map(|column| column.fields));
            return Some(rows);
        }
        let (_, placed) = self.shown_tab(&settings)?;
        let mut before_headings = Vec::new();
        let mut is_headed = false;
        for ((heading, ids), column) in placed.columns.into_iter().zip(tab.columns) {
            if let Some(heading) = heading {
                let own = |id: &SettingId| layout.row(*id).map(|row| row.value.own(&settings));
                let is_set = ids.iter().filter_map(own).any(|own| own != PlainValue::Nothing);
                rows.push(Field::heading(heading, is_set));
                is_headed = true;
            }
            match is_headed {
                true => rows.extend(column.fields),
                false => before_headings.extend(column.fields),
            }
        }
        rows.extend(before_headings);
        Some(rows)
    }

    /// Changes the generator's settings in the set being edited; a refused change leaves them as they were.
    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut GeneratorSettings) -> Result<(), Refusal>,
    ) {
        match self {
            GeneratorRef::Named { section, name } => {
                let Some(settings) = edited.setlist.generator_mut(section, name) else {
                    return;
                };
                let mut changed = settings.clone();
                if change(&mut changed).is_ok() {
                    *settings = changed;
                }
            }
            GeneratorRef::BuiltIn { holder, kind, .. } => {
                let Some(song) = edited.song() else {
                    return;
                };
                let held = holder.built_in(song, kind);
                let Some(mut changed) = held.or_else(|| GeneratorSettings::of_kind(kind)) else {
                    return;
                };
                if change(&mut changed).is_err() {
                    return;
                }
                holder.write_built_in_in(edited, kind, Some(&changed));
            }
        }
    }

    fn exists_in(&self, document: &Document) -> bool {
        match self {
            GeneratorRef::Named { section, name } => {
                document.setlist().generator(section, name).is_some()
            }
            GeneratorRef::BuiltIn { holder, .. } => holder.exists(document.song()),
        }
    }
}

fn kind_of_section(section: &str) -> Option<&'static str> {
    let entry = GENERATOR_REGISTRY.iter().find(|entry| entry.section == section)?;
    Some(entry.name)
}

struct OwnerLabel {
    word: String,
    name: String,
}

fn holder_display(app: &App, holder: &GeneratorOwner) -> OwnerLabel {
    let song = app.document.song();
    match holder {
        GeneratorOwner::Track(TrackRef { name }) => OwnerLabel {
            word: SetSection::Tracks.shown_name().to_string(),
            name: named(labels::MSG_TRACK_CAPTION_NAME, &[(fill::NAME, name.as_str().into())]),
        },
        GeneratorOwner::Clip(clip) => {
            let track = &clip.track;
            let scene = clip.scene_ref().scene_in(song);
            let scene = scene.map(|scene| scene_name(scene, clip.scene));
            let scene = scene.unwrap_or_default();
            OwnerLabel {
                word: labels::MSG_CLIP_CAPTION_WORD.to_string(),
                name: named(
                    labels::MSG_CLIP_CAPTION_NAME,
                    &[(fill::SCENE, scene.as_str().into()), (fill::TRACK, track.as_str().into())],
                ),
            }
        }
        GeneratorOwner::Scene(_) => {
            OwnerLabel { word: labels::MSG_SCENE_CAPTION_WORD.to_string(), name: String::new() }
        }
    }
}
