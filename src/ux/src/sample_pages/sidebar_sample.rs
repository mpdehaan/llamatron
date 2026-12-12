// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's sample, made from the tracker's own list pages: its modes, the box its list is filtered by, and each
//! mode's list, in groups where the mode has them (the Patterns mode's pattern groups, chosen in a picker), with the
//! page of the mode's own that its first row opens, where it has one (the Song mode's SET/GLOBAL row, the set's
//! File/Global page).

use llamatron_strings::text::window::MSG_WINDOW_PATTERN_GROUP;
use serde::{Deserialize, Serialize};

use crate::description::list::ListDescription;
use crate::description::sidebar::{ButtonDescription, ModeId, SidebarDescription, SidebarMode};
use crate::sample_pages::constants::SIDEBAR_FIRST_ROW;
use crate::window::page_address::PageAddress;
use crate::window::picker::Picker;
use crate::window::sidebar_state::SidebarState;
use crate::window::targets::{TargetId, TargetTable};

/// The sidebar's sample, as its file holds it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SidebarSample {
    pub modes: Vec<SidebarMode>,
    pub filter: TargetId,
    pub lists: Vec<ModeList>,
}

/// One mode's list: the page of the mode's own that its first row opens, where it has one, and its groups of rows.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ModeList {
    pub mode: ModeId,
    pub page: Option<PageAddress>,
    pub groups: Vec<RowGroup>,
}

/// A group of a list's rows, by its name where the mode has groups, and its rows' names.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RowGroup {
    pub group: Option<String>,
    pub names: Vec<String>,
}

impl SidebarSample {
    /// The mode shown where none is chosen: the one the sample shows.
    pub fn first_mode(&self) -> Option<ModeId> {
        self.modes.iter().find(|mode| mode.is_chosen).map(|mode| mode.id)
    }

    /// The sidebar as it shows now: the mode chosen, its group's rows whose name holds the filter's text whatever its
    /// letters' case, and its cursor on a row where one is given, else on the first.
    pub fn describe(&self, state: &SidebarState) -> SidebarDescription {
        let mode = state.mode.or_else(|| self.first_mode());
        let modes = self
            .modes
            .iter()
            .map(|shown| SidebarMode { is_chosen: Some(shown.id) == mode, ..shown.clone() });
        let group = self.group(state);
        let filter = state.filter.to_lowercase();
        let names = group.map(|group| group.names.as_slice()).unwrap_or_default();
        let shown = names.iter().filter(|name| name.to_lowercase().contains(&filter));
        let rows = shown.map(|name| vec![name.clone()]).collect();
        let mut list = ListDescription::of_rows(rows, SIDEBAR_FIRST_ROW);
        let cursor =
            state.cursor.as_ref().and_then(|place| TargetTable::of(list.places()).target(place));
        list.cursor = cursor.or_else(|| list.rows.first().map(|row| row.target));
        let group_button =
            group.and_then(|group| group.group.clone()).map(|title| ButtonDescription {
                target: self.group_target(),
                title,
                hint: MSG_WINDOW_PATTERN_GROUP.to_string(),
            });
        SidebarDescription {
            keys_in: None,
            modes: modes.collect(),
            mode_buttons: Vec::new(),
            mode_cursor: state.mode_cursor,
            filter: self.filter,
            list,
            group: group_button,
            buttons: Vec::new(),
        }
    }

    /// The target of the button that names the group shown, the one past the modes'.
    pub fn group_target(&self) -> TargetId {
        let last = self.modes.iter().map(|mode| mode.target.0).max().unwrap_or_default();
        TargetId(last + 1)
    }

    /// The mode a target stands for.
    pub fn mode_of(&self, target: TargetId) -> Option<ModeId> {
        self.modes.iter().find(|mode| mode.target == target).map(|mode| mode.id)
    }

    /// Whether a row of a mode's list loads what it names instead of opening its page: a song's row does, the Song
    /// mode's row of the set's own page does not.
    pub fn loads(&self, row: &PageAddress) -> bool {
        let PageAddress::Item { mode, .. } = row else {
            return false;
        };
        *mode == ModeId::Song && self.own_page(*mode) != Some(row)
    }

    /// The current song's page: the Song mode's first song, the samples holding one song, the current one.
    pub fn current_song(&self) -> Option<PageAddress> {
        let songs = self.lists.iter().find(|list| list.mode == ModeId::Song)?;
        let names = songs.groups.iter().flat_map(|group| &group.names);
        let addresses =
            names.map(|name| PageAddress::Item { mode: ModeId::Song, name: name.clone() });
        addresses.into_iter().find(|address| self.loads(address))
    }

    /// The page of a mode's own that its first row opens, such as the set's in the Song mode.
    fn own_page(&self, mode: ModeId) -> Option<&PageAddress> {
        self.lists.iter().find(|list| list.mode == mode).and_then(|list| list.page.as_ref())
    }

    /// The picker of the mode's groups, the group shown current.
    pub fn group_picker(&self, state: &SidebarState) -> Picker {
        let groups = self.groups(state);
        let names = groups.iter().filter_map(|group| group.group.clone()).collect();
        Picker::of_groups(MSG_WINDOW_PATTERN_GROUP, names, state.group % groups.len().max(1))
    }

    /// The group of the mode shown that its list shows.
    fn group(&self, state: &SidebarState) -> Option<&RowGroup> {
        let groups = self.groups(state);
        groups.get(state.group % groups.len().max(1))
    }

    /// The groups of rows of the mode shown; none for a mode the sample has no list for.
    fn groups(&self, state: &SidebarState) -> &[RowGroup] {
        let mode = state.mode.or_else(|| self.first_mode());
        self.lists
            .iter()
            .find(|list| Some(list.mode) == mode)
            .map(|list| list.groups.as_slice())
            .unwrap_or_default()
    }
}
