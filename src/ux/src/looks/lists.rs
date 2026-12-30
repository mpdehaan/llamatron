// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list look: the sidebar's modes and each mode's list, worked out from the open set every time it is described,
//! as the text UI's list pages list it (the session's lists): the patterns by group, the scales, the mixers, the draws
//! and the grooves.

use llamatron_core::editing::icon::Icon;
use llamatron_document::Document;
use llamatron_model::commands::availability::Availability;
use llamatron_model::pages::lists::{ListGroup, ListedRow};
use llamatron_model::pages::sidebar_modes::{ModeRows, SidebarMode};
use llamatron_session::navigation::sidebar::{SidebarState, FILTER_LIMIT};
use llamatron_strings::shown;
use llamatron_strings::shown::SectionState;
use llamatron_strings::text::window::MSG_WINDOW_FILTER_PLACEHOLDER;

use crate::description::button_bar::UiBarButton;
use crate::description::list::{UiListDescription, UiListMark};
use crate::description::sidebar::UiSidebarDescription;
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
/// case, under their groups' headings where it heads them, and its cursor placed.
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
    place_cursor(&mut list, state);
    UiSidebarDescription {
        keys_in: None,
        is_open: state.is_open,
        title: mode.title().to_string(),
        close_button: UiBarButton {
            icon: Some(Icon::ArrowLeft),
            ..UiBarButton::of(mode.command(), Availability::Active)
        },
        artwork: mode.artwork(),
        filter: UiTargetId(UiTargetRange::SidebarFilter.first()),
        filter_placeholder: MSG_WINDOW_FILTER_PLACEHOLDER.to_string(),
        filter_longest: FILTER_LIMIT.longest(),
        list,
        buttons: Vec::new(),
        foot_cursor: None,
    }
}

/// The cursor of the sidebar's list where the person put it, none where the list does not show its row.
pub fn place_cursor(list: &mut UiListDescription, state: &SidebarState) {
    list.cursor =
        state.cursor.as_ref().and_then(|place| UiTargetTable::of(list.places()).target(place));
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::description::list::UiListRow;
    use crate::testing::constants::TEST_SET;

    /// The sidebar showing a mode, as a click on its icon shows it.
    fn state_of(mode: SidebarMode) -> SidebarState {
        let mut state = SidebarState::default();
        state.choose_mode(mode);
        state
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
}
