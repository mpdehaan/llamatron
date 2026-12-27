// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tab of a page as every front end shows it: its rows above its columns, its columns, its blocks beside them and its
//! table under them, each row carrying the rows it is read and changed through.

use llamatron_core::editing::described::{HasLayout, SettingsTab};
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;

use crate::addresses::addressed::SharedRows;
use crate::commands::bars::{Bar, PAGE_BUTTONS};
use crate::commands::command::Command;
use crate::pages::artwork::PageArtwork;
use crate::pages::own_editors::EditedSetting;

/// A row of a page's tab: a setting, read and changed through the rows of the object it is of; a row of no setting, by
/// its label and its text, such as what plays into a submixer; or a heading over the rows after it, up to the next
/// heading, which shows only while one of them does; a button among the rows, by its command and the rows of the
/// object it acts on, such as a plugin effect's Open in its effect block; the level of the sound that comes in on an
/// audio input of the instrument's now, by which of its inputs it is, from 0, and the input's number on its interface;
/// or a blank line over the rows after it, which shows only where one of them does.
#[derive(Clone, Debug)]
pub enum PageRow {
    Setting { rows: SharedRows, setting: SettingId },
    Fixed { label: &'static str, text: String },
    Heading(String),
    Button { rows: SharedRows, command: Command },
    InputLevel { input: usize, number: i64 },
    BlankLine,
}

impl PageRow {
    /// The rows of settings of an object, each read and changed through its rows.
    pub fn settings(rows: &SharedRows, settings: &[SettingId]) -> Vec<PageRow> {
        let row = |setting: &SettingId| PageRow::Setting { rows: rows.clone(), setting: *setting };
        settings.iter().map(row).collect()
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

/// A column of a tab: its heading, its rows, the blank lines above it, so that its rows are beside
/// those under another column's heading, the fewest lines it takes, its heading's counted, so that a column whose rows
/// come and go does not change its height, and whether it starts a new row of columns under the row before.
#[derive(Clone, Debug)]
pub struct PageColumn {
    pub heading: String,
    pub rows: Vec<PageRow>,
    pub blank_lines_above: u32,
    pub fewest_lines: usize,
    pub is_row_start: bool,
}

impl PageColumn {
    pub fn new(heading: String, rows: Vec<PageRow>) -> PageColumn {
        let (blank_lines_above, fewest_lines, is_row_start) = (0, 0, false);
        PageColumn { heading, rows, blank_lines_above, fewest_lines, is_row_start }
    }

    /// The column's rows as a group of a longer column's, under its heading.
    pub fn into_rows_under_heading(self) -> impl Iterator<Item = PageRow> {
        std::iter::once(PageRow::Heading(self.heading)).chain(self.rows)
    }

    /// Every row of the column, as its tab places it.
    fn placed_rows(&self) -> impl Iterator<Item = PlacedRow<'_>> {
        self.rows.iter().map(PlacedRow::new)
    }
}

/// A row where its tab places it, with the item whose columns contain it, where one does.
pub struct PlacedRow<'t> {
    pub item: Option<&'t TabItemId>,
    pub row: &'t PageRow,
}

impl PlacedRow<'_> {
    fn new(row: &PageRow) -> PlacedRow<'_> {
        PlacedRow { item: None, row }
    }
}

/// A block of a tab, as its object declares it: a column under the block's heading, of the rows that choose what the
/// block contains, the first column of the chosen thing and the rows at the block's foot; and the chosen thing's
/// further columns, in the same box beside it.
#[derive(Clone, Debug)]
pub struct PageBlock {
    pub first: PageColumn,
    pub further: Vec<PageColumn>,
}

impl PageBlock {
    /// The block's columns, side by side.
    pub fn into_columns(self) -> Vec<PageColumn> {
        std::iter::once(self.first).chain(self.further).collect()
    }

    /// The block's rows where they are placed, from the top.
    fn placed_rows(&self) -> impl Iterator<Item = PlacedRow<'_>> {
        self.first.placed_rows().chain(self.further.iter().flat_map(PageColumn::placed_rows))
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
    fn placed_rows(&self) -> impl Iterator<Item = PlacedRow<'_>> {
        self.rows.iter().flat_map(|row| &row.cells).flatten().map(PlacedRow::new)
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

/// A list of a tab: what it lists, its heading, a row an item, each by the words that name it, which a row that adds
/// one follows; whether there is anything to add; and whether it scrolls in a box of its own, as a clip's patterns do,
/// or shows every row, as the generators a page lists do (1634 A).
#[derive(Clone, Debug)]
pub struct PageList {
    pub kind: PageListKind,
    pub heading: &'static str,
    pub rows: Vec<String>,
    pub can_add: bool,
    pub is_scrolled: bool,
}

/// What a tab's list lists: the patterns a clip plays, or the generators a track, a scene or a clip lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageListKind {
    ClipPatterns,
    Generators,
}

/// An item of a tab's list of items: the tab's name, and the item's key there, which stays while the item is renamed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabItemId {
    pub tab: TabName,
    pub key: String,
}

/// What a tab's list shows of an item beside its name, such as a section's Energy and its bars: a number drawn as a
/// gauge over its range, and a text after it.
#[derive(Clone, Debug)]
pub struct ItemDetail {
    pub number: i64,
    pub range: (i64, i64),
    pub text: String,
}

/// The headings of what a tab's list shows beside its items' names: the gauge's and the text's.
#[derive(Clone, Debug)]
pub struct ItemDetailHeadings {
    pub gauge: String,
    pub text: String,
}

/// An item of a tab, such as a new song's player: what it is, its name, what the list shows beside it, and the columns
/// the tab shows while it is chosen.
#[derive(Clone, Debug)]
pub struct TabItem {
    pub id: TabItemId,
    pub name: String,
    pub detail: Option<ItemDetail>,
    pub columns: Vec<PageColumn>,
}

/// A list of items beside a tab's columns, under its heading and, where it has them, those of what it shows beside a
/// name, and whether a row after them all adds an item; the item chosen decides which columns show.
#[derive(Clone, Debug)]
pub struct TabItems {
    pub heading: String,
    pub detail_headings: Option<ItemDetailHeadings>,
    pub items: Vec<TabItem>,
    pub is_added_to: bool,
}

impl TabItems {
    /// The item whose columns show: the one among those chosen, else the first; none in a list of none.
    pub fn shown(&self, chosen: &[TabItemId]) -> Option<&TabItem> {
        self.items.iter().find(|item| chosen.contains(&item.id)).or_else(|| self.items.first())
    }
}

/// What stands above a tab's own rows, where anything does: the page's object's name, typed in a field of its own; or
/// the current song, chosen among the set's, and its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TabHead {
    Name(String),
    CurrentSong(String),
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
/// pictures it shows, where it shows a part's, and how loud the part is, in percent of its loudest, which the pictures
/// are as high as; whether nothing uses the part, as a modulator that no route of the Mod Matrix reads; whether the part
/// has nothing chosen, as an envelope that is off; whether what the part is, is how many of its things are used, as the
/// Mod Matrix's; a shorter title for a tile too narrow for its own; and whether the tile shows its tab's settings in
/// place of pictures, as a sound made outside the built-in synth does, its tab then having no panel under the tiles.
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
            level_percent: FULL_PERCENT,
            is_unused: false,
            is_empty: false,
            is_count: false,
            short_title: title.to_uppercase(),
            has_settings: false,
        }
    }
}

/// The switch a tab shows beside its name, such as a generator's: the setting of the tab's that it flips, and whether it
/// is on.
#[derive(Clone, Debug)]
pub struct TabSwitch {
    pub flips: EditedSetting,
    pub is_on: bool,
}

/// A tab of a page: its name, the title it shows in place of its name's label where its object names it, as a kit's
/// drum, the tile it is chosen on where its page has tiles, the settings above the tabs, what is above its rows, its
/// lines of fields side by side above everything else, as over a pattern's drawing, its rows above its columns, the
/// sentence under them that tells a person what the tab is for, where it has one, its list of items, whose chosen item's
/// columns are first among its columns, its columns in rows, the rows that its first column can have as the object's
/// settings change, whose labels it has room for, where it names them, its blocks side by side under them, its table
/// under them, its list in their place, its remarks under everything, the bar of buttons of its own at the foot of its
/// settings, where it has one, as a plugin's Open, the bars of buttons under the page, its mark where it has one,
/// whether it starts a group of tabs, as a page's first tab always does, and the picture printed under the glass while
/// it is shown, where there is one.
#[derive(Clone, Debug)]
pub struct PageTab {
    pub name: TabName,
    pub title: Option<String>,
    pub tile: Option<TabTile>,
    pub above_tabs: Vec<PageRow>,
    pub head: Option<TabHead>,
    pub lines: Vec<Vec<PageField>>,
    pub top: Vec<PageRow>,
    pub info: Option<&'static str>,
    pub items: Option<TabItems>,
    pub columns: Vec<PageColumn>,
    pub first_rows: Vec<PageRow>,
    pub blocks: Vec<PageBlock>,
    pub table: Option<PageTable>,
    pub list: Option<PageList>,
    pub remarks: &'static [&'static str],
    pub foot_bar: Option<&'static Bar>,
    pub buttons: &'static [&'static Bar],
    pub switch: Option<TabSwitch>,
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
            tile: None,
            above_tabs: Vec::new(),
            head: None,
            lines: Vec::new(),
            top: Vec::new(),
            info: None,
            items: None,
            columns: Vec::new(),
            first_rows: Vec::new(),
            blocks: Vec::new(),
            table: None,
            list: None,
            remarks: &[],
            foot_bar: None,
            buttons: &PAGE_BUTTONS,
            switch: None,
            is_group_start: false,
            artwork: None,
        }
    }

    /// Every row of the tab where it is placed, each item's among them.
    pub fn placed_rows(&self) -> impl Iterator<Item = PlacedRow<'_>> {
        let items = self.items.iter().flat_map(|list| &list.items);
        let of_items = items.flat_map(|item| {
            let rows = item.columns.iter().flat_map(PageColumn::placed_rows);
            rows.map(|row| PlacedRow { item: Some(&item.id), ..row })
        });
        of_items.chain(self.own_rows())
    }

    /// The rows that show whichever item is chosen, in the order the tab places them.
    fn own_rows(&self) -> impl Iterator<Item = PlacedRow<'_>> {
        self.above_tabs
            .iter()
            .chain(self.lines.iter().flatten().map(|field| &field.row))
            .chain(&self.top)
            .map(PlacedRow::new)
            .chain(self.columns.iter().flat_map(PageColumn::placed_rows))
            .chain(self.blocks.iter().flat_map(PageBlock::placed_rows))
            .chain(self.table.iter().flat_map(PageTable::placed_rows))
    }

    /// The tabs of the rows of an object of a type, each placed as the type's layout places it.
    pub fn all_placed<O: HasLayout<C>, C>(rows: &SharedRows) -> Vec<PageTab> {
        let placed = O::settings_layout().tab_placements();
        placed.into_iter().map(|tab| PageTab::from_placed(tab, rows)).collect()
    }

    /// A tab of an object's rows, placed as its layout places them, a column with no heading of its own under the tab's
    /// name.
    pub fn from_placed(placed: SettingsTab, rows: &SharedRows) -> PageTab {
        let of_tab = placed.name.label();
        let mut columns = Vec::new();
        for (row, group) in placed.column_groups.into_iter().enumerate() {
            for (at, (heading, settings)) in group.into_iter().enumerate() {
                let rows = PageRow::settings(rows, &settings);
                let column = PageColumn::new(heading.text(&of_tab), rows);
                columns.push(PageColumn { is_row_start: row > 0 && at == 0, ..column });
            }
        }
        PageTab {
            top: PageRow::settings(rows, &placed.top),
            info: placed.info,
            columns,
            remarks: placed.remarks,
            ..PageTab::new(placed.name)
        }
    }
}
