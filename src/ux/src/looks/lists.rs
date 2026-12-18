// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list look: the sidebar's modes and each mode's list, worked out from the open set every time it is described,
//! as the text UI's list pages list it (the session's lists): the patterns by group, the scales, the mixers, the draws,
//! the generators, and the grooves; the columns of the row under the cursor, which the status shows; and
//! the set's songs, which the top bar's song button drops down.

use llamatron_document::Document;
use llamatron_model::fields::picker::{FieldPicker, PickerChoice};
use llamatron_model::pages::lists::{ListGroup, ListGroupKind, ListedRow};
use llamatron_model::pages::sidebar_modes::{group_at, ModeRows, SidebarMode};
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::sidebar::SidebarState;
use llamatron_strings::shown::SectionState;
use llamatron_strings::text::messages::MSG_LIST_JOIN;
use llamatron_strings::text::window::{
    MSG_WINDOW_ADD_ROW, MSG_WINDOW_FILTER_PLACEHOLDER, MSG_WINDOW_PATTERN_GROUP,
    MSG_WINDOW_ROW_COLUMN,
};
use llamatron_strings::{fill, named, shown};

use crate::actions::hint;
use crate::description::list::UiListDescription;
use crate::description::sidebar::{UiButtonDescription, UiSidebarDescription, UiSidebarMode};
use crate::window::targets::{UiTargetId, UiTargetRange, UiTargetTable};

/// The mode shown before one is chosen.
const FIRST_SHOWN_MODE: SidebarMode = SidebarMode::Patterns;

/// The name of the set's group of items the shown mode's list shows, where it shows one of the set's named groups; none
/// for every item, those in no group, and a mode of one group.
pub fn shown_named_group(document: &Document, state: &SidebarState) -> Option<String> {
    let groups = shown_mode(state).groups(document.scope());
    match &group_at(&groups, state.group)?.kind {
        ListGroupKind::Named(name) => Some(name.clone()),
        ListGroupKind::Every | ListGroupKind::Ungrouped => None,
    }
}

/// The place among the Patterns mode's groups of the group of a kind.
pub fn pattern_group_place(document: &Document, kind: &ListGroupKind) -> Option<usize> {
    SidebarMode::Patterns.groups(document.scope()).iter().position(|group| group.kind == *kind)
}

/// The mode shown: the one chosen, else the first shown.
pub fn shown_mode(state: &SidebarState) -> SidebarMode {
    state.mode.unwrap_or(FIRST_SHOWN_MODE)
}

/// The group of the mode shown that its list shows.
fn shown_group(document: &Document, state: &SidebarState) -> ModeRows {
    shown_mode(state).rows_of_group(document.scope(), state.group)
}

/// The sidebar's mode icons in the model's order, each with its icon, title, its command's hint under the pointer and
/// group, the mode shown chosen.
fn sidebar_modes(shown: SidebarMode) -> Vec<UiSidebarMode> {
    let first = UiTargetRange::SidebarModes.first();
    let modes = SidebarMode::ALL.iter().zip(first..).map(|(mode, target)| UiSidebarMode {
        target: UiTargetId(target),
        id: *mode,
        icon: mode.icon(),
        title: mode.title().to_string(),
        hint: mode.command().map(hint).unwrap_or_default(),
        is_chosen: *mode == shown,
        color: mode.group(),
    });
    modes.collect()
}

/// A line of the sidebar's list: a group's heading, open or folded, or an item's row.
enum UiSidebarLine<'a> {
    Heading(&'a ListGroup, SectionState),
    Item(&'a ListedRow),
}

/// The lines of the sidebar's list from the rows shown: each under its group's heading where the list heads its groups,
/// a folded group's rows left out and a group none of whose rows is shown left out whole; else the rows alone.
fn sidebar_lines<'a>(
    group: &'a ModeRows,
    shown: Vec<&'a ListedRow>,
    state: &SidebarState,
) -> Vec<UiSidebarLine<'a>> {
    if group.headings.is_empty() {
        return shown.into_iter().map(UiSidebarLine::Item).collect();
    }
    let mut lines = Vec::new();
    for heading in &group.headings {
        let rows: Vec<&ListedRow> =
            shown.iter().copied().filter(|row| heading.names.contains(&row.name)).collect();
        if rows.is_empty() {
            continue;
        }
        let section = SectionState::from_is_open(state.is_open(&heading.kind));
        lines.push(UiSidebarLine::Heading(heading, section));
        if section == SectionState::Open {
            lines.extend(rows.into_iter().map(UiSidebarLine::Item));
        }
    }
    lines
}

/// The sidebar as it shows now: the mode chosen, its group's rows whose name holds the filter's text whatever its
/// letters' case, under their groups' headings where it heads them, and its cursors placed.
pub fn describe_sidebar(document: &Document, state: &SidebarState) -> UiSidebarDescription {
    let mode = shown_mode(state);
    let group = shown_group(document, state);
    let filter = state.filter.to_lowercase();
    let item_list = mode.list();
    let is_shown = |row: &&ListedRow| (item_list.label)(&row.name).to_lowercase().contains(&filter);
    let lines = sidebar_lines(&group, group.rows.iter().filter(is_shown).collect(), state);
    let mut labels: Vec<Vec<String>> = lines
        .iter()
        .map(|line| match line {
            UiSidebarLine::Heading(heading, section) => {
                vec![shown::section_heading(&heading.title, *section)]
            }
            UiSidebarLine::Item(row) => vec![(item_list.label)(&row.name).to_string()],
        })
        .collect();
    if item_list.is_added_to {
        labels.push(vec![MSG_WINDOW_ADD_ROW.to_string()]);
    }
    let mut list = UiListDescription::of_rows(labels, UiTargetRange::SidebarRows.first());
    for (row, line) in list.rows.iter_mut().zip(&lines) {
        match line {
            UiSidebarLine::Heading(heading, _) => row.group = Some(heading.kind.clone()),
            UiSidebarLine::Item(listed) => {
                row.item_name = (row.name() != listed.name).then(|| listed.name.clone());
                row.icon = listed.icon;
            }
        }
    }
    if let Some(new_row) = list.rows.last_mut().filter(|_| item_list.is_added_to) {
        new_row.is_new_item = true;
    }
    let group_button = group.title.map(|title| UiButtonDescription {
        target: group_target(),
        title,
        hint: MSG_WINDOW_PATTERN_GROUP.to_string(),
    });
    let mut sidebar = UiSidebarDescription {
        keys_in: None,
        modes: sidebar_modes(mode),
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
    UiTargetId(
        UiTargetRange::SidebarModes.first()
            + u32::try_from(SidebarMode::ALL.len()).unwrap_or_default(),
    )
}

/// The mode a target stands for.
pub fn mode_of(target: UiTargetId) -> Option<SidebarMode> {
    let at = target.0.checked_sub(UiTargetRange::SidebarModes.first())?;
    SidebarMode::ALL.get(usize::try_from(at).ok()?).copied()
}

/// The choices of the mode's groups, by their titles, the group shown current.
pub fn group_choices(document: &Document, state: &SidebarState) -> FieldPicker {
    let groups = shown_mode(state).groups(document.scope());
    let choices: Vec<PickerChoice> = groups
        .into_iter()
        .map(|group| PickerChoice { name: group.title, description: None })
        .collect();
    let current = state.group % choices.len().max(1);
    FieldPicker { choices, current, keys: Vec::new() }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use llamatron_model::file::constants::file_format::SetSectionWords;

    use super::*;
    use crate::description::list::UiListRow;
    use crate::testing::constants::TEST_SET;

    /// The sidebar showing a mode, as a click on its icon shows it.
    fn state_of(mode: SidebarMode) -> SidebarState {
        let mut state = SidebarState::default();
        state.choose_mode(mode);
        state
    }

    /// The filter box says search while it is empty, in every mode, the text it filters by staying empty.
    #[test]
    fn the_filter_box_says_search_while_it_is_empty_in_every_mode() {
        let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
        for mode in SidebarMode::ALL {
            let state = state_of(mode);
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
            let group = mode.rows_of_group(document.scope(), 0);
            let first = group.rows.first().expect("the mode lists a row");
            let cursor = Some(Focus::Row(first.name.clone()));
            let mut state = state_of(mode);
            state.cursor = cursor;
            (state, first.clone())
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

    /// Each row of the sidebar's Patterns shows its pattern's kind by the kind's picture, every kind's picture among
    /// them (a piano keyboard, a drum, a steel drum), a pattern of each kind made by its Kind field; a row of any other
    /// mode shows none.
    #[test]
    fn each_patterns_row_shows_its_kinds_icon_and_no_other_list_shows_one() {
        use llamatron_core::editing::described::HasSettings as _;
        use llamatron_core::editing::refused::Refused;
        use llamatron_core::editing::word::ClosedSet as _;
        use llamatron_model::objects::pattern::Pattern;
        use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
        let mut document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
        let names = SidebarMode::Patterns.rows_of_group(document.scope(), 0).rows;
        for (kind, row) in TrackType::ALL.iter().zip(&names) {
            let set_kind = |pattern: &mut Pattern| {
                pattern.set(&TRACK_TYPE, Some(*kind)).map_err(Refused::from)
            };
            document.change_pattern(&row.name, set_kind).expect("a pattern takes each kind");
        }
        let shown = |mode: SidebarMode| describe_sidebar(&document, &state_of(mode)).list.rows;
        let mut kinds_shown = Vec::new();
        let is_pattern = |row: &&UiListRow| !row.is_new_item && row.group.is_none();
        for row in shown(SidebarMode::Patterns).iter().filter(is_pattern) {
            let pattern = document.setlist().pattern(row.name()).expect("a row names a pattern");
            let kind = pattern.get(&TRACK_TYPE);
            assert_eq!(row.icon, Some(kind.icon()), "{}", row.name());
            kinds_shown.push(kind);
        }
        for kind in TrackType::ALL {
            assert!(kinds_shown.contains(kind), "a pattern of kind {kind:?} is listed");
        }
        let others = SidebarMode::ALL.into_iter().filter(|mode| *mode != SidebarMode::Patterns);
        for mode in others {
            assert!(shown(mode).iter().all(|row| row.icon.is_none()), "{mode:?}");
        }
    }

    /// Under every pattern, the Patterns list heads each group of the set's by its name, open, and the patterns in no
    /// group last under a heading of their own; a pattern taken out of its group stands there.
    #[test]
    fn every_patterns_group_stands_under_its_heading_and_the_patterns_in_no_group_last() {
        use llamatron_core::editing::described::HasSettings as _;
        use llamatron_core::editing::refused::Refused;
        use llamatron_model::objects::pattern::GROUP;
        use llamatron_strings::text::window::MSG_WINDOW_NO_GROUP;
        let mut document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
        let taken_out = "bounce";
        let ungroup = |pattern: &mut llamatron_model::objects::pattern::Pattern| {
            pattern.put(&GROUP, None);
            Ok::<(), Refused>(())
        };
        document.change_pattern(taken_out, ungroup).expect("a pattern leaves its group");
        let rows = describe_sidebar(&document, &state_of(SidebarMode::Patterns)).list.rows;
        let headings: Vec<&str> =
            rows.iter().filter(|row| row.group.is_some()).map(UiListRow::name).collect();
        let groups = document.setlist().pattern_groups();
        let titles = groups.iter().map(String::as_str).chain([MSG_WINDOW_NO_GROUP]);
        let expected: Vec<String> =
            titles.map(|title| shown::section_heading(title, SectionState::Open)).collect();
        assert_eq!(headings, expected);
        let before_add = rows.iter().rev().nth(1).map(UiListRow::name);
        assert_eq!(before_add, Some(taken_out), "the pattern in no group stands last");
    }

    /// Each pattern's Uses column counts the uses a pattern still in use is refused deletion for: each clip that plays
    /// it or morphs into it, once.
    #[test]
    fn a_patterns_uses_column_counts_each_clip_that_plays_it_once() {
        use llamatron_model::objects::setlist::uses::uses_of;
        let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
        let every = SidebarMode::Patterns.rows_of_group(document.scope(), 0);
        assert!(!every.rows.is_empty(), "the tests' set has patterns");
        for row in every.rows {
            let uses = uses_of(document.setlist(), SetSectionWords::PATTERNS, &row.name).len();
            assert_eq!(row.cells.last(), Some(&uses.to_string()), "{}", row.name);
        }
    }
}
