// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a generator's settings are: one the set names, or one built into a track or a clip; how its settings are read,
//! its rows described, and the settings changed through their own setters.

use std::sync::Arc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasSettings as _, PlacedColumn, SettingsTab};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::value_error::ValueError;

use crate::addresses::addressed::{SettingRows, SharedRows};
use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::GeneratorOwner;
use crate::kinds::checked::CheckedDataKind;
use crate::objects::generators::registry::GeneratorEntry;
use crate::objects::generators::{GeneratorSettings, GeneratorSettingsContext, ENABLED};
use crate::pages::own_editors::EditedSetting;
use crate::pages::page_tab::{PageRow, PageTab, TabSwitch};

/// A generator by where it is: one of a section of the set by its name, or one of a kind built into a track or a clip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeneratorAddress {
    Named { section: &'static str, name: String },
    BuiltIn { holder: GeneratorOwner, kind: &'static str },
}

impl GeneratorAddress {
    /// The generator's settings; None where the set holds no such named generator. A holder's built-in generator
    /// that is not there yet reads as its kind's settings with nothing written.
    pub fn settings(&self, scope: ReadScope<'_>) -> Option<GeneratorSettings> {
        match self {
            GeneratorAddress::Named { section, name } => {
                scope.setlist().generator(section, name).cloned()
            }
            GeneratorAddress::BuiltIn { holder, kind } => {
                holder.built_in(scope.song(), kind).or_else(|| GeneratorSettings::of_kind(kind))
            }
        }
    }

    /// The generator's kind, by its section's entry where it is named.
    pub fn kind(&self) -> Option<&'static str> {
        match self {
            GeneratorAddress::Named { section, .. } => {
                Some(GeneratorEntry::of_section(section)?.name)
            }
            GeneratorAddress::BuiltIn { kind, .. } => Some(kind),
        }
    }

    /// Where the generator stands.
    pub fn context(&self, scope: ReadScope<'_>) -> GeneratorSettingsContext {
        let of_the_set = GeneratorSettingsContext::new(Some(scope.song()));
        match self {
            GeneratorAddress::Named { .. } => of_the_set,
            GeneratorAddress::BuiltIn { holder, .. } => GeneratorSettingsContext {
                is_built_in: true,
                track_type: holder.track_kind(scope.song()),
                ..of_the_set
            },
        }
    }

    /// The facts of a setting's row where the generator stands; None where there is no such generator or row.
    pub fn row_facts(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<ResolvedRow> {
        let settings = self.settings(scope)?;
        let row = settings.layout()?.into_setting(setting)?;
        Some(ResolvedRow::of(&row, &settings, &self.context(scope), &settings))
    }

    /// The generator's tab as it stands: its Enabled at its top, standing in for the tab's mark, above the settings its
    /// layout draws there that show, then its columns of the others that show, a column left out where it shows none of
    /// its own, only settings another column holds too, so that a setting two modes' columns hold shows in the column of
    /// the mode in force; None for no kind.
    fn shown_tab(&self, scope: ReadScope<'_>) -> Option<SettingsTab> {
        let settings = self.settings(scope)?;
        let layout = settings.layout()?;
        let mut placed = layout.tab_placements().into_iter().next()?;
        let context = self.context(scope);
        let is_shown = |id: &SettingId| {
            layout.setting(*id).is_some_and(|row| row.is_visible(&settings, &context))
        };
        let columns_holding =
            |id: &SettingId| placed.columns().filter(|(_, ids)| ids.contains(id)).count();
        let shows_its_own =
            |ids: &[SettingId]| ids.iter().any(|id| is_shown(id) && columns_holding(id) == 1);
        let shown = |group: &Vec<PlacedColumn>| {
            let own = group.iter().filter(|(_, ids)| shows_its_own(ids));
            own.map(|(heading, ids)| {
                (heading.clone(), ids.iter().copied().filter(is_shown).collect())
            })
            .collect()
        };
        placed.column_groups = placed.column_groups.iter().map(shown).collect();
        let on_top = placed.top.iter().copied().filter(is_shown);
        placed.top = std::iter::once(ENABLED.id()).chain(on_top).collect();
        Some(placed)
    }

    /// The settings that the first column of the generator's tab can have, whatever its mode is: those of each column as
    /// its layout places them, down to the first with a setting that always shows. None for no kind.
    fn first_settings(&self, scope: ReadScope<'_>) -> Option<Vec<SettingId>> {
        let layout = self.settings(scope)?.layout()?;
        let placed = layout.tab_placements().into_iter().next()?;
        let always_shows =
            |id: &SettingId| layout.setting(*id).is_some_and(|setting| setting.is_always_visible());
        let mut first = Vec::new();
        for (_, ids) in placed.columns() {
            first.extend(ids);
            if ids.iter().any(always_shows) {
                break;
            }
        }
        Some(first)
    }

    /// The generator's tab as it is now, on its own rows, with the info text and the table that its kind declares, the
    /// room for the labels of its first column in each of its modes, marked on or off as it plays; None for no kind.
    pub fn tab(&self, scope: ReadScope<'_>) -> Option<PageTab> {
        let (placed, rows) = (self.shown_tab(scope)?, self.shared());
        let first_rows = PageRow::settings(&rows, &self.first_settings(scope)?);
        let flips = EditedSetting { rows: self.shared(), setting: ENABLED.id() };
        let switch = Some(TabSwitch { flips, is_on: self.is_enabled(scope) });
        let entry = self.kind().and_then(GeneratorEntry::of_kind)?;
        let info = Some((entry.info)(&self.settings(scope)?));
        let table = entry.table.and_then(|table| table(scope, self));
        Some(PageTab { info, first_rows, switch, table, ..PageTab::from_placed(placed, &rows) })
    }

    /// The name the set holds the generator by; None for one built in.
    pub fn name(&self) -> Option<&str> {
        match self {
            GeneratorAddress::Named { name, .. } => Some(name),
            GeneratorAddress::BuiltIn { .. } => None,
        }
    }

    /// Whether the generator plays: as it is written, else as its Enabled plays where it stands.
    pub fn is_enabled(&self, scope: ReadScope<'_>) -> bool {
        let Some(facts) = self.row_facts(scope, ENABLED.id()) else { return false };
        let in_effect = match facts.own {
            PlainValue::Nothing => facts.default,
            own => Some(own),
        };
        in_effect == Some(PlainValue::Flag(true))
    }

    pub fn exists(&self, scope: ReadScope<'_>) -> bool {
        match self {
            GeneratorAddress::Named { section, name } => {
                scope.setlist().generator(section, name).is_some()
            }
            GeneratorAddress::BuiltIn { holder, .. } => holder.exists(scope.song()),
        }
    }

    /// Changes the generator's settings in the set being edited, or says why they refused the change, leaving them as
    /// they were.
    pub fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut GeneratorSettings) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        match self {
            GeneratorAddress::Named { section, name } => {
                let Some(settings) = edited.setlist.generator_mut(section, name) else {
                    return Ok(());
                };
                let mut changed = settings.clone();
                change(&mut changed)?;
                *settings = changed;
                Ok(())
            }
            GeneratorAddress::BuiltIn { holder, kind } => {
                let Some(song) = edited.song() else {
                    return Ok(());
                };
                let held = holder.built_in(song, kind);
                let Some(mut changed) = held.or_else(|| GeneratorSettings::of_kind(kind)) else {
                    return Ok(());
                };
                change(&mut changed)?;
                holder.write_built_in_in(edited, kind, Some(&changed))
            }
        }
    }
}

impl SettingRows for GeneratorAddress {
    fn row(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<ResolvedRow> {
        self.row_facts(scope, setting)
    }

    fn write(
        &self,
        edited: &mut EditScope<'_>,
        setting: SettingId,
        value: Option<Data>,
    ) -> Result<(), Refused> {
        let plain = PlainValue::of(value.as_ref());
        let change = |settings: &mut GeneratorSettings| settings.store(setting, &plain);
        Ok(self.change_in(edited, change)?)
    }

    fn data(
        &self,
        scope: ReadScope<'_>,
        setting: &'static Setting<CheckedDataKind>,
    ) -> Option<Data> {
        self.settings(scope)?.own(setting)
    }

    fn write_data(
        &self,
        edited: &mut EditScope<'_>,
        setting: &'static Setting<CheckedDataKind>,
        value: Option<Data>,
    ) -> Result<(), Refused> {
        Ok(self.change_in(edited, |settings| settings.set(setting, value))?)
    }

    fn address(&self) -> RowsAddress {
        RowsAddress::Generator(self.clone())
    }

    fn shared(&self) -> SharedRows {
        Arc::new(self.clone())
    }
}
