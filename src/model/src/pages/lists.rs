// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's lists, each declared once for every front end: the section of the set its items are of, its rows as the set
//! contains them, how a row's name shows, whether a person adds to it, and its groups where it shows its rows under
//! their groups' headings.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::listing::ListActionKind;
use llamatron_strings::text::window::MSG_WINDOW_UNGROUPED;
use llamatron_synthesis::mixers::MixerPlace;

use crate::addresses::scope::ReadScope;
use crate::file::constants::file_format::{SetSectionWords, DRAW_NAMES};
use crate::objects::groove::choice::{groove_label, groove_place};
use crate::objects::naming::ListPlace;
use crate::objects::setlist::shown::sorted_names;
use crate::objects::setlist::Setlist;
use crate::objects::track_type::TRACK_TYPE;

/// A list's row: the name of what it lists, and the picture it shows at its end, where its list shows one (a pattern's
/// kind).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedRow {
    pub name: String,
    pub icon: Option<Icon>,
}

/// A row of a list by identity, for a list that may name one thing on several rows, as a clip's Patterns may: the name
/// it shows and its place among the rows of that name, counted from 0, so that the second of two rows of a name is
/// told from the first however the rows around them change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRowId {
    name: String,
    occurrence: usize,
}

impl ListRowId {
    /// The first row of a name, the only one in a list whose names are each shown once.
    pub fn new(name: &str) -> ListRowId {
        ListRowId { name: name.to_string(), occurrence: 0 }
    }

    /// The row at a place of a list of names, counted from 0; none past its last.
    pub fn from_index<'a>(
        names: impl IntoIterator<Item = &'a str>,
        index: usize,
    ) -> Option<ListRowId> {
        row_ids(names).into_iter().nth(index)
    }

    /// The name the row shows.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The row's place in a list of names, counted from 0; none where the list holds no such row.
    pub fn index<'a>(&self, names: impl IntoIterator<Item = &'a str>) -> Option<usize> {
        row_ids(names).iter().position(|id| id == self)
    }
}

/// The identity of each row of a list of names, in the list's order.
pub fn row_ids<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<ListRowId> {
    let mut ids: Vec<ListRowId> = Vec::new();
    for name in names {
        let occurrence = ids.iter().filter(|id| id.name == name).count();
        ids.push(ListRowId { name: name.to_string(), occurrence });
    }
    ids
}

/// A list of the set's: the section its items are of, none for a list no list edit changes; its rows as the set has
/// them; how a row's name shows; where a row is among the others; and whether a person adds to it, its list ending in
/// the row that adds an item and its rows in their places.
pub struct ItemList {
    pub section: Option<&'static str>,
    pub rows: ListRows,
    pub label: fn(&str) -> &str,
    pub place: fn(&str) -> ListPlace,
    pub is_added_to: bool,
}

/// A list's rows as the set holds them: every row at once; or every row under the groups its items stand in, its
/// groups as the set holds them, in order, and the rows of items by name.
#[derive(Clone, Copy)]
pub enum ListRows {
    Every(fn(ReadScope<'_>) -> Vec<ListedRow>),
    Grouped {
        groups: fn(ReadScope<'_>) -> Vec<ListGroup>,
        rows: fn(ReadScope<'_>, &[String]) -> Vec<ListedRow>,
    },
}

/// A group of a list's rows: its title, which of the set's groups it is, and the names of the items it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListGroup {
    pub title: String,
    pub kind: ListGroupKind,
    pub names: Vec<String>,
}

/// Which items a group of a list's rows holds: those in no group of the set's, or those in one by name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub enum ListGroupKind {
    Ungrouped,
    Named(String),
}

impl ItemList {
    /// Whether the list offers an edit of a kind, as its section does; a list no list edit changes never does.
    pub fn offers(&self, kind: ListActionKind) -> bool {
        self.section.is_some_and(|section| Setlist::offers(section, kind))
    }
}

/// The set's scales in its order.
pub static SCALES: ItemList = ItemList {
    section: Some(SetSectionWords::SCALES),
    rows: ListRows::Every(scale_rows),
    label: name_as_it_is,
    place: ListPlace::from_name,
    is_added_to: true,
};

/// The set's patterns under their groups, each with the picture of its kind.
pub static PATTERNS: ItemList = ItemList {
    section: Some(SetSectionWords::PATTERNS),
    rows: ListRows::Grouped { groups: pattern_groups, rows: pattern_rows },
    label: name_as_it_is,
    place: ListPlace::from_name,
    is_added_to: true,
};

/// Every groove by its label, the one that plays straight first.
pub static GROOVES: ItemList = ItemList {
    section: Some(SetSectionWords::GROOVES),
    rows: ListRows::Every(groove_rows),
    label: groove_label,
    place: groove_place,
    is_added_to: true,
};

/// A song's mixers.
pub static MIXERS: ItemList = ItemList {
    section: None,
    rows: ListRows::Every(mixer_rows),
    label: name_as_it_is,
    place: ListPlace::from_name,
    is_added_to: false,
};

/// The draws a scene starts again.
pub static DRAWS: ItemList = ItemList {
    section: None,
    rows: ListRows::Every(draw_rows),
    label: name_as_it_is,
    place: ListPlace::from_name,
    is_added_to: false,
};

/// The set's songs by name, in the order every list of names has, as the song's pickers list them.
pub fn songs_by_name(setlist: &Setlist) -> Vec<String> {
    let songs: Vec<String> = setlist.song_names().into_iter().map(str::to_string).collect();
    sorted_names(&songs)
}

/// A row's name as it is.
fn name_as_it_is(name: &str) -> &str {
    name
}

fn named_row(name: String) -> ListedRow {
    ListedRow { name, icon: None }
}

fn mixer_rows(_: ReadScope<'_>) -> Vec<ListedRow> {
    MixerPlace::every().into_iter().map(|mixer| named_row(mixer.label())).collect()
}

fn draw_rows(_: ReadScope<'_>) -> Vec<ListedRow> {
    DRAW_NAMES.iter().map(|name| named_row((*name).to_string())).collect()
}

fn scale_rows(scope: ReadScope<'_>) -> Vec<ListedRow> {
    scope.setlist().names_of(SetSectionWords::SCALES).into_iter().map(named_row).collect()
}

/// The groups the Patterns list's patterns stand in: each group of the set's by name, then those in no group.
fn pattern_groups(scope: ReadScope<'_>) -> Vec<ListGroup> {
    let setlist = scope.setlist();
    let named = |name: String| {
        let names = setlist.patterns_in(Some(&name));
        ListGroup { title: name.clone(), kind: ListGroupKind::Named(name), names }
    };
    let ungrouped = ListGroup {
        title: MSG_WINDOW_UNGROUPED.to_string(),
        kind: ListGroupKind::Ungrouped,
        names: setlist.patterns_in(None),
    };
    setlist.pattern_groups().into_iter().map(named).chain([ungrouped]).collect()
}

fn pattern_rows(scope: ReadScope<'_>, names: &[String]) -> Vec<ListedRow> {
    let row = |name: &String| {
        let track_type = scope.setlist().pattern(name)?.get(&TRACK_TYPE);
        Some(ListedRow { name: name.clone(), icon: Some(track_type.icon()) })
    };
    names.iter().filter_map(row).collect()
}

fn groove_rows(scope: ReadScope<'_>) -> Vec<ListedRow> {
    scope.setlist().names_of(SetSectionWords::GROOVES).into_iter().map(named_row).collect()
}
