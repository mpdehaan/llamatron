// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list look: the sidebar's modes and each mode's list, worked out from the open set every time it is described,
//! as the text UI's list pages list it (the session's lists): the scales, the patterns by group, the draws, the mixers,
//! the generators and chains, and the grooves; the columns of the row under the cursor, which the info bar shows; and
//! the set's songs, which the top bar's song button drops down.

use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::groove_choice::groove_label;
use llamatron_session::document::lists::{
    draw_rows, mixer_rows, ListedRow, GENERATOR_HEADINGS, GROOVE_HEADINGS, PATTERN_HEADINGS,
    SCALE_HEADINGS,
};
use llamatron_session::document::Document;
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
use crate::window::targets::{UiTargetId, UiTargetTable};

/// The sidebar's modes in the order of their icons: each one's title, and the key the text UI's main screen opens its
/// page with, which it names under the pointer.
const MODES: [(UiModeId, &str, &str); 6] = [
    (UiModeId::Scales, PageName::SCALES, "Z"),
    (UiModeId::Patterns, PageName::PATTERNS, "P"),
    (UiModeId::Draws, PageName::DRAWS, "D"),
    (UiModeId::Mixers, PageName::MIXERS, "M"),
    (UiModeId::Generators, PageName::GENERATORS, "G"),
    (UiModeId::Grooves, PageName::GROOVES, "V"),
];
/// The mode shown before one is chosen.
const FIRST_SHOWN_MODE: UiModeId = UiModeId::Patterns;
/// The modes' icons' targets count from the first; the pattern group's is the one past theirs.
const FIRST_MODE_TARGET: u32 = 900;
const FILTER_TARGET: u32 = 929;
/// The place among the Patterns mode's groups of those in no group, after every pattern; the groups of patterns follow.
pub const UNGROUPED_PLACE: usize = 1;
const FIRST_NAMED_GROUP: usize = UNGROUPED_PLACE + 1;
/// The first of the sidebar's rows' targets, past every page's.
pub const SIDEBAR_FIRST_ROW: u32 = 20000;

/// A group of a mode's rows: its name where the mode has groups, and its rows.
pub struct UiListGroup {
    pub group: Option<String>,
    pub rows: Vec<ListedRow>,
}

impl UiModeId {
    /// The section of the set a mode lists, where it lists one section's items; none for the generators, whose rows
    /// stand for several, and for the draws and the mixers, which no list edits.
    fn section(self) -> Option<&'static str> {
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

/// A mode's groups of rows from the open set: the Patterns mode's every pattern, those in no group, then each group of
/// patterns; one group of every row in any other mode.
pub fn mode_groups(document: &Document, mode: UiModeId) -> Vec<UiListGroup> {
    let one = |rows| vec![UiListGroup { group: None, rows }];
    match mode {
        UiModeId::Scales => one(document.scale_rows()),
        UiModeId::Patterns => pattern_groups(document),
        UiModeId::Draws => one(draw_rows()),
        UiModeId::Mixers => one(mixer_rows()),
        UiModeId::Generators => one(document.generator_rows()),
        UiModeId::Grooves => one(document.groove_rows()),
    }
}

/// The pattern group filter's groups: every pattern, group by group and then those in no group, as the text UI's tabs
/// show them one after another; those in no group; then each group by name.
fn pattern_groups(document: &Document) -> Vec<UiListGroup> {
    let group = |title: &str, names: Vec<String>| UiListGroup {
        group: Some(title.to_string()),
        rows: document.pattern_rows(&names),
    };
    let names = document.pattern_groups();
    let grouped = names.iter().map(|name| document.patterns_in(Some(name)));
    let ungrouped = document.patterns_in(None);
    let every = grouped.clone().flatten().chain(ungrouped.clone()).collect();
    let mut groups = vec![
        group(MSG_WINDOW_ALL_PATTERNS, every),
        group(MSG_WINDOW_UNGROUPED_PATTERNS, ungrouped),
    ];
    groups.extend(names.iter().zip(grouped).map(|(name, patterns)| group(name, patterns)));
    groups
}

/// The section of the set of a row of a mode's list, by the row's name: a generator's by its kind; none in a mode no
/// list edits.
pub fn row_section(document: &Document, mode: UiModeId, name: &str) -> Option<&'static str> {
    match mode {
        UiModeId::Generators => document.generator_kind_of(name).map(|kind| kind.section),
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
    document.pattern_groups().get(at.checked_sub(FIRST_NAMED_GROUP)?).cloned()
}

/// How many groups the Patterns mode's list shows in turn: every pattern, those in no group, and each group.
fn pattern_group_count(document: &Document) -> usize {
    FIRST_NAMED_GROUP + document.pattern_groups().len()
}

/// The place among the Patterns mode's groups of a group of patterns, by its name.
pub fn pattern_group_place(document: &Document, group: &str) -> Option<usize> {
    let groups = document.pattern_groups();
    groups.iter().position(|each| each == group).map(|at| at + FIRST_NAMED_GROUP)
}

/// The mode shown: the one chosen, else the first shown.
pub fn shown_mode(state: &UiSidebarState) -> UiModeId {
    state.mode.unwrap_or(FIRST_SHOWN_MODE)
}

/// The group of the mode shown that its list shows, its place among the mode's groups taken round.
fn shown_group(document: &Document, state: &UiSidebarState) -> Option<UiListGroup> {
    let mut groups = mode_groups(document, shown_mode(state));
    let at = state.group % groups.len().max(1);
    (at < groups.len()).then(|| groups.swap_remove(at))
}

/// The sidebar as it shows now: the mode chosen, its group's rows whose name holds the filter's text whatever its
/// letters' case, and its cursor on the row given, none where none is.
pub fn describe_sidebar(document: &Document, state: &UiSidebarState) -> UiSidebarDescription {
    let mode = shown_mode(state);
    let modes = MODES.iter().zip(FIRST_MODE_TARGET..).map(|((id, title, key), target)| {
        let words = [(fill::ACTION, (*title).into()), (fill::KEY, (*key).into())];
        UiSidebarMode {
            target: UiTargetId(target),
            id: *id,
            title: (*title).to_string(),
            hint: named(MSG_WINDOW_ACTION_HINT, &words),
            is_chosen: *id == mode,
            color: id.color(),
        }
    });
    let group = shown_group(document, state);
    let filter = state.filter.to_lowercase();
    let rows = group.iter().flat_map(|group| &group.rows);
    let shown: Vec<&ListedRow> =
        rows.filter(|row| mode.label(&row.name).to_lowercase().contains(&filter)).collect();
    let mut labels: Vec<Vec<String>> =
        shown.iter().map(|row| vec![mode.label(&row.name).to_string()]).collect();
    if mode.adds() {
        labels.push(vec![MSG_WINDOW_ADD_ROW.to_string()]);
    }
    let mut list = UiListDescription::of_rows(labels, SIDEBAR_FIRST_ROW);
    for (row, listed) in list.rows.iter_mut().zip(&shown) {
        row.item_name = (row.name() != listed.name).then(|| listed.name.clone());
    }
    if let Some(new_row) = list.rows.last_mut().filter(|_| mode.adds()) {
        new_row.is_new_item = true;
    }
    list.cursor =
        state.cursor.as_ref().and_then(|place| UiTargetTable::of(list.places()).target(place));
    let group_button = group.and_then(|group| group.group).map(|title| UiButtonDescription {
        target: group_target(),
        title,
        hint: MSG_WINDOW_PATTERN_GROUP.to_string(),
    });
    UiSidebarDescription {
        keys_in: None,
        modes: modes.collect(),
        mode_cursor: state.mode_cursor,
        filter: UiTargetId(FILTER_TARGET),
        filter_placeholder: MSG_WINDOW_FILTER_PLACEHOLDER.to_string(),
        list,
        group: group_button,
        buttons: Vec::new(),
        foot_cursor: None,
    }
}

/// The columns of the row under the sidebar's cursor past its name, each by its heading, as the info bar shows them;
/// none on a row of a name alone.
pub fn row_columns(document: &Document, state: &UiSidebarState) -> Option<String> {
    let mode = shown_mode(state);
    let Some(UiCursorPlace::Row(name)) = describe_sidebar(document, state).list.cursor_place()
    else {
        return None;
    };
    let group = shown_group(document, state)?;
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
    UiTargetId(FIRST_MODE_TARGET + u32::try_from(MODES.len()).unwrap_or_default())
}

/// The mode a target stands for.
pub fn mode_of(target: UiTargetId) -> Option<UiModeId> {
    let at = target.0.checked_sub(FIRST_MODE_TARGET)?;
    MODES.get(usize::try_from(at).ok()?).map(|(id, ..)| *id)
}

/// The picker of the mode's groups, the group shown current.
pub fn group_picker(document: &Document, state: &UiSidebarState) -> UiPicker {
    let groups = mode_groups(document, shown_mode(state));
    let current = state.group % groups.len().max(1);
    let names = groups.into_iter().filter_map(|group| group.group).collect();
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

    use llamatron_strings::text::marks::MSG_NAME_CUT;

    use super::*;
    use crate::captured_pages::capture_file::UiCaptureFile;
    use crate::captured_pages::constants::CAPTURE_SET;
    use crate::captured_pages::sidebar_capture::{UiRowGroup, UiSidebarCapture};

    /// A row's words with every run of blanks one blank, as the text UI's columns are read from its screen.
    fn words(line: &str) -> String {
        line.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Whether a row's words are the text UI's drawn line, which may cut a column too wide for its width with a mark,
    /// the rest of the line after it.
    fn is_drawn_as(live: &str, drawn: &str) -> bool {
        match drawn.split_once(MSG_NAME_CUT) {
            Some((before, after)) => live.starts_with(before) && live.ends_with(after),
            None => live == drawn,
        }
    }

    /// A group of a mode's rows holds the text UI's: its rows in order by the name the mode shows, each with its columns
    /// as drawn.
    fn assert_group_is_drawn_as(mode: UiModeId, live: &UiListGroup, captured: &UiRowGroup) {
        let names: Vec<&str> = live.rows.iter().map(|row| mode.label(&row.name)).collect();
        assert_eq!(names, captured.names, "{:?}", captured.group);
        assert_eq!(live.rows.len(), captured.lines.len(), "{:?}", captured.group);
        for (row, line) in live.rows.iter().zip(&captured.lines) {
            let (live, drawn) = (words(&row.cells.join(" ")), words(line));
            assert!(is_drawn_as(&live, &drawn), "{live} is drawn {drawn}");
        }
    }

    /// Every mode's list, worked out from the set, holds what the text UI's list page holds: each group by its name,
    /// its rows in order by name, and each row's columns as the text UI draws them; and the songs, by name.
    #[test]
    fn every_modes_list_holds_the_text_uis_rows_in_its_order_with_its_columns() {
        let document = Document::open(Path::new(CAPTURE_SET)).expect("the captures' set opens");
        let capture: UiSidebarCapture = UiCaptureFile::Sidebar.read();
        assert_eq!(capture.lists.len(), MODES.len(), "every mode has its capture");
        for list in &capture.lists {
            let live = mode_groups(&document, list.mode);
            let live_groups: Vec<_> = live.iter().map(|group| group.group.clone()).collect();
            let groups: Vec<_> = list.groups.iter().map(|group| group.group.clone()).collect();
            assert_eq!(live_groups, groups, "{:?}", list.mode);
            for (live, captured) in live.iter().zip(&list.groups) {
                assert_group_is_drawn_as(list.mode, live, captured);
            }
        }
        let mut songs = capture.songs;
        songs.sort_by_key(|name| name.to_lowercase());
        assert_eq!(songs_by_name(&document), songs);
    }

    /// The filter box says search while it is empty, in every mode, the text it filters by staying empty.
    #[test]
    fn the_filter_box_says_search_while_it_is_empty_in_every_mode() {
        let document = Document::open(Path::new(CAPTURE_SET)).expect("the captures' set opens");
        for (mode, ..) in MODES {
            let state = UiSidebarState { mode: Some(mode), ..UiSidebarState::default() };
            let sidebar = describe_sidebar(&document, &state);
            assert_eq!(sidebar.filter_placeholder, MSG_WINDOW_FILTER_PLACEHOLDER, "{mode:?}");
            assert!(state.filter.is_empty());
        }
    }

    /// The info bar's columns of the row under the sidebar's cursor: each by its heading, past the name; none on a row
    /// of a name alone.
    #[test]
    fn the_row_under_the_cursor_shows_its_columns_by_their_headings() {
        let document = Document::open(Path::new(CAPTURE_SET)).expect("the captures' set opens");
        let on_first_row = |mode: UiModeId| {
            let groups = mode_groups(&document, mode);
            let first =
                groups.first().and_then(|group| group.rows.first()).expect("the mode lists a row");
            let cursor = Some(UiCursorPlace::Row(first.name.clone()));
            (
                UiSidebarState { mode: Some(mode), cursor, ..UiSidebarState::default() },
                first.clone(),
            )
        };
        let (state, row) = on_first_row(UiModeId::Scales);
        let shown = row_columns(&document, &state).expect("a scale's row has columns");
        assert!(shown.starts_with(SCALE_HEADINGS[1]), "{shown}");
        assert!(shown.contains(&row.cells[1]), "{shown}");
        let (draws, _) = on_first_row(UiModeId::Draws);
        assert_eq!(row_columns(&document, &draws), None, "a draw's row is its name alone");
    }
}
