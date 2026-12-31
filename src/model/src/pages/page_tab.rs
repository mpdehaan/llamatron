// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tab of a page as every front end shows it: its rows above its columns, its columns and its
//! table under them, each row with the rows it is read and changed through.

use llamatron_core::editing::column::{PlacedColumn, PlacedGroup};
use llamatron_core::editing::described::{HasLayout, SettingsTab};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::ramp_graph::RampGraph;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::tab_name::TabName;

use crate::addresses::addressed::SharedRows;
use crate::commands::bars::Bar;
use crate::commands::command::Command;
use crate::pages::artwork::PageArtwork;
use crate::pages::column_places::ColumnPlace;

/// A row of a page's tab: a setting, read and changed through the rows of the object it is of; a row of no setting, by
/// its label and its text, such as what plays into a submixer; or a heading over the rows after it, up to the next
/// heading, which shows only while one of them does; a button among the rows, by its command and the rows of the
/// object it acts on, such as a plugin effect's Open in its effect block; or the level of the sound that comes in on an
/// audio input of the instrument's now, by which of its inputs it is, from 0, and the input's number on its interface.
/// A name is that of the page's own object, which typing in its field changes.
#[derive(Clone, Debug)]
pub enum PageRow {
    Setting { rows: SharedRows, setting: SettingId },
    Name(String),
    Fixed { label: &'static str, text: String },
    Heading(String),
    Button { rows: SharedRows, command: Command },
    InputLevel { input: usize, number: i64 },
}

impl PageRow {
    /// The rows of settings of an object, each read and changed through its rows.
    pub fn settings(rows: &SharedRows, settings: &[SettingId]) -> Vec<PageRow> {
        let row = |setting: &SettingId| PageRow::Setting { rows: rows.clone(), setting: *setting };
        settings.iter().map(row).collect()
    }

    /// The rows of a group of settings that a tab places, under the group's heading where it has one.
    fn group(rows: &SharedRows, group: &PlacedGroup) -> impl Iterator<Item = PageRow> {
        let heading = group.heading.map(|heading| PageRow::Heading(heading.to_string()));
        heading.into_iter().chain(PageRow::settings(rows, &group.settings))
    }

    /// The buttons of a bar as rows, each acting on the object of some rows.
    pub fn buttons(rows: &SharedRows, bar: &Bar) -> Vec<PageRow> {
        bar.commands().map(|command| PageRow::Button { rows: rows.clone(), command }).collect()
    }
}

/// A field of a line of fields: its row, under the label the line gives it where it gives one, else the row's own.
#[derive(Clone, Debug)]
pub struct PageField {
    pub label: Option<&'static str>,
    pub row: PageRow,
}

/// `switch` is the row of the switch in the heading, which turns every other row of the column off, and its graph with
/// them. `every_row` is every row that can show in the column's place, where a choice changes which do, and
/// `fewest_lines` the lines reserved for them, the heading counted, so that the column does not change its size.
/// `is_row_start` says that the column starts a new row of columns under the row before.
#[derive(Clone, Debug)]
pub struct PageColumn {
    pub heading: Option<String>,
    pub switch: Option<PageRow>,
    pub rows: Vec<PageRow>,
    pub every_row: Vec<PageRow>,
    pub graph: Option<RampGraph>,
    pub fewest_lines: usize,
    pub is_row_start: bool,
}

impl PageColumn {
    pub fn new(heading: Option<String>, rows: Vec<PageRow>) -> PageColumn {
        PageColumn {
            heading,
            switch: None,
            rows,
            every_row: Vec::new(),
            graph: None,
            fewest_lines: 0,
            is_row_start: false,
        }
    }

    pub fn placed_rows(&self) -> impl Iterator<Item = &PageRow> {
        self.switch.iter().chain(&self.rows)
    }

    /// The column's rows as a group of a longer column's, under its heading.
    pub fn into_rows_under_heading(self) -> impl Iterator<Item = PageRow> {
        self.heading.map(PageRow::Heading).into_iter().chain(self.rows)
    }
}

/// A table of a tab: its columns, and a row of cells for each of its items.
#[derive(Clone, Debug)]
pub struct PageTable {
    pub columns: Vec<PageTableColumn>,
    pub rows: Vec<PageTableRow>,
}

impl PageTable {
    /// The rows that the table's cells show, row by row.
    fn placed_rows(&self) -> impl Iterator<Item = &PageRow> {
        self.rows.iter().flat_map(|row| &row.cells).flatten()
    }
}

/// A column of a table: its heading, and every value its cells can show, so that a front end makes it as wide as its
/// widest.
#[derive(Clone, Debug)]
pub struct PageTableColumn {
    pub heading: &'static str,
    pub values: Vec<String>,
}

/// A row of a table: its label, a row under each column where it has one there, the line saying what it does, where it
/// has one, and whether it does nothing.
#[derive(Clone, Debug)]
pub struct PageTableRow {
    pub label: String,
    pub cells: Vec<Option<PageRow>>,
    pub remark: Option<String>,
    pub is_idle: bool,
}

/// Where a tile is among a page's tiles: its row and its first column, from 0, and how many rows and columns it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub struct TilePlace {
    pub row: usize,
    pub column: usize,
    pub rows: usize,
    pub columns: usize,
}

/// The tile a tab is chosen on, on a page that shows its tabs as tiles: where the tile is, its title and what its part
/// is, such as a filter's type; what the panel under the tiles says after this tab's own name, such as a modulator's
/// type; where several tabs share the tile, how many are side by side on it, what this one is called there, such as a
/// modulator's number, and what it says at the end of that line, such as a drum's Model; the key of the part whose
/// pictures it shows, where it shows a part's; the name shown in the middle in place of pictures, as that of the plugin
/// an effect slot plays through; how loud the part is, in percent of its loudest, which the pictures are as high as;
/// whether nothing uses the part, as a modulator that no route of the Mod Matrix reads; whether the part has nothing
/// chosen, as an envelope that is off; whether what the part is, is how many of its things are used, as the Mod
/// Matrix's; a shorter title for a tile too narrow for its own; and whether the tile shows its tab's settings in place
/// of pictures, as a sound made outside the built-in synth does, its tab then having no panel under the tiles.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub struct TabTile {
    pub place: TilePlace,
    pub title: String,
    pub detail: String,
    pub panel_detail: Option<String>,
    pub tabs_across: usize,
    pub label: Option<String>,
    pub label_detail: Option<String>,
    pub part: Option<String>,
    pub name: Option<String>,
    pub level_percent: u32,
    pub is_unused: bool,
    pub is_empty: bool,
    pub is_count: bool,
    pub short_title: String,
    pub has_settings: bool,
}

/// The level of a part as loud as it can be.
const FULL_PERCENT: u32 = 100;

impl TabTile {
    /// The tile of one tab, in a place and under a title, which says nothing more yet.
    pub fn new(place: TilePlace, title: &str) -> TabTile {
        TabTile {
            place,
            title: title.to_uppercase(),
            detail: String::new(),
            panel_detail: None,
            tabs_across: 1,
            label: None,
            label_detail: None,
            part: None,
            name: None,
            level_percent: FULL_PERCENT,
            is_unused: false,
            is_empty: false,
            is_count: false,
            short_title: title.to_uppercase(),
            has_settings: false,
        }
    }
}

/// A tab of a page: its name, the title it shows in place of its name's label where its object names it, as a kit's
/// drum, the tile it is chosen on where its page has tiles, the row of the setting that chooses what its part is, such as
/// a filter's type, which its tile shows, the page's header, a line of fields at its top on every tab, the settings
/// under the header and above the tabs, the text above everything on it that says what
/// its settings are for, where it has one, its lines of fields side by side above everything else, as over a pattern's
/// drawing, its rows above its columns, its columns in rows, its table under them, its remarks under everything, the
/// bar of buttons of its own at the foot of its settings, where it has one, as a plugin's Open, whether a generator whose
/// settings it shows is on, whether it starts a group of tabs, as a page's first tab always does, and the picture printed
/// under the glass while it is shown, where there is one. Where it is one of several tabs of one part of the page, which
/// all have the part's tile and title, it has what it is called among them, as the Guitar's Hardware, and its columns are
/// placed as its layout places them, each with every row that it can show.
#[derive(Clone, Debug)]
pub struct PageTab {
    pub name: TabName,
    pub title: Option<String>,
    pub label_in_part: Option<String>,
    pub tile: Option<TabTile>,
    pub type_row: Option<PageRow>,
    pub header: Vec<PageRow>,
    pub above_tabs: Vec<PageRow>,
    pub introduction: Option<&'static str>,
    pub lines: Vec<Vec<PageField>>,
    pub top: Vec<PageRow>,
    pub columns: Vec<PageColumn>,
    pub table: Option<PageTable>,
    pub remarks: &'static [&'static str],
    pub foot_bar: Option<&'static Bar>,
    pub is_on: bool,
    pub is_group_start: bool,
    pub artwork: Option<PageArtwork>,
}

impl PageTab {
    /// What the tab is called: its own title, else its name's label.
    pub fn shown_title(&self) -> String {
        self.title.clone().unwrap_or_else(|| self.name.label())
    }

    /// Whether the tab says anything beside its settings: a remark of its own or one of a row of its table.
    pub fn has_remarks(&self) -> bool {
        let mut rows = self.table.iter().flat_map(|table| &table.rows);
        !self.remarks.is_empty() || rows.any(|row| row.remark.is_some())
    }

    /// A tab of a name, with nothing on it yet.
    pub fn new(name: TabName) -> PageTab {
        PageTab {
            name,
            title: None,
            label_in_part: None,
            tile: None,
            type_row: None,
            header: Vec::new(),
            above_tabs: Vec::new(),
            introduction: None,
            lines: Vec::new(),
            top: Vec::new(),
            columns: Vec::new(),
            table: None,
            remarks: &[],
            foot_bar: None,
            is_on: false,
            is_group_start: false,
            artwork: None,
        }
    }

    /// Adds the columns of another generator that shares the tab, which is then on where either generator is on.
    pub(crate) fn join(&mut self, other: PageTab) {
        self.columns.extend(other.columns);
        self.is_on |= other.is_on;
    }

    /// Every row of the tab, in the order the tab places them.
    pub fn placed_rows(&self) -> impl Iterator<Item = &PageRow> {
        self.header
            .iter()
            .chain(&self.above_tabs)
            .chain(&self.type_row)
            .chain(self.lines.iter().flatten().map(|field| &field.row))
            .chain(&self.top)
            .chain(self.columns.iter().flat_map(PageColumn::placed_rows))
            .chain(self.table.iter().flat_map(PageTable::placed_rows))
    }

    /// The tabs of the rows of an object of a type, each placed as the type's layout places it.
    pub fn all_placed<O: HasLayout<C>, C>(rows: &SharedRows) -> Vec<PageTab> {
        let placed = O::settings_layout().tab_placements();
        placed.into_iter().map(|tab| PageTab::from_placed(tab, rows)).collect()
    }

    /// A tab of an object's rows whose columns have fixed places, a blank column in each place where none shows now.
    pub(crate) fn from_places(
        mut placed: SettingsTab,
        groups: Vec<Vec<ColumnPlace>>,
        rows: &SharedRows,
    ) -> PageTab {
        let room =
            |place: &ColumnPlace| (PageRow::settings(rows, &place.every_setting), place.most_lines);
        let rooms: Vec<_> = groups.iter().flatten().map(room).collect();
        let shown = |place: ColumnPlace| {
            place.shown.unwrap_or_else(|| PlacedColumn::from_settings(Vec::new()))
        };
        placed.column_groups =
            groups.into_iter().map(|group| group.into_iter().map(shown).collect()).collect();
        let mut tab = PageTab::from_placed(placed, rows);
        for (column, (every_row, fewest_lines)) in tab.columns.iter_mut().zip(rooms) {
            column.every_row = every_row;
            column.fewest_lines = fewest_lines;
        }
        tab
    }

    /// A tab of an object's rows, placed as its layout places them, a column under the heading of its place under the
    /// tab's name.
    pub fn from_placed(placed: SettingsTab, rows: &SharedRows) -> PageTab {
        let of_tab = placed.name.label();
        let switch_row = |switch: &'static Setting<FlagKind>| PageRow::Setting {
            rows: rows.clone(),
            setting: switch.id(),
        };
        let mut columns = Vec::new();
        for (row, group) in placed.column_groups.into_iter().enumerate() {
            for (at, placed) in group.into_iter().enumerate() {
                let rows =
                    placed.groups.iter().flat_map(|group| PageRow::group(rows, group)).collect();
                let heading = placed.heading.map(|heading| heading.text(&of_tab));
                let column = PageColumn::new(heading, rows);
                let is_row_start = row > 0 && at == 0;
                let switch = placed.switch.map(switch_row);
                columns.push(PageColumn { switch, is_row_start, graph: placed.graph, ..column });
            }
        }
        let switch = placed.switch.map(switch_row);
        PageTab {
            introduction: placed.introduction,
            top: switch.into_iter().chain(PageRow::settings(rows, &placed.top)).collect(),
            columns,
            remarks: placed.remarks,
            ..PageTab::new(placed.name)
        }
    }
}
