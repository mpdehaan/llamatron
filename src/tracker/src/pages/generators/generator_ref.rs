// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds and writes a generator's settings, whether it is the set's or is built into a track or a clip.

use llamatron_core::data::Data;
use llamatron_core::editing::described::SettingsTab;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::generators::{GeneratorSettings, GeneratorSettingsContext, ENABLED};
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_session::document::addressed::EditScope;
use llamatron_session::document::addresses::TrackRef;
use llamatron_session::document::history::Renames;
use llamatron_session::document::Document;

use crate::fields::field::Field;
use crate::fields::field_builder::{build_tab, setting_field, TargetContext};
use crate::fields::layout::TabLayout;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{change_set, GeneratorOwner, SettingsTarget};
use crate::fields::tab_box::FieldTab;
use crate::page_core::page::{editing_caption, follow_name, item_crumb};
use crate::pages::generators::editors::{self, is_drawn_on_top, table_of, PAGES_OF_SECTIONS};
use crate::prelude::*;
use crate::widgets::controls::horizontal_gauge::GaugeLayout;

#[derive(Clone)]
pub(crate) enum GeneratorRef {
    Named { section: &'static str, name: String },
    BuiltIn { holder: GeneratorOwner, kind: &'static str, opener_crumbs: Vec<String> },
}

impl GeneratorRef {
    pub(crate) fn is_built_in(&self) -> bool {
        matches!(self, GeneratorRef::BuiltIn { .. })
    }

    /// The generator's settings; None where the set holds no such named generator. A holder's built-in generator
    /// that is not there yet reads as its kind's settings with nothing written.
    pub(crate) fn settings(&self, document: &Document) -> Option<GeneratorSettings> {
        match self {
            GeneratorRef::Named { section, name } => {
                document.setlist().generator(section, name).cloned()
            }
            GeneratorRef::BuiltIn { holder, kind, .. } => {
                holder.built_in(document.song(), kind).or_else(|| GeneratorSettings::of_kind(kind))
            }
        }
    }

    /// Changes the generator's settings through their own setters, as one step of the set's history; a refusal is said
    /// on the status line, and nothing changes.
    pub(crate) fn change(
        &self,
        app: &mut App,
        change: impl FnOnce(&mut GeneratorSettings) -> Result<(), ValueError>,
    ) {
        change_set(app, |edited| self.change_in(edited, change));
    }

    fn kind(&self) -> Option<&'static str> {
        match self {
            GeneratorRef::Named { section, .. } => kind_of_section(section),
            GeneratorRef::BuiltIn { kind, .. } => Some(kind),
        }
    }

    pub(crate) fn follow_renames(&mut self, renames: &Renames) {
        match self {
            GeneratorRef::Named { section, name } => {
                follow_name(name, section, renames);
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
        let settings = self.settings(document)?;
        settings.layout()?.into_setting(setting)?.value().own(&settings).into_data()
    }

    fn write(&self, app: &mut App, setting: SettingId, value: Option<Data>) {
        let plain = PlainValue::of(value.as_ref());
        self.change(app, |settings| settings.store(setting, &plain));
    }

    fn exists(&self, document: &Document) -> bool {
        self.exists_in(document)
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<ResolvedRow> {
        let settings = self.settings(document)?;
        let row = settings.layout()?.into_setting(setting)?;
        Some(ResolvedRow::of(&row, &settings, &self.context(), &settings))
    }

    /// A generator's gauges are small, drawn bare, a cell for each step.
    fn gauge_layout(&self, facts: &ResolvedRow) -> Option<GaugeLayout> {
        let (lowest, highest) = facts.range?;
        Some(GaugeLayout::Bare((highest - lowest).max(0) as usize))
    }
}

impl GeneratorRef {
    /// Where the generator stands.
    fn context(&self) -> GeneratorSettingsContext {
        GeneratorSettingsContext { is_built_in: self.is_built_in() }
    }

    /// Whether the generator plays: as it is written, else as its Enabled plays where it stands.
    fn is_enabled(&self, document: &Document) -> bool {
        let Some(facts) = self.row_facts(document, ENABLED.id()) else { return false };
        let in_effect = match facts.own {
            PlainValue::Nothing => facts.default,
            own => Some(own),
        };
        in_effect == Some(PlainValue::Flag(true))
    }

    /// The settings a generator's tab shows as the generator stands: those drawn at the tab's top, and the tab with its
    /// columns of the others, a column left out where it shows none of its own, only settings another column holds too,
    /// so that a setting two modes' columns hold shows in the column of the mode in force; None for no kind.
    fn shown_tab(&self, settings: &GeneratorSettings) -> Option<(Vec<SettingId>, SettingsTab)> {
        let layout = settings.layout()?;
        let mut placed = layout.tab_placements().into_iter().next()?;
        let kind = self.kind();
        let context = self.context();
        let is_shown = |id: &SettingId| {
            layout.setting(*id).is_some_and(|row| row.is_visible(settings, &context))
        };
        let columns_holding =
            |id: &SettingId| placed.columns.iter().filter(|(_, ids)| ids.contains(id)).count();
        let shows_its_own =
            |ids: &[SettingId]| ids.iter().any(|id| is_shown(id) && columns_holding(id) == 1);
        let mut top = Vec::new();
        let mut columns = Vec::new();
        for (heading, ids) in placed.columns.iter().filter(|(_, ids)| shows_its_own(ids)) {
            let (on_top, below): (Vec<_>, Vec<_>) =
                ids.iter().copied().filter(is_shown).partition(|id| is_drawn_on_top(kind, *id));
            top.extend(on_top);
            columns.extend((!below.is_empty()).then_some((*heading, below)));
        }
        placed.columns = columns;
        Some((top, placed))
    }

    /// The tab of a generator, as its layout places the settings it shows, a table setting drawn as its table's rows and
    /// a column left with none left out, its Enabled at its top, standing in for the tab's mark, above the settings drawn
    /// there; None for no kind.
    pub(crate) fn declared_tab(&self, app: &App) -> Option<FieldTab> {
        let (top, placed) = self.shown_tab(&self.settings(&app.session.document)?)?;
        let context = TargetContext { app, target: self };
        let placed_ids: Vec<Vec<SettingId>> =
            placed.columns.iter().map(|(_, ids)| ids.clone()).collect();
        let mut tab = build_tab(TabLayout::placed(placed), &context);
        for (column, ids) in tab.columns.iter_mut().zip(placed_ids) {
            let fields = std::mem::take(&mut column.fields);
            column.fields = self.with_tables(app, &ids, fields);
        }
        tab.columns.retain(|column| !column.fields.is_empty());
        tab.top = vec![setting_field(ENABLED.id(), &context)];
        tab.top.extend(top.into_iter().map(|id| setting_field(id, &context)));
        tab.on = Some(self.is_enabled(&app.session.document));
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
        let (_, placed) = self.shown_tab(&settings)?;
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

    /// Changes the generator's settings in the set being edited, or says why they refused the change, leaving them as
    /// they were.
    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut GeneratorSettings) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        match self {
            GeneratorRef::Named { section, name } => {
                let Some(settings) = edited.setlist.generator_mut(section, name) else {
                    return Ok(());
                };
                let mut changed = settings.clone();
                change(&mut changed).map_err(ValueError::into_message)?;
                *settings = changed;
                Ok(())
            }
            GeneratorRef::BuiltIn { holder, kind, .. } => {
                let Some(song) = edited.song() else {
                    return Ok(());
                };
                let held = holder.built_in(song, kind);
                let Some(mut changed) = held.or_else(|| GeneratorSettings::of_kind(kind)) else {
                    return Ok(());
                };
                change(&mut changed).map_err(ValueError::into_message)?;
                holder.write_built_in_in(edited, kind, Some(&changed))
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
