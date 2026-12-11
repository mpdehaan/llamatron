// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's sample, made from the tracker's own list pages: its modes, the box its list is filtered by, and each
//! mode's list, in groups where the mode has them (the Patterns mode's pattern groups).

use llamatron_strings::text::window::MSG_WINDOW_PATTERN_GROUP;
use serde::{Deserialize, Serialize};

use crate::description::list::{ListCell, ListDescription, ListHeading, ListRow};
use crate::description::sidebar::{ButtonDescription, SidebarDescription, SidebarMode};
use crate::sample_pages::constants::SIDEBAR_FIRST_ROW;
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

/// One mode's list, by the mode's title: its groups of rows.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ModeList {
    pub mode: String,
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
    /// The title of the mode shown where none is chosen: the one the sample shows.
    pub fn first_mode(&self) -> &str {
        self.modes.iter().find(|mode| mode.is_chosen).map_or("", |mode| mode.title.as_str())
    }

    /// The sidebar as it shows now: the mode chosen, its group's rows whose name holds the filter's text whatever its
    /// letters' case, and its cursor on a row where one is given, else on the first.
    pub fn describe(&self, state: &SidebarState) -> SidebarDescription {
        let mode = state.mode.as_deref().unwrap_or_else(|| self.first_mode());
        let modes = self
            .modes
            .iter()
            .map(|shown| SidebarMode { is_chosen: shown.title == mode, ..shown.clone() });
        let groups = self.groups(mode);
        let group = groups.get(state.group % groups.len().max(1));
        let filter = state.filter.to_lowercase();
        let names = group.map(|group| group.names.as_slice()).unwrap_or_default();
        let shown = names.iter().filter(|name| name.to_lowercase().contains(&filter));
        let mut list = list_of(shown);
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
            modes: modes.collect(),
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

    /// The mode a target stands for, by its title.
    pub fn mode_of(&self, target: TargetId) -> Option<&str> {
        self.modes.iter().find(|mode| mode.target == target).map(|mode| mode.title.as_str())
    }

    /// A mode's groups of rows; none for a mode the sample has no list for.
    fn groups(&self, mode: &str) -> &[RowGroup] {
        self.lists
            .iter()
            .find(|list| list.mode == mode)
            .map(|list| list.groups.as_slice())
            .unwrap_or_default()
    }
}

/// A list of names as one column, its rows' targets numbered past every page's, so that a row's place is its name.
fn list_of<'a>(names: impl Iterator<Item = &'a String>) -> ListDescription {
    let rows: Vec<ListRow> = names
        .zip(SIDEBAR_FIRST_ROW..)
        .map(|(name, target)| ListRow {
            target: TargetId(target),
            cells: vec![ListCell { text: name.clone() }],
            light: None,
            is_new_item: false,
        })
        .collect();
    let widest = rows.iter().map(|row| row.name().chars().count()).max().unwrap_or_default();
    let cells = u32::try_from(widest).unwrap_or(u32::MAX);
    ListDescription {
        headings: vec![ListHeading { title: String::new(), cells }],
        rows,
        shown_rows: None,
        cursor: None,
    }
}
