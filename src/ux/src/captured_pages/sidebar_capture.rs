// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's capture, made from the tracker's own list pages: its modes, the box its list is filtered by, and each
//! mode's list, in groups where the mode has them (the Patterns mode's pattern groups, chosen in a picker); and the
//! set's songs, from the tracker's list of songs, which the top bar's song button drops down.

use llamatron_strings::text::window::MSG_WINDOW_PATTERN_GROUP;
use serde::{Deserialize, Serialize};

use crate::captured_pages::constants::SIDEBAR_FIRST_ROW;
use crate::description::list::UiListDescription;
use crate::description::sidebar::{
    UiButtonDescription, UiModeId, UiSidebarDescription, UiSidebarMode,
};
use crate::description::subwindow::UiDropdownAnchor;
use crate::window::picker::{UiPicker, UiPickerFrame, UiPickerSubject};
use crate::window::sidebar_state::UiSidebarState;
use crate::window::targets::{UiTargetId, UiTargetTable};

/// The sidebar's capture, as its file holds it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSidebarCapture {
    pub modes: Vec<UiSidebarMode>,
    pub filter: UiTargetId,
    pub lists: Vec<UiModeList>,
    pub songs: Vec<String>,
}

/// One mode's list: its groups of rows.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiModeList {
    pub mode: UiModeId,
    pub groups: Vec<UiRowGroup>,
}

/// A group of a list's rows, by its name where the mode has groups, and its rows' names.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiRowGroup {
    pub group: Option<String>,
    pub names: Vec<String>,
}

impl UiSidebarCapture {
    /// The mode shown where none is chosen: the one the capture shows.
    pub fn first_mode(&self) -> Option<UiModeId> {
        self.modes.iter().find(|mode| mode.is_chosen).map(|mode| mode.id)
    }

    /// The sidebar as it shows now: the mode chosen, its group's rows whose name holds the filter's text whatever its
    /// letters' case, and its cursor on a row where one is given, else on the first.
    pub fn describe(&self, state: &UiSidebarState) -> UiSidebarDescription {
        let mode = state.mode.or_else(|| self.first_mode());
        let modes = self
            .modes
            .iter()
            .map(|shown| UiSidebarMode { is_chosen: Some(shown.id) == mode, ..shown.clone() });
        let group = self.group(state);
        let filter = state.filter.to_lowercase();
        let names = group.map(|group| group.names.as_slice()).unwrap_or_default();
        let shown = names.iter().filter(|name| name.to_lowercase().contains(&filter));
        let rows = shown.map(|name| vec![name.clone()]).collect();
        let mut list = UiListDescription::of_rows(rows, SIDEBAR_FIRST_ROW);
        let cursor =
            state.cursor.as_ref().and_then(|place| UiTargetTable::of(list.places()).target(place));
        list.cursor = cursor.or_else(|| list.rows.first().map(|row| row.target));
        let group_button =
            group.and_then(|group| group.group.clone()).map(|title| UiButtonDescription {
                target: self.group_target(),
                title,
                hint: MSG_WINDOW_PATTERN_GROUP.to_string(),
            });
        UiSidebarDescription {
            keys_in: None,
            modes: modes.collect(),
            mode_cursor: state.mode_cursor,
            filter: self.filter,
            list,
            group: group_button,
            buttons: Vec::new(),
        }
    }

    /// The target of the button that names the group shown, the one past the modes'.
    pub fn group_target(&self) -> UiTargetId {
        let last = self.modes.iter().map(|mode| mode.target.0).max().unwrap_or_default();
        UiTargetId(last + 1)
    }

    /// The mode a target stands for.
    pub fn mode_of(&self, target: UiTargetId) -> Option<UiModeId> {
        self.modes.iter().find(|mode| mode.target == target).map(|mode| mode.id)
    }

    /// The current song's name: the set's first song, the captures holding one song, the current one.
    pub fn current_song(&self) -> Option<&str> {
        self.songs.first().map(String::as_str)
    }

    /// The set's songs by name, in the order of the alphabet whatever their letters' case.
    pub fn songs_by_name(&self) -> Vec<String> {
        let mut songs = self.songs.clone();
        songs.sort_by_key(|name| name.to_lowercase());
        songs
    }

    /// The picker of the mode's groups, the group shown current.
    pub fn group_picker(&self, state: &UiSidebarState) -> UiPicker {
        let groups = self.groups(state);
        let names = groups.iter().filter_map(|group| group.group.clone()).collect();
        let anchor = UiDropdownAnchor::Target(self.group_target());
        UiPicker::of_names(
            UiPickerSubject::SidebarGroup,
            UiPickerFrame::Dropdown(anchor),
            names,
            Some(state.group % groups.len().max(1)),
        )
    }

    /// The group of the mode shown that its list shows.
    fn group(&self, state: &UiSidebarState) -> Option<&UiRowGroup> {
        let groups = self.groups(state);
        groups.get(state.group % groups.len().max(1))
    }

    /// The groups of rows of the mode shown; none for a mode the capture has no list for.
    fn groups(&self, state: &UiSidebarState) -> &[UiRowGroup] {
        let mode = state.mode.or_else(|| self.first_mode());
        self.lists
            .iter()
            .find(|list| Some(list.mode) == mode)
            .map(|list| list.groups.as_slice())
            .unwrap_or_default()
    }
}
