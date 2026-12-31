// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a generator's settings are: the track or the clip it is built into, and its kind; how its settings are read, its
//! rows described, and the settings changed through their own setters.

use std::sync::Arc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::tab_name::TabName;
use llamatron_core::editing::value_error::ValueError;

use crate::addresses::addressed::{SettingRows, SharedRows};
use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::GeneratorOwner;
use crate::kinds::checked::CheckedDataKind;
use crate::objects::generators::registry::GeneratorEntry;
use crate::objects::generators::{GeneratorSettings, GeneratorSettingsContext};
use crate::pages::column_places::ColumnPlaces;
use crate::pages::page_tab::PageTab;

/// A generator by where it is: the track or the clip it is built into, and its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratorAddress {
    pub holder: GeneratorOwner,
    pub kind: &'static str,
}

impl GeneratorAddress {
    /// The generator's settings, those of its kind with nothing written where its holder has none; None for no kind.
    pub fn settings(&self, scope: ReadScope<'_>) -> Option<GeneratorSettings> {
        self.holder.shown_built_in(scope.song(), self.kind)
    }

    /// Where the generator is.
    pub fn context(&self, scope: ReadScope<'_>) -> GeneratorSettingsContext {
        let track = self.holder.track_in(scope.song());
        let playing = track.and_then(|track| track.hand_playing(self.kind));
        GeneratorSettingsContext {
            track_type: self.holder.track_kind(scope.song()),
            is_tuned_by_instrument: playing.is_some()
                && matches!(self.holder, GeneratorOwner::Track(_)),
            placer: playing.map(|(_, placer)| placer),
            ..GeneratorSettingsContext::new(Some(scope.song()))
        }
    }

    /// The facts of a setting's row where the generator is; None where there is no such generator or row.
    pub fn row_facts(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<ResolvedRow> {
        let settings = self.settings(scope)?;
        let row = settings.layout()?.into_setting(setting)?;
        Some(ResolvedRow::of(&row, &settings, &self.context(scope), &settings))
    }

    /// The generator's tab with the settings that show as it is now, each column with the room of all that can show in its
    /// place; None for no kind.
    pub fn tab(&self, scope: ReadScope<'_>) -> Option<PageTab> {
        let settings = self.settings(scope)?;
        let layout = settings.layout()?;
        let context = self.context(scope);
        let mut placed = layout.tab_placements().into_iter().next()?;
        let is_shown = |id: &SettingId| {
            layout.setting(*id).is_some_and(|row| row.is_visible(&settings, &context))
        };
        let shown_now: Vec<SettingId> = placed.settings().into_iter().filter(is_shown).collect();
        let every_shown = layout.every_shown(&settings, &context);
        let places =
            ColumnPlaces { tab: &placed, shown_now: &shown_now, every_shown: &every_shown };
        let groups = placed.column_groups.iter().map(|group| places.of_group(group)).collect();
        placed.switch = placed.switch.filter(|switch| is_shown(&switch.id()));
        placed.top.retain(is_shown);
        Some(PageTab::from_places(placed, groups, &self.shared()))
    }

    /// None for no kind.
    pub(crate) fn tab_name(&self) -> Option<TabName> {
        let layout = (GeneratorEntry::of_kind(self.kind)?.layout)();
        layout.tab_placements().first().map(|placed| placed.name)
    }

    /// Whether a switch of the generator's is on, without which it does not play.
    pub fn is_on(&self, scope: ReadScope<'_>) -> bool {
        let context = self.context(scope);
        let is_switched_on = |settings: GeneratorSettings| {
            settings.layout().is_some_and(|layout| layout.is_switched_on(&settings, &context))
        };
        self.settings(scope).is_some_and(is_switched_on)
    }

    /// Changes the generator's settings in the set being edited, or says why they refused the change, leaving them as
    /// they were.
    pub fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut GeneratorSettings) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let Some(song) = edited.song() else {
            return Ok(());
        };
        let Some(mut changed) = self.holder.shown_built_in(song, self.kind) else {
            return Ok(());
        };
        change(&mut changed)?;
        self.holder.write_built_in_in(edited, self.kind, Some(&changed))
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
