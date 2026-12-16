// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list look: the sidebar's modes and each mode's list, worked out from the open set every time it is described,
//! as the text UI's list pages list it (the session's lists): the patterns by group, the scales, the mixers, the draws,
//! the generators, and the grooves; the columns of the row under the cursor, which the status shows; and
//! the set's songs, which the top bar's song button drops down.

use llamatron_document::Document;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::generators::registry::kind_of;
use llamatron_model::objects::groove::choice::groove_label;
use llamatron_model::objects::naming::name_order;
use llamatron_session::document::lists::{
    draw_rows, mixer_rows, ListedRow, ListedRows as _, GENERATOR_HEADINGS, GROOVE_HEADINGS,
    PATTERN_HEADINGS, SCALE_HEADINGS,
};
use llamatron_strings::text::labels::PageName;
use llamatron_strings::text::messages::MSG_LIST_JOIN;
use llamatron_strings::text::window::{
    MSG_WINDOW_ACTION_HINT, MSG_WINDOW_ADD_ROW, MSG_WINDOW_ALL_PATTERNS,
    MSG_WINDOW_FILTER_PLACEHOLDER, MSG_WINDOW_PATTERN_GROUP, MSG_WINDOW_ROW_COLUMN,
    MSG_WINDOW_UNGROUPED_PATTERNS,
};
use llamatron_strings::{fill, named};

use crate::description::list::UiListDescription;
use crate::description::sidebar::{
    UiButtonDescription, UiModeId, UiSidebarDescription, UiSidebarMode,
};
use crate::description::subwindow::UiDropdownAnchor;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::picker::{UiPicker, UiPickerFrame, UiPickerSubject};
use crate::window::sidebar_state::UiSidebarState;
use crate::window::targets::{UiTargetId, UiTargetRange, UiTargetTable};

/// The sidebar's modes in the order of their icons, the patterns, the most used, first (the user, 2026-12-14): each
/// one's title, and the key the text UI's main screen opens its page with, which it names under the pointer.
const MODES: [(UiModeId, &str, &str); 6] = [
    (UiModeId::Patterns, PageName::PATTERNS, "P"),
    (UiModeId::Scales, PageName::SCALES, "Z"),
    (UiModeId::Mixers, PageName::MIXERS, "M"),
    (UiModeId::Draws, PageName::DRAWS, "D"),
    (UiModeId::Generators, PageName::GENERATORS, "G"),
    (UiModeId::Grooves, PageName::GROOVES, "V"),
];
/// The mode shown before one is chosen.
const FIRST_SHOWN_MODE: UiModeId = UiModeId::Patterns;
/// The place among the Patterns mode's groups of those in no group, after every pattern; the groups of patterns follow.
pub const UNGROUPED_PLACE: usize = 1;
const FIRST_NAMED_GROUP: usize = UNGROUPED_PLACE + 1;

/// A group of a mode's rows: its name where the mode has groups, and its rows.
pub struct UiListGroup {
    pub group: Option<String>,
    pub rows: Vec<ListedRow>,
}

impl UiModeId {
    /// The section of the set a mode lists, where it lists one section's items; none for the generators, whose rows
    /// stand for several, and for the draws and the mixers, which no list edits.
    pub fn section(self) -> Option<&'static str> {
        match self {
            UiModeId::Scales => Some(SetSectionWords::SCALES),
            UiModeId::Patterns => Some(SetSectionWords::PATTERNS),
            UiModeId::Grooves => Some(SetSectionWords::GROOVES),
            UiModeId::Generators | UiModeId::Mixers | UiModeId::Draws => None,
        }
    }

    /// Whether a mode's list ends in the row that adds an item: every one the set adds to.
    pub fn adds(self) -> bool {
        self.section().is_some() || self == UiModeId::Generators
    }

    /// A row's name as the mode's list shows it: a groove's by its label, any other as it is.
    pub fn label(self, name: &str) -> &str {
        match self {
            UiModeId::Grooves => groove_label(name),
            _ => name,
        }
    }

    /// The headings of the columns of the mode's rows; none past the name for a mode whose rows are names alone.
    fn headings(self) -> &'static [&'static str] {
        match self {
            UiModeId::Scales => &SCALE_HEADINGS,
            UiModeId::Patterns => &PATTERN_HEADINGS,
            UiModeId::Grooves => &GROOVE_HEADINGS,
            UiModeId::Generators => &GENERATOR_HEADINGS,
            UiModeId::Mixers | UiModeId::Draws => &[],
        }
    }
}

/// The group of a mode's rows the list shows from the open set, its place among the mode's groups taken round: for the
/// Patterns mode, every pattern, those in no group, or a group of patterns; the one group of every row in any other
/// mode. Only that group is built. The rows of a mode a person adds to stand in the order of the names it shows,
/// whatever their letters' case, the file's order left as it is.
fn mode_group(document: &Document, mode: UiModeId, place: usize) -> UiListGroup {
    let one = |rows| UiListGroup { group: None, rows };
    let mut group = match mode {
        UiModeId::Scales => one(document.scale_rows()),
        UiModeId::Patterns => pattern_group(document, place),
        UiModeId::Draws => one(draw_rows()),
        UiModeId::Mixers => one(mixer_rows()),
        UiModeId::Generators => one(document.generator_rows()),
        UiModeId::Grooves => one(document.groove_rows()),
    };
    if mode.adds() {
        group.rows.sort_by_key(|row| name_order(mode.label(&row.name)));
    }
    group
}

/// The titles of a mode's groups, in order: the pattern group filter's every pattern, those in no group, then each
/// group by name; none in a mode of one group.
fn group_titles(document: &Document, mode: UiModeId) -> Vec<String> {
    if mode != UiModeId::Patterns {
        return Vec::new();
    }
    let titles = [MSG_WINDOW_ALL_PATTERNS, MSG_WINDOW_UNGROUPED_PATTERNS].map(str::to_string);
    titles.into_iter().chain(document.setlist().pattern_groups()).collect()
}

/// The pattern group filter's group at a place, taken round: every pattern, group by group and then those in no
/// group, as the text UI's tabs show them one after another; those in no group; or a group by name.
fn pattern_group(document: &Document, place: usize) -> UiListGroup {
    let names = document.setlist().pattern_groups();
    let at = place % pattern_group_count(document);
    let ungrouped = || document.setlist().patterns_in(None);
    let (title, patterns) = match at.checked_sub(FIRST_NAMED_GROUP) {
        Some(named) => (names[named].as_str(), document.setlist().patterns_in(Some(&names[named]))),
        None if at == UNGROUPED_PLACE => (MSG_WINDOW_UNGROUPED_PATTERNS, ungrouped()),
        None => {
            let grouped = names.iter().flat_map(|name| document.setlist().patterns_in(Some(name)));
            (MSG_WINDOW_ALL_PATTERNS, grouped.chain(ungrouped()).collect())
        }
    };
    UiListGroup { group: Some(title.to_string()), rows: document.pattern_rows(&patterns) }
}

/// The section of the set of a row of a mode's list, by the row's name: a generator's by its kind; none in a mode no
/// list edits.
pub fn row_section(document: &Document, mode: UiModeId, name: &str) -> Option<&'static str> {
    match mode {
        UiModeId::Generators => kind_of(document.setlist(), name).map(|kind| kind.section),
        _ => mode.section(),
    }
}

/// The group of patterns the Patterns mode's list shows, where it shows one group's; none for every pattern, those in
/// no group, and every other mode.
pub fn shown_pattern_group(document: &Document, state: &UiSidebarState) -> Option<String> {
    if shown_mode(state) != UiModeId::Patterns {
        return None;
    }
    let at = state.group % pattern_group_count(document);
    document.setlist().pattern_groups().get(at.checked_sub(FIRST_NAMED_GROUP)?).cloned()
}

/// How many groups the Patterns mode's list shows in turn: every pattern, those in no group, and each group.
fn pattern_group_count(document: &Document) -> usize {
    FIRST_NAMED_GROUP + document.setlist().pattern_groups().len()
}

/// The place among the Patterns mode's groups of a group of patterns, by its name.
pub fn pattern_group_place(document: &Document, group: &str) -> Option<usize> {
    let groups = document.setlist().pattern_groups();
    groups.iter().position(|each| each == group).map(|at| at + FIRST_NAMED_GROUP)
}

/// The mode shown: the one chosen, else the first shown.
pub fn shown_mode(state: &UiSidebarState) -> UiModeId {
    state.mode.unwrap_or(FIRST_SHOWN_MODE)
}

/// The group of the mode shown that its list shows.
fn shown_group(document: &Document, state: &UiSidebarState) -> UiListGroup {
    mode_group(document, shown_mode(state), state.group)
}

/// The sidebar as it shows now: the mode chosen, its group's rows whose name holds the filter's text whatever its
/// letters' case, and its cursors placed.
pub fn describe_sidebar(document: &Document, state: &UiSidebarState) -> UiSidebarDescription {
    let mode = shown_mode(state);
    let modes = MODES.iter().zip(UiTargetRange::SidebarModes.first()..).map(
        |((id, title, key), target)| {
            let words = [(fill::ACTION, (*title).into()), (fill::KEY, (*key).into())];
            UiSidebarMode {
                target: UiTargetId(target),
                id: *id,
                title: (*title).to_string(),
                hint: named(MSG_WINDOW_ACTION_HINT, &words),
                is_chosen: *id == mode,
                color: id.color(),
            }
        },
    );
    let group = shown_group(document, state);
    let filter = state.filter.to_lowercase();
    let is_shown = |row: &&ListedRow| mode.label(&row.name).to_lowercase().contains(&filter);
    let shown: Vec<&ListedRow> = group.rows.iter().filter(is_shown).collect();
    let mut labels: Vec<Vec<String>> =
        shown.iter().map(|row| vec![mode.label(&row.name).to_string()]).collect();
    if mode.adds() {
        labels.push(vec![MSG_WINDOW_ADD_ROW.to_string()]);
    }
    let mut list = UiListDescription::of_rows(labels, UiTargetRange::SidebarRows.first());
    for (row, listed) in list.rows.iter_mut().zip(&shown) {
        row.item_name = (row.name() != listed.name).then(|| listed.name.clone());
    }
    if let Some(new_row) = list.rows.last_mut().filter(|_| mode.adds()) {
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
pub fn place_cursors(sidebar: &mut UiSidebarDescription, state: &UiSidebarState) {
    let list = &mut sidebar.list;
    list.cursor =
        state.cursor.as_ref().and_then(|place| UiTargetTable::of(list.places()).target(place));
    sidebar.mode_cursor = state.mode_cursor;
}

/// The columns of the row under the sidebar's cursor past its name, each by its heading, as the status shows them;
/// none on a row of a name alone.
pub fn row_columns(
    document: &Document,
    state: &UiSidebarState,
    sidebar: &UiSidebarDescription,
) -> Option<String> {
    let mode = shown_mode(state);
    let Some(UiCursorPlace::Row(name)) = sidebar.list.cursor_place() else {
        return None;
    };
    let group = shown_group(document, state);
    let row = group.rows.into_iter().find(|row| row.name == name)?;
    let columns = mode.headings().iter().zip(&row.cells).skip(1).map(|(heading, value)| {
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
pub fn mode_of(target: UiTargetId) -> Option<UiModeId> {
    let at = target.0.checked_sub(UiTargetRange::SidebarModes.first())?;
    MODES.get(usize::try_from(at).ok()?).map(|(id, ..)| *id)
}

/// The picker of the mode's groups, the group shown current.
pub fn group_picker(document: &Document, state: &UiSidebarState) -> UiPicker {
    let names = group_titles(document, shown_mode(state));
    let current = state.group % names.len().max(1);
    let anchor = UiDropdownAnchor::Target(group_target());
    UiPicker::of_names(
        UiPickerSubject::SidebarGroup,
        UiPickerFrame::Dropdown(anchor),
        names,
        Some(current),
    )
}

/// The set's songs by name, in the order of the alphabet whatever their letters' case.
pub fn songs_by_name(document: &Document) -> Vec<String> {
    let mut songs: Vec<String> =
        document.setlist().song_names().into_iter().map(str::to_string).collect();
    songs.sort_by_key(|name| name.to_lowercase());
    songs
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::testing::constants::TEST_SET;

    /// The filter box says search while it is empty, in every mode, the text it filters by staying empty.
    #[test]
    fn the_filter_box_says_search_while_it_is_empty_in_every_mode() {
        let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
        for (mode, ..) in MODES {
            let state = UiSidebarState { mode: Some(mode), ..UiSidebarState::default() };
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
        let on_first_row = |mode: UiModeId| {
            let group = mode_group(&document, mode, 0);
            let first = group.rows.first().expect("the mode lists a row");
            let cursor = Some(UiCursorPlace::Row(first.name.clone()));
            (
                UiSidebarState { mode: Some(mode), cursor, ..UiSidebarState::default() },
                first.clone(),
            )
        };
        let (state, row) = on_first_row(UiModeId::Scales);
        let columns = |state: &UiSidebarState| {
            row_columns(&document, state, &describe_sidebar(&document, state))
        };
        let shown = columns(&state).expect("a scale's row has columns");
        assert!(shown.starts_with(SCALE_HEADINGS[1]), "{shown}");
        assert!(shown.contains(&row.cells[1]), "{shown}");
        let (draws, _) = on_first_row(UiModeId::Draws);
        assert_eq!(columns(&draws), None, "a draw's row is its name alone");
    }

    /// Each pattern's Uses column counts the uses a pattern still in use is refused deletion for: each clip that plays
    /// it or morphs into it, once.
    #[test]
    fn a_patterns_uses_column_counts_each_clip_that_plays_it_once() {
        use llamatron_model::objects::setlist::uses::uses_of;
        let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
        let every = mode_group(&document, UiModeId::Patterns, 0);
        assert!(!every.rows.is_empty(), "the tests' set has patterns");
        for row in every.rows {
            let uses = uses_of(document.setlist(), SetSectionWords::PATTERNS, &row.name).len();
            assert_eq!(row.cells.last(), Some(&uses.to_string()), "{}", row.name);
        }
    }
}
