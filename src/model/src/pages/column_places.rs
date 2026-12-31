// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Gives each column of a tab a fixed place in its row, for a tab whose columns come and go with a choice such as a
//! mode. Columns that never show together share a place, and a place has the room of the largest of them, so that nothing
//! moves when the choice changes.

use llamatron_core::editing::column::PlacedColumn;
use llamatron_core::editing::described::SettingsTab;
use llamatron_core::editing::setting::SettingId;

/// A place in a row of columns: the column shown there now, where one is, every setting that can show there, and the
/// most lines that they take, a heading counted.
pub(crate) struct ColumnPlace {
    pub(crate) shown: Option<PlacedColumn>,
    pub(crate) every_setting: Vec<SettingId>,
    pub(crate) most_lines: usize,
}

/// A tab with the settings that show now, and each set of them that can show.
pub(crate) struct ColumnPlaces<'a> {
    pub(crate) tab: &'a SettingsTab,
    pub(crate) shown_now: &'a [SettingId],
    pub(crate) every_shown: &'a [Vec<SettingId>],
}

impl ColumnPlaces<'_> {
    /// The places of a row of the tab's columns, from the left.
    pub(crate) fn of_group(&self, group: &[PlacedColumn]) -> Vec<ColumnPlace> {
        let indexes = self.place_indexes(group);
        let count = indexes.iter().flatten().max().map_or(0, |last| last + 1);
        let columns_at = |place: usize| {
            let placed = group.iter().zip(&indexes);
            placed.filter(move |(_, index)| **index == Some(place)).map(|(column, _)| column)
        };
        (0..count).map(|place| self.place_of(&columns_at(place).collect::<Vec<_>>())).collect()
    }

    /// The index of each column's place: the first after those of the columns before it that it can show beside; None for
    /// a column that never shows.
    fn place_indexes(&self, group: &[PlacedColumn]) -> Vec<Option<usize>> {
        let mut indexes: Vec<Option<usize>> = Vec::new();
        for column in group {
            let shows: Vec<_> =
                self.every_shown.iter().filter(|shown| self.is_shown(column, shown)).collect();
            let is_beside =
                |other: &PlacedColumn| shows.iter().any(|now| self.is_shown(other, now));
            let before = group.iter().zip(&indexes).filter(|(other, _)| is_beside(other));
            let after = before.filter_map(|(_, index)| *index).max().map_or(0, |last| last + 1);
            indexes.push((!shows.is_empty()).then_some(after));
        }
        indexes
    }

    fn place_of(&self, columns: &[&PlacedColumn]) -> ColumnPlace {
        let shown = columns.iter().find(|column| self.is_shown(column, self.shown_now));
        let shown = shown.map(|column| {
            PlacedColumn::clone(column).retaining(|setting| self.shown_now.contains(setting))
        });
        let mut every_setting = Vec::new();
        let mut most_lines = 0;
        for column in columns {
            for shown in self.every_shown.iter().filter(|shown| self.is_shown(column, shown)) {
                let settings: Vec<_> =
                    column.settings().copied().filter(|setting| shown.contains(setting)).collect();
                let lines = usize::from(column.heading.is_some()) + settings.len();
                most_lines = most_lines.max(lines);
                let is_new = |setting: &SettingId| !every_setting.contains(setting);
                let new: Vec<_> = settings.into_iter().filter(is_new).collect();
                every_setting.extend(new);
            }
        }
        ColumnPlace { shown, every_setting, most_lines }
    }

    /// Whether a column shows where some settings do: it then has one that no other column of the tab has, so that a
    /// setting that two modes share shows in the column of the mode chosen.
    fn is_shown(&self, column: &PlacedColumn, shown: &[SettingId]) -> bool {
        let columns_with = |setting: &SettingId| {
            let has_it = |column: &&PlacedColumn| column.settings().any(|each| each == setting);
            self.tab.columns().filter(has_it).count()
        };
        column.settings().any(|setting| shown.contains(setting) && columns_with(setting) == 1)
    }
}
