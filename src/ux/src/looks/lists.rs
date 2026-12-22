// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list look: the sidebar's modes and each mode's list, worked out from the open set every time it is described,
//! as the text UI's list pages list it (the session's lists): the patterns by group, the scales, the mixers, the draws,
//! the generators, and the grooves; the columns of the row under the cursor, which the status shows; and
//! the set's songs, which the top bar's song button drops down.

use llamatron_document::Document;
use llamatron_model::pages::lists::{ListGroup, ListedRow};
use llamatron_model::pages::sidebar_modes::{ModeRows, SidebarMode};
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::sidebar::{SidebarState, FILTER_LIMIT};
use llamatron_strings::shown::SectionState;
use llamatron_strings::text::messages::MSG_LIST_JOIN;
use llamatron_strings::text::window::{MSG_WINDOW_FILTER_PLACEHOLDER, MSG_WINDOW_ROW_COLUMN};
use llamatron_strings::{fill, named, shown};

use crate::actions::hint;
use crate::description::list::{UiListDescription, UiListMark};
use crate::description::sidebar::{UiSidebarDescription, UiSidebarMode};
use crate::window::targets::{UiTargetId, UiTargetRange, UiTargetTable};

/// The mode shown before one is chosen.
const FIRST_SHOWN_MODE: SidebarMode = SidebarMode::Patterns;

/// The mode shown: the one chosen, else the first shown.
pub fn shown_mode(state: &SidebarState) -> SidebarMode {
    state.mode.unwrap_or(FIRST_SHOWN_MODE)
}

/// The rows of the mode shown.
fn shown_rows(document: &Document, state: &SidebarState) -> ModeRows {
    shown_mode(state).rows(document.scope())
}

/// The sidebar's mode icons in the model's order, each with its icon, title, its command's hint under the pointer,
/// group and picture, the mode shown chosen.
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
        artwork: mode.artwork(),
    });
    modes.collect()
}

/// A line of the sidebar's list: a group's heading, open or folded, or an item's row.
enum UiSidebarLine<'a> {
    Heading(&'a ListGroup, SectionState),
    Item(&'a ListedRow),
}

/// The lines of the sidebar's list from the rows shown: each under its group's heading where the list heads its groups,
/// a folded group's rows left out and a group none of whose rows is shown left out whole, an empty group shown by its
/// heading alone while nothing is searched; else the rows alone.
fn sidebar_lines<'a>(
    mode_rows: &'a ModeRows,
    shown: Vec<&'a ListedRow>,
    state: &SidebarState,
) -> Vec<UiSidebarLine<'a>> {
    if mode_rows.headings.is_empty() {
        return shown.into_iter().map(UiSidebarLine::Item).collect();
    }
    let mut lines = Vec::new();
    for heading in &mode_rows.headings {
        let rows: Vec<&ListedRow> =
            shown.iter().copied().filter(|row| heading.names.contains(&row.name)).collect();
        let is_shown_empty = heading.names.is_empty() && state.filter.is_empty();
        if rows.is_empty() && !is_shown_empty {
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

/// The sidebar as it shows now: the mode chosen, its rows whose name holds the filter's text whatever its letters'
/// case, under their groups' headings where it heads them, and its cursors placed.
pub fn describe_sidebar(document: &Document, state: &SidebarState) -> UiSidebarDescription {
    let mode = shown_mode(state);
    let mode_rows = shown_rows(document, state);
    let filter = state.filter.to_lowercase();
    let item_list = mode.list();
    let is_shown = |row: &&ListedRow| (item_list.label)(&row.name).to_lowercase().contains(&filter);
    let lines = sidebar_lines(&mode_rows, mode_rows.rows.iter().filter(is_shown).collect(), state);
    let labels: Vec<Vec<String>> = lines
        .iter()
        .map(|line| match line {
            UiSidebarLine::Heading(heading, section) => {
                vec![shown::section_heading(&heading.title, *section)]
            }
            UiSidebarLine::Item(row) => vec![(item_list.label)(&row.name).to_string()],
        })
        .collect();
    let mut list = UiListDescription::of_rows(labels, UiTargetRange::SidebarRows.first());
    let marks = (UiTargetRange::SidebarMarks.first()..).map(UiTargetId);
    for ((row, line), mark) in list.rows.iter_mut().zip(&lines).zip(marks) {
        match line {
            UiSidebarLine::Heading(heading, section) => {
                row.group = Some(heading.kind.clone());
                let text = shown::section_mark(*section).to_string();
                row.mark = Some(UiListMark { target: mark, text });
            }
            UiSidebarLine::Item(listed) => {
                row.item_name = (row.name() != listed.name).then(|| listed.name.clone());
                row.icon = listed.icon;
            }
        }
    }
    let mut sidebar = UiSidebarDescription {
        keys_in: None,
        modes: sidebar_modes(mode),
        mode_cursor: 0,
        filter: UiTargetId(UiTargetRange::SidebarFilter.first()),
        filter_placeholder: MSG_WINDOW_FILTER_PLACEHOLDER.to_string(),
        filter_longest: FILTER_LIMIT.longest(),
        list,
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
    let Some(Focus::Row(on)) = sidebar.list.cursor_place() else {
        return None;
    };
    let row = shown_rows(document, state).rows.into_iter().find(|row| row.name == on.name())?;
    let columns = mode.list().headings.iter().zip(&row.cells).skip(1).map(|(heading, value)| {
        named(
            MSG_WINDOW_ROW_COLUMN,
            &[(fill::LABEL, (*heading).into()), (fill::VALUE, value.as_str().into())],
        )
    });
    let columns: Vec<String> = columns.collect();
    (!columns.is_empty()).then(|| columns.join(MSG_LIST_JOIN))
}

/// The mode a target stands for.
pub fn mode_of(target: UiTargetId) -> Option<SidebarMode> {
    SidebarMode::ALL.get(UiTargetRange::SidebarModes.place_of(target)?).copied()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use llamatron_model::file::constants::file_format::SetSectionWords;
    use llamatron_model::pages::lists::ListRowId;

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
            let mode_rows = mode.rows(document.scope());
            let first = mode_rows.rows.first().expect("the mode lists a row");
            let cursor = Some(Focus::Row(ListRowId::new(&first.name)));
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
        let names = SidebarMode::Patterns.rows(document.scope()).rows;
        for (kind, row) in TrackType::ALL.iter().zip(&names) {
            let set_kind = |pattern: &mut Pattern| {
                pattern.set(&TRACK_TYPE, Some(*kind)).map_err(Refused::from)
            };
            document.change_pattern(&row.name, set_kind).expect("a pattern takes each kind");
        }
        let shown = |mode: SidebarMode| describe_sidebar(&document, &state_of(mode)).list.rows;
        let mut kinds_shown = Vec::new();
        let is_pattern = |row: &&UiListRow| row.group.is_none();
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

    /// The Patterns list heads each group of the set's by its name, open, and the patterns in no
    /// group last under a heading of their own; a pattern taken out of its group stands there.
    #[test]
    fn every_patterns_group_stands_under_its_heading_and_the_patterns_in_no_group_last() {
        use llamatron_core::editing::described::HasSettings as _;
        use llamatron_core::editing::refused::Refused;
        use llamatron_model::objects::pattern::GROUP;
        use llamatron_strings::text::window::MSG_WINDOW_UNGROUPED;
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
        let titles = groups.iter().map(String::as_str).chain([MSG_WINDOW_UNGROUPED]);
        let expected: Vec<String> =
            titles.map(|title| shown::section_heading(title, SectionState::Open)).collect();
        assert_eq!(headings, expected);
        let last = rows.last().map(UiListRow::name);
        assert_eq!(last, Some(taken_out), "the pattern in no group stands last");
    }

    /// Each pattern's Uses column counts the uses a pattern still in use is refused deletion for: each clip that plays
    /// it or morphs into it, once.
    #[test]
    fn a_patterns_uses_column_counts_each_clip_that_plays_it_once() {
        use llamatron_model::objects::setlist::uses::uses_of;
        let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
        let every = SidebarMode::Patterns.rows(document.scope());
        assert!(!every.rows.is_empty(), "the tests' set has patterns");
        for row in every.rows {
            let uses = uses_of(document.setlist(), SetSectionWords::PATTERNS, &row.name).len();
            assert_eq!(row.cells.last(), Some(&uses.to_string()), "{}", row.name);
        }
    }
}
