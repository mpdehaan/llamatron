// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's lists as every front end shows them: each row's name and the text of each of its columns, under the
//! headings beside them, the first column the name as shown.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::units::seconds_at;
use llamatron_model::file::constants::file_format::{SetSectionWords, DRAW_NAMES};
use llamatron_model::objects::groove_choice::groove_label;
use llamatron_model::objects::named::{KIND, ROOT};
use llamatron_model::objects::naming::name_order;
use llamatron_model::objects::pattern::GROUP;
use llamatron_model::objects::setlist::uses::{pattern_use_counts, uses_of};
use llamatron_model::objects::setlist::Item;
use llamatron_model::objects::song;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_model::schema::tables::generator_registry::section_label;
use llamatron_model::values::scale::ScaleType;
use llamatron_strings::text::labels::{self, ColumnHeadings};
use llamatron_strings::{marks, shown};
use llamatron_synthesis::mixers::MixerPlace;

use crate::document::named::{groove_cells, is_factory_groove};
use crate::document::settings::exact_text;
use crate::document::Document;
use crate::playback::clock::clock_from_rational;

pub const SONG_HEADINGS: [&str; 6] = [
    ColumnHeadings::SELECT_SONG,
    ColumnHeadings::CURRENT,
    ColumnHeadings::TEMPO,
    ColumnHeadings::SCALE,
    ColumnHeadings::TRACKS,
    ColumnHeadings::SCENES,
];
pub const SCALE_HEADINGS: [&str; 4] = [
    ColumnHeadings::SELECT_SCALE,
    ColumnHeadings::SCALE,
    ColumnHeadings::NOTES,
    ColumnHeadings::USED,
];
pub const PATTERN_HEADINGS: [&str; 5] = [
    ColumnHeadings::SELECT_PATTERN,
    ColumnHeadings::TYPE,
    ColumnHeadings::STEPS,
    ColumnHeadings::TIME,
    ColumnHeadings::USED,
];
pub const GROOVE_HEADINGS: [&str; 5] = [
    ColumnHeadings::SELECT_GROOVE,
    ColumnHeadings::FROM,
    ColumnHeadings::CELLS,
    ColumnHeadings::CELL,
    ColumnHeadings::USED,
];
pub const GENERATOR_HEADINGS: [&str; 3] =
    [ColumnHeadings::SELECT_ANY_GENERATOR, ColumnHeadings::KIND, ColumnHeadings::USED];

/// A list's row: the name of what it lists, and the text of each of its columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedRow {
    pub name: String,
    pub cells: Vec<String>,
}

impl ListedRow {
    pub fn new(name: String, cells: Vec<String>) -> ListedRow {
        ListedRow { name, cells }
    }
}

/// A song's mixers, each a row of its name alone.
pub fn mixer_rows() -> Vec<ListedRow> {
    MixerPlace::every().into_iter().map(|mixer| named_row(mixer.label())).collect()
}

/// The draws a scene starts again, each a row of its name alone.
pub fn draw_rows() -> Vec<ListedRow> {
    DRAW_NAMES.iter().map(|name| named_row((*name).to_string())).collect()
}

/// A row of a name alone.
fn named_row(name: String) -> ListedRow {
    ListedRow { cells: vec![name.clone()], name }
}

/// A groove's cells, each a number or none, as one text.
pub fn numbers_text(numbers: &[Option<i64>]) -> String {
    let shown: Vec<String> = numbers
        .iter()
        .map(|number| {
            number.map_or(marks::MSG_NO_NUMBER_MARK.to_string(), |number| number.to_string())
        })
        .collect();
    shown.join(marks::MSG_NUMBER_ROW_GAP)
}

impl Document {
    /// The set's songs in its order, the current one marked: its tempo, scale, and how many tracks and scenes it has.
    pub fn song_rows(&self) -> Vec<ListedRow> {
        let setlist = self.setlist();
        let current = self.current_song_name();
        let songs =
            setlist.song_names().into_iter().filter_map(|name| Some((name, setlist.song(name)?)));
        songs
            .map(|(name, song)| {
                let mark = if name == current { marks::MSG_CURRENT_SONG_MARK } else { "" };
                let scale =
                    song.own(&song::SCALE).unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string());
                let cells = vec![
                    name.to_string(),
                    mark.to_string(),
                    exact_text(song.get(&song::TEMPO)),
                    scale,
                    song.track_names().len().to_string(),
                    song.scenes().len().to_string(),
                ];
                ListedRow { name: name.to_string(), cells }
            })
            .collect()
    }

    /// The set's scales in its order, the current song's marked: its notes, how many, and how many things use it.
    pub fn scale_rows(&self) -> Vec<ListedRow> {
        let setlist = self.setlist();
        let song_scale = self.song().own(&song::SCALE);
        let scales =
            setlist.items(SetSectionWords::SCALES).iter().filter_map(|(name, item)| match item {
                Item::Scale(scale) => Some((name, scale)),
                _ => None,
            });
        scales
            .map(|(name, scale)| {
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
                ListedRow { name: name.clone(), cells }
            })
            .collect()
    }

    /// The groups the set's patterns are in, by name.
    pub fn pattern_groups(&self) -> Vec<String> {
        let patterns = self.setlist().items(SetSectionWords::PATTERNS);
        let mut groups: Vec<String> =
            patterns.iter().filter_map(|(_, item)| group_of(item)).collect();
        groups.sort_by_key(|group| name_order(group));
        groups.dedup();
        groups
    }

    /// The names of the set's patterns in a group, or in none, in the set's order.
    pub fn patterns_in(&self, group: Option<&str>) -> Vec<String> {
        let patterns = self.setlist().items(SetSectionWords::PATTERNS);
        let found = patterns.iter().filter(|(_, item)| group_of(item).as_deref() == group);
        found.map(|(name, _)| name.clone()).collect()
    }

    /// Patterns by name: each one's kind, steps, time at the song's tempo and how many things use it.
    pub fn pattern_rows(&self, names: &[String]) -> Vec<ListedRow> {
        let setlist = self.setlist();
        let tempo = self.song().get(&song::TEMPO);
        let use_counts = pattern_use_counts(setlist);
        let patterns = names.iter().filter_map(|name| Some((name, setlist.pattern(name)?)));
        patterns
            .map(|(name, pattern)| {
                let kind = match pattern.get(&TRACK_TYPE) {
                    TrackType::Normal => labels::MSG_NORMAL_KIND_COLUMN,
                    TrackType::Drum => labels::MSG_DRUM_KIND_COLUMN,
                    TrackType::Kit => labels::MSG_KIT_KIND_COLUMN,
                };
                let seconds = seconds_at(setlist.pattern_length(pattern), tempo);
                let uses = use_counts.get(name).copied().unwrap_or_default();
                let cells = vec![
                    name.clone(),
                    kind.to_string(),
                    pattern.step_count().to_string(),
                    clock_from_rational(seconds),
                    uses.to_string(),
                ];
                ListedRow { name: name.clone(), cells }
            })
            .collect()
    }

    /// The factory grooves, then the set's own: where each comes from, its cells, a cell's length and how many things
    /// use it.
    pub fn groove_rows(&self) -> Vec<ListedRow> {
        let names = self.names_of(SetSectionWords::GROOVES);
        names
            .into_iter()
            .map(|name| {
                let (cells, length) = groove_cells(self.setlist(), &name);
                let from = if is_factory_groove(&name) {
                    marks::MSG_FACTORY_GROOVE_SHOWN
                } else {
                    marks::MSG_OWN_GROOVE_SHOWN
                };
                let uses = uses_of(self.setlist(), SetSectionWords::GROOVES, &name).len();
                let cells = vec![
                    groove_label(&name).to_string(),
                    from.to_string(),
                    numbers_text(&cells),
                    length,
                    uses.to_string(),
                ];
                ListedRow { name, cells }
            })
            .collect()
    }

    /// The set's generators in its order: each one's kind and how many things use it.
    pub fn generator_rows(&self) -> Vec<ListedRow> {
        let setlist = self.setlist();
        setlist
            .generators_in_order()
            .into_iter()
            .map(|(name, section)| {
                let uses = uses_of(setlist, section, &name).len();
                let cells =
                    vec![name.clone(), section_label(section).to_string(), uses.to_string()];
                ListedRow { name, cells }
            })
            .collect()
    }
}

fn group_of(item: &Item) -> Option<String> {
    match item {
        Item::Pattern(pattern) => pattern.own(&GROUP),
        _ => None,
    }
}
