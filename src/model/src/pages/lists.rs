// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's lists, each declared once for every front end: the sections of the set its items are of, its columns'
//! headings, its rows as the set holds them, each by its name and the text of each column, how a row's name shows,
//! whether a person adds to it, and its groups where it shows its rows under their groups' headings.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::listing::ListActionKind;
use llamatron_core::editing::tab_name::TabName;
use llamatron_music_theory::tempo::seconds_at;
use llamatron_strings::text::labels::ColumnHeadings;
use llamatron_strings::text::window::MSG_WINDOW_UNGROUPED;
use llamatron_strings::{marks, shown};
use llamatron_synthesis::mixers::MixerPlace;

use crate::addresses::scope::ReadScope;
use crate::fields::shown_numbers::clock_from_rational;
use crate::file::constants::file_format::{SetSectionWords, DRAW_NAMES};
use crate::objects::generators::registry::{kind_of, section_label, GENERATOR_REGISTRY};
use crate::objects::groove::choice::{groove_label, groove_place};
use crate::objects::groove::factory::{groove_cells, is_factory_groove};
use crate::objects::naming::ListPlace;
use crate::objects::pattern::Pattern;
use crate::objects::scale::{NamedScale, KIND, ROOT};
use crate::objects::setlist::uses::{pattern_use_counts, uses_of};
use crate::objects::setlist::{Item, Setlist};
use crate::objects::song;
use crate::objects::track_type::TRACK_TYPE;
use crate::values::scale::ScaleType;

/// A list's row: the name of what it lists, the text of each of its columns, the first the name as shown, and the
/// picture it shows at its end, where its list shows one (a pattern's kind).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedRow {
    pub name: String,
    pub cells: Vec<String>,
    pub icon: Option<Icon>,
}

impl ListedRow {
    pub fn new(name: String, cells: Vec<String>) -> ListedRow {
        ListedRow { name, cells, icon: None }
    }

    /// The row with the picture it shows at its end.
    pub fn with_icon(self, icon: Icon) -> ListedRow {
        ListedRow { icon: Some(icon), ..self }
    }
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

/// The sections of the set a list's items are of: one section; each item its generator kind's; or none, for a list no
/// list edit changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListedSections {
    One(&'static str),
    OfKind,
    Nothing,
}

/// A list of the set's: the sections its items are of, its columns' headings, its rows as the set holds them, how a
/// row's name shows, where a row stands among the others, and whether a person adds to it, its list ending in the row
/// that adds an item and its rows standing in their places.
pub struct ItemList {
    pub sections: ListedSections,
    pub headings: &'static [&'static str],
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
    /// The one section of the set the list's items are of; none where they are of several or of none.
    pub fn section(&self) -> Option<&'static str> {
        match self.sections {
            ListedSections::One(section) => Some(section),
            ListedSections::OfKind | ListedSections::Nothing => None,
        }
    }

    /// The section of the set of the item a row names: the list's one section, else its generator kind's; none in a
    /// list no list edit changes.
    pub fn row_section(&self, scope: ReadScope<'_>, name: &str) -> Option<&'static str> {
        match self.sections {
            ListedSections::One(section) => Some(section),
            ListedSections::OfKind => kind_of(scope.setlist(), name).map(|kind| kind.section),
            ListedSections::Nothing => None,
        }
    }

    /// Whether the list offers an edit of a kind: its one section's list does, or one generator kind's; a list no list
    /// edit changes never does.
    pub fn offers(&self, kind: ListActionKind) -> bool {
        match self.sections {
            ListedSections::One(section) => Setlist::offers(section, kind),
            ListedSections::OfKind => {
                GENERATOR_REGISTRY.iter().any(|entry| Setlist::offers(entry.section, kind))
            }
            ListedSections::Nothing => false,
        }
    }
}

/// The set's scales in its order, the current song's marked: its root and kind, how many notes, how many things use it.
pub static SCALES: ItemList = ItemList {
    sections: ListedSections::One(SetSectionWords::SCALES),
    headings: &[
        ColumnHeadings::SELECT_SCALE,
        ColumnHeadings::SCALE,
        ColumnHeadings::NOTES,
        ColumnHeadings::USED,
    ],
    rows: ListRows::Every(scale_rows),
    label: name_as_it_is,
    place: ListPlace::from_name,
    is_added_to: true,
};

/// The set's patterns under their groups: each one's kind, steps, time at the song's tempo and how many things use it.
pub static PATTERNS: ItemList = ItemList {
    sections: ListedSections::One(SetSectionWords::PATTERNS),
    headings: &[
        ColumnHeadings::SELECT_PATTERN,
        ColumnHeadings::TYPE,
        ColumnHeadings::STEPS,
        ColumnHeadings::TIME,
        ColumnHeadings::USED,
    ],
    rows: ListRows::Grouped { groups: pattern_groups, rows: pattern_rows },
    label: name_as_it_is,
    place: ListPlace::from_name,
    is_added_to: true,
};

/// Every groove by its label, the one that plays straight first: where it comes from, its cells, a cell's length and
/// how many things use it.
pub static GROOVES: ItemList = ItemList {
    sections: ListedSections::One(SetSectionWords::GROOVES),
    headings: &[
        ColumnHeadings::SELECT_GROOVE,
        ColumnHeadings::FROM,
        ColumnHeadings::CELLS,
        ColumnHeadings::CELL,
        ColumnHeadings::USED,
    ],
    rows: ListRows::Every(groove_rows),
    label: groove_label,
    place: groove_place,
    is_added_to: true,
};

/// The set's generators in its order: each one's kind and how many things use it.
pub static GENERATORS: ItemList = ItemList {
    sections: ListedSections::OfKind,
    headings: &[ColumnHeadings::SELECT_ANY_GENERATOR, ColumnHeadings::KIND, ColumnHeadings::USED],
    rows: ListRows::Every(generator_rows),
    label: name_as_it_is,
    place: ListPlace::from_name,
    is_added_to: true,
};

/// A song's mixers, each by its name alone.
pub static MIXERS: ItemList = ItemList {
    sections: ListedSections::Nothing,
    headings: &[],
    rows: ListRows::Every(mixer_rows),
    label: name_as_it_is,
    place: ListPlace::from_name,
    is_added_to: false,
};

/// The draws a scene starts again, each by its name alone.
pub static DRAWS: ItemList = ItemList {
    sections: ListedSections::Nothing,
    headings: &[],
    rows: ListRows::Every(draw_rows),
    label: name_as_it_is,
    place: ListPlace::from_name,
    is_added_to: false,
};

/// The set's songs by name, in the order of the alphabet whatever their letters' case, as the song's pickers list them.
pub fn songs_by_name(setlist: &Setlist) -> Vec<String> {
    let mut songs: Vec<String> = setlist.song_names().into_iter().map(str::to_string).collect();
    songs.sort_by_key(|name| name.to_lowercase());
    songs
}

/// A row's name as it is.
fn name_as_it_is(name: &str) -> &str {
    name
}

/// A row of a name alone.
fn named_row(name: String) -> ListedRow {
    ListedRow::new(name.clone(), vec![name])
}

/// The tab of the mixer the Mixers list names by a row's name.
pub fn mixer_tab_named(name: &str) -> Option<TabName> {
    MixerPlace::every().into_iter().map(MixerPlace::tab).find(|tab| tab.label() == name)
}

fn mixer_rows(_: ReadScope<'_>) -> Vec<ListedRow> {
    MixerPlace::every().into_iter().map(|mixer| named_row(mixer.tab().label())).collect()
}

fn draw_rows(_: ReadScope<'_>) -> Vec<ListedRow> {
    DRAW_NAMES.iter().map(|name| named_row((*name).to_string())).collect()
}

fn scale_rows(scope: ReadScope<'_>) -> Vec<ListedRow> {
    let setlist = scope.setlist();
    let song_scale = scope.song().own(&song::SCALE);
    let scales =
        setlist.items(SetSectionWords::SCALES).iter().filter_map(|(name, item)| match item {
            Item::Scale(scale) => Some((name, scale)),
            _ => None,
        });
    let row = |(name, scale): (&String, &NamedScale)| {
        let is_song_scale = song_scale.as_deref() == Some(name.as_str());
        let mark = if is_song_scale { marks::MSG_SONG_SCALE_MARK } else { "" };
        let (root, kind) = (scale.get(&ROOT), scale.get(&KIND));
        let size = ScaleType::named(&kind).map_or(0, |kind| kind.shape().len());
        let uses = uses_of(setlist, SetSectionWords::SCALES, name).len();
        let cells = vec![
            format!("{name}{mark}"),
            shown::scale_root_and_kind(&root, &kind),
            size.to_string(),
            uses.to_string(),
        ];
        ListedRow::new(name.clone(), cells)
    };
    scales.map(row).collect()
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

/// The rows of patterns by name: each one's kind, steps, time at the song's tempo and how many things use it.
pub fn pattern_rows(scope: ReadScope<'_>, names: &[String]) -> Vec<ListedRow> {
    let setlist = scope.setlist();
    let tempo = scope.song().get(&song::TEMPO);
    let use_counts = pattern_use_counts(setlist);
    let patterns = names.iter().filter_map(|name| Some((name, setlist.pattern(name)?)));
    let row = |(name, pattern): (&String, &Pattern)| {
        let track_type = pattern.get(&TRACK_TYPE);
        let seconds = seconds_at(setlist.pattern_length(pattern), tempo);
        let uses = use_counts.get(name).copied().unwrap_or_default();
        let cells = vec![
            name.clone(),
            track_type.label().to_string(),
            pattern.step_count().to_string(),
            clock_from_rational(seconds),
            uses.to_string(),
        ];
        ListedRow::new(name.clone(), cells).with_icon(track_type.icon())
    };
    patterns.map(row).collect()
}

fn groove_rows(scope: ReadScope<'_>) -> Vec<ListedRow> {
    let setlist = scope.setlist();
    let row = |name: String| {
        let (cells, length) = groove_cells(setlist, &name);
        let from = if is_factory_groove(&name) {
            marks::MSG_FACTORY_GROOVE_SHOWN
        } else {
            marks::MSG_OWN_GROOVE_SHOWN
        };
        let uses = uses_of(setlist, SetSectionWords::GROOVES, &name).len();
        let cells = vec![
            groove_label(&name).to_string(),
            from.to_string(),
            numbers_text(&cells),
            length,
            uses.to_string(),
        ];
        ListedRow::new(name, cells)
    };
    setlist.names_of(SetSectionWords::GROOVES).into_iter().map(row).collect()
}

/// A groove's cells, each a number or none, as one text.
fn numbers_text(numbers: &[Option<i64>]) -> String {
    let number = |number: &Option<i64>| {
        number.map_or(marks::MSG_NO_NUMBER_MARK.to_string(), |number| number.to_string())
    };
    numbers.iter().map(number).collect::<Vec<String>>().join(marks::MSG_NUMBER_ROW_GAP)
}

fn generator_rows(scope: ReadScope<'_>) -> Vec<ListedRow> {
    let setlist = scope.setlist();
    let row = |(name, section): (String, &'static str)| {
        let uses = uses_of(setlist, section, &name).len();
        let cells = vec![name.clone(), section_label(section).to_string(), uses.to_string()];
        ListedRow::new(name, cells)
    };
    setlist.generators_in_order().into_iter().map(row).collect()
}
