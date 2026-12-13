// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds and writes a generator's settings, whether it is the set's or is built into a track or a clip.

use llamatron_core::data::Data;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_session::document::addresses::{GeneratorOwner, TrackRef};
use llamatron_session::document::generator_address::GeneratorAddress;
use llamatron_session::document::history::Renames;
use llamatron_session::document::Document;

use crate::fields::field::Field;
use crate::fields::field_builder::{build_tab, TargetContext};
use crate::fields::layout::TabLayout;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{change_set, SettingsTarget};
use crate::fields::tab_box::FieldTab;
use crate::page_core::page::{editing_caption, item_crumb};
use crate::pages::generators::editors::{self, table_of, PAGES_OF_SECTIONS};
use crate::prelude::*;
use crate::widgets::controls::horizontal_gauge::GaugeLayout;

#[derive(Clone)]
pub(crate) enum GeneratorRef {
    Named { section: &'static str, name: String },
    BuiltIn { holder: GeneratorOwner, kind: &'static str, opener_crumbs: Vec<String> },
}

impl GeneratorRef {
    /// Where the generator is, as the session finds it.
    pub(crate) fn address(&self) -> GeneratorAddress {
        match self {
            GeneratorRef::Named { section, name } => {
                GeneratorAddress::Named { section, name: name.clone() }
            }
            GeneratorRef::BuiltIn { holder, kind, .. } => {
                GeneratorAddress::BuiltIn { holder: holder.clone(), kind }
            }
        }
    }

    /// The generator's settings; None where the set holds no such named generator.
    pub(crate) fn settings(&self, document: &Document) -> Option<GeneratorSettings> {
        self.address().settings(document)
    }

    /// Changes the generator's settings through their own setters, as one step of the set's history; a refusal is said
    /// on the status line, and nothing changes.
    pub(crate) fn change(
        &self,
        app: &mut App,
        change: impl FnOnce(&mut GeneratorSettings) -> Result<(), ValueError>,
    ) {
        change_set(app, |edited| self.address().change_in(edited, change));
    }

    fn kind(&self) -> Option<&'static str> {
        self.address().kind()
    }

    pub(crate) fn follow_renames(&mut self, renames: &Renames) {
        match self {
            GeneratorRef::Named { section, name } => {
                renames.follow(name, section);
            }
            GeneratorRef::BuiltIn { holder, .. } => holder.follow_renames(renames),
        }
    }

    pub(crate) fn crumbs(&self, editor: &str) -> Vec<String> {
        let mut crumbs = match self {
            GeneratorRef::Named { name, .. } => {
                vec![labels::Crumb::GENERATORS.to_string(), item_crumb(name.as_str())]
            }
            GeneratorRef::BuiltIn { opener_crumbs, .. } => opener_crumbs.clone(),
        };
        crumbs.push(editor.to_string());
        crumbs
    }

    pub(crate) fn caption(&self, app: &App, what: &str) -> String {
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
        self.address().stored_value(document, setting)
    }

    fn write(&self, app: &mut App, setting: SettingId, value: Option<Data>) {
        let plain = PlainValue::of(value.as_ref());
        self.change(app, |settings| settings.store(setting, &plain));
    }

    fn exists(&self, document: &Document) -> bool {
        self.address().exists(document)
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<ResolvedRow> {
        self.address().row_facts(document, setting)
    }

    /// A generator's gauges are small, drawn bare, a cell for each step.
    fn gauge_layout(&self, facts: &ResolvedRow) -> Option<GaugeLayout> {
        let (lowest, highest) = facts.range?;
        Some(GaugeLayout::Bare((highest - lowest).max(0) as usize))
    }
}

impl GeneratorRef {
    /// The tab of a generator as it stands, a table setting drawn as its table's rows and a column left with none left
    /// out; None for no kind.
    pub(crate) fn declared_tab(&self, app: &App) -> Option<FieldTab> {
        let placed = self.address().shown_tab(&app.session.document)?;
        let context = TargetContext { app, target: self };
        let placed_ids: Vec<Vec<SettingId>> =
            placed.columns.iter().map(|(_, ids)| ids.clone()).collect();
        let mut tab = build_tab(TabLayout::placed(placed), &context);
        for (column, ids) in tab.columns.iter_mut().zip(placed_ids) {
            let fields = std::mem::take(&mut column.fields);
            column.fields = self.with_tables(app, &ids, fields);
        }
        tab.columns.retain(|column| !column.fields.is_empty());
        tab.on = Some(self.address().is_enabled(&app.session.document));
        Some(tab)
    }

    /// A column's fields, each of a setting drawn as a table in place of its field the rows of its table.
    fn with_tables(&self, app: &App, ids: &[SettingId], fields: Vec<Field>) -> Vec<Field> {
        let mut drawn = Vec::new();
        for (id, field) in ids.iter().zip(fields) {
            match table_of(self.kind(), *id) {
                Some(rows) => drawn.extend(rows(app, self)),
                None => drawn.push(field),
            }
        }
        drawn
    }

    /// The fields of a generator, one under another as its page shows them: its Enabled, then its tab's columns in turn,
    /// or on a page of sections each headed column under its heading, marked where one of its settings is set, an
    /// unheaded column between headings going on under the heading before it, and an unheaded column before the first
    /// heading or after the last above them all, always shown; None for no kind.
    pub(crate) fn declared_rows(&self, app: &App) -> Option<Vec<Field>> {
        let settings = self.settings(&app.session.document)?;
        let layout = settings.layout()?;
        let tab = self.declared_tab(app)?;
        let mut rows = tab.top;
        if !self.kind().is_some_and(|kind| PAGES_OF_SECTIONS.contains(&kind)) {
            rows.extend(tab.columns.into_iter().flat_map(|column| column.fields));
            return Some(rows);
        }
        let placed = self.address().shown_tab(&app.session.document)?;
        let last_heading = placed.columns.iter().rposition(|(heading, _)| heading.is_some());
        let mut sections = Vec::new();
        for (place, ((heading, ids), column)) in
            placed.columns.into_iter().zip(tab.columns).enumerate()
        {
            if last_heading.is_some_and(|last| place > last) {
                rows.extend(column.fields);
                continue;
            }
            if let Some(heading) = heading {
                let own =
                    |id: &SettingId| layout.setting(*id).map(|row| row.value().own(&settings));
                let is_set = ids.iter().filter_map(own).any(|own| own != PlainValue::Nothing);
                sections.push(Field::heading(heading, is_set));
            }
            sections.extend(column.fields);
        }
        rows.extend(sections);
        Some(rows)
    }
}

struct OwnerLabel {
    word: String,
    name: String,
}

fn holder_display(app: &App, holder: &GeneratorOwner) -> OwnerLabel {
    let song = app.session.document.song();
    match holder {
        GeneratorOwner::Track(TrackRef { name }) => OwnerLabel {
            word: SetSection::Tracks.shown_name().to_string(),
            name: named(labels::MSG_TRACK_CAPTION_NAME, &[(fill::NAME, name.as_str().into())]),
        },
        GeneratorOwner::Clip(clip) => {
            let track = &clip.track;
            let scene = clip.scene_ref().name_in(song);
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
