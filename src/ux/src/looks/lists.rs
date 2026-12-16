// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list look: the sidebar's modes and each mode's list, worked out from the open set every time it is described,
//! as the text UI's list pages list it (the session's lists): the patterns by group, the scales, the mixers, the draws,
//! the generators, and the grooves; the columns of the row under the cursor, which the status shows; and
//! the set's songs, which the top bar's song button drops down.

use llamatron_document::Document;
use llamatron_model::objects::naming::name_order;
use llamatron_model::pages::lists::{ListGroup, ListGroupKind, ListRows, ListedRow};
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::sidebar::SidebarState;
use llamatron_strings::text::messages::MSG_LIST_JOIN;
use llamatron_strings::text::window::{
    MSG_WINDOW_ACTION_HINT, MSG_WINDOW_ADD_ROW, MSG_WINDOW_FILTER_PLACEHOLDER,
    MSG_WINDOW_PATTERN_GROUP, MSG_WINDOW_ROW_COLUMN,
};
use llamatron_strings::{fill, named};

use crate::description::list::UiListDescription;
use crate::description::sidebar::{
    UiButtonDescription, UiModeId, UiSidebarDescription, UiSidebarMode,
};
use crate::description::subwindow::UiDropdownAnchor;
use crate::looks::page_colors::page_color;
use crate::window::picker::{UiPicker, UiPickerFrame, UiPickerSubject};
use crate::window::targets::{UiTargetId, UiTargetRange, UiTargetTable};

/// The sidebar's modes in the order of their icons, the patterns, the most used, first (the user, 2026-12-14): each
/// one with the key the text UI's main screen opens its page with, which it names under the pointer.
const MODES: [(SidebarMode, &str); 6] = [
    (SidebarMode::Patterns, "P"),
    (SidebarMode::Scales, "Z"),
    (SidebarMode::Mixers, "M"),
    (SidebarMode::Draws, "D"),
    (SidebarMode::Generators, "G"),
    (SidebarMode::Grooves, "V"),
];
/// The mode shown before one is chosen.
const FIRST_SHOWN_MODE: SidebarMode = SidebarMode::Patterns;

/// A group of a mode's rows: its name where the mode has groups, and its rows.
pub struct UiListGroup {
    pub group: Option<String>,
    pub rows: Vec<ListedRow>,
}

/// Each of the model's sidebar modes with the name a front end finds its icon by.
const MODE_IDS: [(SidebarMode, UiModeId); 6] = [
    (SidebarMode::Patterns, UiModeId::Patterns),
    (SidebarMode::Scales, UiModeId::Scales),
    (SidebarMode::Mixers, UiModeId::Mixers),
    (SidebarMode::Draws, UiModeId::Draws),
    (SidebarMode::Generators, UiModeId::Generators),
    (SidebarMode::Grooves, UiModeId::Grooves),
];

impl UiModeId {
    /// The name of a mode's icon.
    pub fn of(mode: SidebarMode) -> UiModeId {
        MODE_IDS.iter().find(|(each, _)| *each == mode).map_or(UiModeId::Patterns, |(_, id)| *id)
    }

    /// The sidebar's mode, as the model declares it, that the mode's icon stands for.
    pub fn mode(self) -> SidebarMode {
        MODE_IDS.iter().find(|(_, id)| *id == self).map_or(FIRST_SHOWN_MODE, |(mode, _)| *mode)
    }
}

/// The groups of a mode's rows from the open set, in order, as the model declares its list's; none in a mode of one
/// group.
fn groups_of(document: &Document, mode: SidebarMode) -> Vec<ListGroup> {
    match mode.list().rows {
        ListRows::Grouped { groups, .. } => groups(document.scope()),
        ListRows::Every(_) => Vec::new(),
    }
}

/// The group at a place among groups, taken round; none where there are none.
fn group_at(groups: &[ListGroup], place: usize) -> Option<&ListGroup> {
    groups.get(place % groups.len().max(1))
}

/// The group of a mode's rows the list shows from the open set, its place among the mode's groups taken round, else the
/// one group of every row; only that group's rows are built. The rows of a list a person adds to stand in the order of
/// the names it shows, whatever their letters' case, the file's order left as it is.
fn mode_group(document: &Document, mode: SidebarMode, place: usize) -> UiListGroup {
    let list = mode.list();
    let scope = document.scope();
    let mut group = match list.rows {
        ListRows::Every(rows) => UiListGroup { group: None, rows: rows(scope) },
        ListRows::Grouped { groups, rows } => {
            let groups = groups(scope);
            let shown = group_at(&groups, place);
            UiListGroup {
                group: shown.map(|shown| shown.title.clone()),
                rows: shown.map_or_else(Vec::new, |shown| rows(scope, &shown.names)),
            }
        }
    };
    if list.is_added_to {
        group.rows.sort_by_key(|row| name_order((list.label)(&row.name)));
    }
    group
}

/// The name of the set's group of items the shown mode's list shows, where it shows one of the set's named groups; none
/// for every item, those in no group, and a mode of one group.
pub fn shown_named_group(document: &Document, state: &SidebarState) -> Option<String> {
    let groups = groups_of(document, shown_mode(state));
    match &group_at(&groups, state.group)?.kind {
        ListGroupKind::Named(name) => Some(name.clone()),
        ListGroupKind::Every | ListGroupKind::Ungrouped => None,
    }
}

/// The place among the Patterns mode's groups of the group of a kind.
pub fn pattern_group_place(document: &Document, kind: &ListGroupKind) -> Option<usize> {
    groups_of(document, SidebarMode::Patterns).iter().position(|group| group.kind == *kind)
}

/// The mode shown: the one chosen, else the first shown.
pub fn shown_mode(state: &SidebarState) -> SidebarMode {
    state.mode.unwrap_or(FIRST_SHOWN_MODE)
}

/// The group of the mode shown that its list shows.
fn shown_group(document: &Document, state: &SidebarState) -> UiListGroup {
    mode_group(document, shown_mode(state), state.group)
}

/// The sidebar as it shows now: the mode chosen, its group's rows whose name holds the filter's text whatever its
/// letters' case, and its cursors placed.
pub fn describe_sidebar(document: &Document, state: &SidebarState) -> UiSidebarDescription {
    let mode = shown_mode(state);
    let modes =
        MODES.iter().zip(UiTargetRange::SidebarModes.first()..).map(|((each, key), target)| {
            let title = each.title();
            let words = [(fill::ACTION, title.into()), (fill::KEY, (*key).into())];
            UiSidebarMode {
                target: UiTargetId(target),
                id: UiModeId::of(*each),
                title: title.to_string(),
                hint: named(MSG_WINDOW_ACTION_HINT, &words),
                is_chosen: *each == mode,
                color: page_color(each.group()),
            }
        });
    let group = shown_group(document, state);
    let filter = state.filter.to_lowercase();
    let item_list = mode.list();
    let is_shown = |row: &&ListedRow| (item_list.label)(&row.name).to_lowercase().contains(&filter);
    let shown: Vec<&ListedRow> = group.rows.iter().filter(is_shown).collect();
    let mut labels: Vec<Vec<String>> =
        shown.iter().map(|row| vec![(item_list.label)(&row.name).to_string()]).collect();
    if item_list.is_added_to {
        labels.push(vec![MSG_WINDOW_ADD_ROW.to_string()]);
    }
    let mut list = UiListDescription::of_rows(labels, UiTargetRange::SidebarRows.first());
    for (row, listed) in list.rows.iter_mut().zip(&shown) {
        row.item_name = (row.name() != listed.name).then(|| listed.name.clone());
    }
    if let Some(new_row) = list.rows.last_mut().filter(|_| item_list.is_added_to) {
        new_row.is_new_item = true;
    }
    let group_button = group.group.map(|title| UiButtonDescription {
        target: group_target(),
        title,
        hint: MSG_WINDOW_PATTERN_GROUP.to_string(),
    });
    let mut sidebar = UiSidebarDescription {
        keys_in: None,
        modes: modes.collect(),
        mode_cursor: 0,
        filter: UiTargetId(UiTargetRange::SidebarFilter.first()),
        filter_placeholder: MSG_WINDOW_FILTER_PLACEHOLDER.to_string(),
        list,
        group: group_button,
        buttons: Vec::new(),
        foot_cursor: None,
    };
    place_cursors(&mut sidebar, state);
    sidebar
}

/// The sidebar's cursors where the person put them: its list's on the row given, none where the list shows none, and
/// its mode icons'.
pub fn place_cursors(sidebar: &mut UiSidebarDescription, state: &SidebarState) {
    let list = &mut sidebar.list;
    list.cursor =
        state.cursor.as_ref().and_then(|place| UiTargetTable::of(list.places()).target(place));
    sidebar.mode_cursor = state.mode_cursor;
}

/// The columns of the row under the sidebar's cursor past its name, each by its heading, as the status shows them;
/// none on a row of a name alone.
pub fn row_columns(
    document: &Document,
    state: &SidebarState,
    sidebar: &UiSidebarDescription,
) -> Option<String> {
    let mode = shown_mode(state);
    let Some(Focus::Row(name)) = sidebar.list.cursor_place() else {
        return None;
    };
    let group = shown_group(document, state);
    let row = group.rows.into_iter().find(|row| row.name == name)?;
    let columns = mode.list().headings.iter().zip(&row.cells).skip(1).map(|(heading, value)| {
        named(
            MSG_WINDOW_ROW_COLUMN,
            &[(fill::LABEL, (*heading).into()), (fill::VALUE, value.as_str().into())],
        )
    });
    let columns: Vec<String> = columns.collect();
    (!columns.is_empty()).then(|| columns.join(MSG_LIST_JOIN))
}

/// The target of the button that names the group shown, the one past the modes'.
pub fn group_target() -> UiTargetId {
    UiTargetId(UiTargetRange::SidebarModes.first() + u32::try_from(MODES.len()).unwrap_or_default())
}

/// The mode a target stands for.
pub fn mode_of(target: UiTargetId) -> Option<SidebarMode> {
    let at = target.0.checked_sub(UiTargetRange::SidebarModes.first())?;
    MODES.get(usize::try_from(at).ok()?).map(|(id, ..)| *id)
}

/// The picker of the mode's groups, the group shown current.
pub fn group_picker(document: &Document, state: &SidebarState) -> UiPicker {
    let groups = groups_of(document, shown_mode(state));
    let names: Vec<String> = groups.into_iter().map(|group| group.title).collect();
    let current = state.group % names.len().max(1);
    let anchor = UiDropdownAnchor::Target(group_target());
    UiPicker::of_names(
        UiPickerSubject::SidebarGroup,
        UiPickerFrame::Dropdown(anchor),
        names,
        Some(current),
    )
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use llamatron_model::file::constants::file_format::SetSectionWords;

    use super::*;
    use crate::testing::constants::TEST_SET;

    /// The filter box says search while it is empty, in every mode, the text it filters by staying empty.
    #[test]
    fn the_filter_box_says_search_while_it_is_empty_in_every_mode() {
        let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
        for (mode, ..) in MODES {
            let state = SidebarState { mode: Some(mode), ..SidebarState::default() };
            let sidebar = describe_sidebar(&document, &state);
            assert_eq!(sidebar.filter_placeholder, MSG_WINDOW_FILTER_PLACEHOLDER, "{mode:?}");
            assert!(state.filter.is_empty());
        }
    }

    /// The status's columns of the row under the sidebar's cursor: each by its heading, past the name; none on a row
    /// of a name alone.
    #[test]
    fn the_row_under_the_cursor_shows_its_columns_by_their_headings() {
        let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
        let on_first_row = |mode: SidebarMode| {
            let group = mode_group(&document, mode, 0);
            let first = group.rows.first().expect("the mode lists a row");
            let cursor = Some(Focus::Row(first.name.clone()));
            (SidebarState { mode: Some(mode), cursor, ..SidebarState::default() }, first.clone())
        };
        let (state, row) = on_first_row(SidebarMode::Scales);
        let columns = |state: &SidebarState| {
            row_columns(&document, state, &describe_sidebar(&document, state))
        };
        let shown = columns(&state).expect("a scale's row has columns");
        assert!(shown.starts_with(SidebarMode::Scales.list().headings[1]), "{shown}");
        assert!(shown.contains(&row.cells[1]), "{shown}");
        let (draws, _) = on_first_row(SidebarMode::Draws);
        assert_eq!(columns(&draws), None, "a draw's row is its name alone");
    }

    /// Each pattern's Uses column counts the uses a pattern still in use is refused deletion for: each clip that plays
    /// it or morphs into it, once.
    #[test]
    fn a_patterns_uses_column_counts_each_clip_that_plays_it_once() {
        use llamatron_model::objects::setlist::uses::uses_of;
        let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
        let every = mode_group(&document, SidebarMode::Patterns, 0);
        assert!(!every.rows.is_empty(), "the tests' set has patterns");
        for row in every.rows {
            let uses = uses_of(document.setlist(), SetSectionWords::PATTERNS, &row.name).len();
            assert_eq!(row.cells.last(), Some(&uses.to_string()), "{}", row.name);
        }
    }
}
