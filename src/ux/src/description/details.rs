// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The details look: any object's tabs of column groups of columns of fields.

use std::ops::Range;

use llamatron_core::editing::control::TextArea;
use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::bars::{Bar, PAGE_BUTTONS};
use llamatron_model::commands::command::Command;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::pages::artwork::PageArtwork;
use llamatron_model::pages::page_tab::TabTile;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_session::navigation::focus::{FieldId, Focus};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::UiBarButton;
use crate::description::drawing::UiDrawing;
use crate::description::list::{UiListDescription, UiListHeading, UiListRow};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The lines a heading over a field takes: a blank one, and its own.
pub(crate) const HEADING_ABOVE_LINES: u32 = 2;

/// One object's page: the fields above its tabs, each in a box of its own; its tabs; the top line of the panel under
/// them, where they are tiles; and what the chosen tab contains: a drawing over the rest, such as a dialog's remarks
/// above its fields; its column groups stacked top to bottom, the first of a tab's columns a list where it has one, such
/// as a clip's patterns; a drawing in character cells, or sections that open and close, as the draws', and the rule closing their box under the last; on a page with
/// more than one view, the switch between them; and the page's own buttons under its tab box, such as the song page's
/// Save, with the one the keys' cursor is on while the keys are on them; the chosen tab's remarks at the page's foot;
/// the marks at a pattern editor's upper right, each a button showing a setting of the set by its face; and the picture
/// printed under the glass with the page's kind in words, where the page has one.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiDetailsDescription {
    pub opening: Option<UiDrawing>,
    pub grid: Option<UiDrawing>,
    pub sections: Vec<UiPageSection>,
    pub closing: Option<UiDrawing>,
    pub above_tabs: Vec<UiColumnDescription>,
    pub tabs: UiTabRow,
    pub panel: Option<UiPartPanel>,
    pub tab_box: UiTabBoxMeasure,
    pub groups: Vec<UiColumnGroupDescription>,
    /// The buttons at the foot of the chosen tab's settings, where it has any.
    pub tab_buttons: Vec<UiPlacedButton>,
    pub cursor: Option<UiTargetId>,
    /// The bars its buttons are drawn from, those of the tab shown or, on a page of no tabs, every page's.
    #[serde(skip)]
    pub bars: &'static [&'static Bar],
    pub buttons: Vec<UiBarButton>,
    pub button_cursor: Option<Command>,
    pub remarks: Vec<String>,
    pub table: Option<UiFieldTable>,
    pub marks: Vec<UiBarButton>,
    pub artwork: Option<PageArtwork>,
}

/// A section of a page that opens and closes, as a pattern's steps' do: its title with the mark that it is open or
/// closed, that mark, its heading's line as the terminal draws it, that title in it and the box's sides at either end,
/// whether it is open, and its lines as the terminal draws them while it is open.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPageSection {
    pub target: UiTargetId,
    #[serde(skip)]
    pub section: Option<RowSection>,
    pub title: String,
    pub mark: String,
    pub line: String,
    pub is_open: bool,
    pub grid: UiDrawing,
}

/// A page with nothing on it, its buttons every page's.
impl Default for UiDetailsDescription {
    fn default() -> UiDetailsDescription {
        UiDetailsDescription {
            opening: None,
            grid: None,
            sections: Vec::new(),
            closing: None,
            above_tabs: Vec::new(),
            tabs: UiTabRow::new(Vec::new()),
            panel: None,
            tab_box: UiTabBoxMeasure { rows: 0, has_remarks: false },
            groups: Vec::new(),
            tab_buttons: Vec::new(),
            cursor: None,
            bars: &PAGE_BUTTONS,
            buttons: Vec::new(),
            button_cursor: None,
            remarks: Vec::new(),
            table: None,
            marks: Vec::new(),
            artwork: None,
        }
    }
}

impl UiDetailsDescription {
    /// Every target with the place it is, top to bottom: the fields above the tabs; the tabs; the types of the parts on
    /// their tiles; group by group, the rows of the group's list, then its fields column by column; the buttons at the
    /// foot of the tab's settings; the table's fields; then the sections, and last the drawing that has its own cursor.
    pub fn places(&self) -> Vec<(UiTargetId, Focus)> {
        let mut places: Vec<_> =
            self.fields_above_tabs().filter_map(UiFieldDescription::place).collect();
        places.extend(
            self.tabs.labels.iter().filter_map(|tab| Some((tab.target, Focus::Tab(tab.name?)))),
        );
        places.extend(self.type_fields().filter_map(UiFieldDescription::place));
        places.extend(self.group_places());
        places.extend(self.groups.iter().flat_map(UiColumnGroupDescription::places));
        places.extend(
            self.tab_buttons
                .iter()
                .map(|placed| (placed.target, Focus::Button(placed.button.action))),
        );
        let cells = self.table.iter().flat_map(UiFieldTable::cells);
        places.extend(cells.filter_map(UiFieldDescription::place));
        places.extend(
            self.sections
                .iter()
                .filter_map(|section| Some((section.target, Focus::Section(section.section?)))),
        );
        // Of the steps' drawings, one a section, the one marking a cursor cell has the cursor; a page's only drawing, as
        // the piano roll's, has it wherever it draws it, a note under the cursor drawn shaded rather than marked.
        let is_only = self.sections.is_empty();
        places.extend(
            self.grids()
                .filter(|grid| is_only || grid.drawing.has_cursor())
                .filter_map(|grid| Some((grid.target?, Focus::GridCell))),
        );
        places
    }

    /// The type of each part whose type is chosen on its tile, such as a filter's, tile by tile.
    pub(crate) fn type_fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        self.tabs.labels.iter().filter_map(|tab| tab.type_field.as_ref())
    }

    /// The tab whose part has a field as its type; none for any other field.
    pub(crate) fn tab_of_type(&self, id: &FieldId) -> Option<TabName> {
        let has_it = |tab: &&UiTabLabel| {
            tab.type_field.as_ref().and_then(UiFieldDescription::id) == Some(id)
        };
        self.tabs.labels.iter().find(has_it)?.name
    }

    /// The type of the part of a tab, where it is chosen on the part's tile.
    pub(crate) fn type_of_tab(&self, name: TabName) -> Option<&UiFieldDescription> {
        self.tabs.labels.iter().find(|tab| tab.name == Some(name))?.type_field.as_ref()
    }

    /// Where the cursor is while a field is changed: on the tile of a part for the part's type, else on the field.
    pub(crate) fn cursor_place_of(&self, id: &FieldId) -> Focus {
        self.tab_of_type(id).map_or_else(|| Focus::Field(id.clone()), Focus::Tab)
    }

    /// The names of the panel's groups of settings, each by the first field of its group.
    fn group_places(&self) -> impl Iterator<Item = (UiTargetId, Focus)> + '_ {
        let named = self.panel.iter().flat_map(|panel| &panel.groups);
        named.filter_map(|group| {
            let first = self.column_fields().find(|field| field.target == group.first)?;
            Some((group.target, Focus::SettingsGroup(first.id()?.clone())))
        })
    }

    /// The first target after that of every place on the page.
    pub fn next_target(&self) -> UiTargetId {
        let last = self.places().iter().map(|(target, _)| target.0).max();
        UiTargetId(last.map_or(UiTargetRange::Page.first(), |last| last + 1))
    }

    /// The page's drawings of steps: its own, then its sections'.
    fn grids(&self) -> impl Iterator<Item = &UiDrawing> {
        self.grid.iter().chain(self.sections.iter().map(|section| &section.grid))
    }

    /// The steps a pattern's drawing has on screen, from the first to before the last, as the first of its grids where
    /// the play head can stand says; none on a page with no drawing of steps.
    pub fn steps_on_screen(&self) -> Option<Range<usize>> {
        let span = self.grids().find_map(|grid| grid.drawing.play_head)?;
        Some(span.first_step as usize..span.last_step as usize)
    }

    /// Every field of the page: those above the tabs, the types of the parts on their tiles, then the chosen tab's, group
    /// by group, column by column and line by line, then the table's, row by row.
    pub fn fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        self.fields_above_tabs().chain(self.type_fields()).chain(self.tab_fields())
    }

    /// Every field of the chosen tab: its columns', then its table's, row by row.
    pub fn tab_fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        self.column_fields().chain(self.table.iter().flat_map(UiFieldTable::cells))
    }

    /// The fields above the tabs, from the left.
    pub fn fields_above_tabs(&self) -> impl Iterator<Item = &UiFieldDescription> {
        self.above_tabs.iter().flat_map(|column| &column.fields)
    }

    /// Whether the page's buttons are at the end of the line above its tabs, as a page with such a line has them, rather
    /// than under the page.
    pub fn has_buttons_above(&self) -> bool {
        !self.above_tabs.is_empty()
    }

    /// Whether the cursor is on a field above the tabs.
    pub fn is_cursor_above_tabs(&self) -> bool {
        self.fields_above_tabs().any(|field| Some(field.target) == self.cursor)
    }

    /// Every field of the chosen tab's columns, group by group, column by column and line by line.
    pub fn column_fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        let columns = self.groups.iter().flat_map(|group| &group.columns);
        columns.flat_map(|column| &column.fields).flat_map(UiFieldDescription::on_line)
    }

    /// Every field of the tiles that show their tabs' settings while another tab is chosen.
    pub fn tile_fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        let settings = self.tabs.labels.iter().filter_map(|tab| tab.settings.as_ref());
        settings.flat_map(|shown| &shown.columns).flat_map(|column| &column.fields)
    }

    /// Show the name of each plugin that is loading, by the target of the Plugin field or the tile it loads for, as the
    /// field's value, at the end of the head of a tile that shows its settings, and in the middle of any other tile.
    pub fn show_loading(&mut self, loading: &[(UiTargetId, String)]) {
        let name_at = |target: UiTargetId| {
            loading.iter().find(|(each, _)| *each == target).map(|(_, name)| name.clone())
        };
        for field in self.fields_mut() {
            if let Some(name) = name_at(field.target) {
                field.value_text = name;
            }
        }
        for tab in &mut self.tabs.labels {
            match (&mut tab.tile, name_at(tab.target)) {
                (Some(tile), Some(name)) if tile.has_settings => tile.detail = name,
                (Some(tile), Some(name)) => tile.name = Some(name),
                (None, _) | (_, None) => {}
            }
        }
    }

    /// Give each button among the fields of the chosen tab's columns and of the tiles that show their settings its
    /// availability where it is.
    pub fn mark_field_buttons(
        &mut self,
        availability: impl Fn(&UiFieldDescription) -> Availability,
    ) {
        for field in self.fields_mut() {
            let shown = availability(field);
            if let UiFieldControl::Button { button } = &mut field.control {
                button.availability = shown;
            }
        }
    }

    /// Every field above the tabs, of the chosen tab's columns and of the tiles that show their settings, to be marked.
    fn fields_mut(&mut self) -> impl Iterator<Item = &mut UiFieldDescription> {
        let columns = self.groups.iter_mut().flat_map(|group| &mut group.columns);
        let settings = self.tabs.labels.iter_mut().filter_map(|tab| tab.settings.as_mut());
        let tiles = settings.flat_map(|shown| &mut shown.columns);
        let every_column = self.above_tabs.iter_mut().chain(columns).chain(tiles);
        every_column.flat_map(|column| &mut column.fields)
    }

    /// Every button at the foot of a tab's settings, the chosen tab's and those the tiles show.
    pub fn placed_buttons(&self) -> impl Iterator<Item = &UiPlacedButton> {
        let settings = self.tabs.labels.iter().filter_map(|tab| tab.settings.as_ref());
        self.tab_buttons.iter().chain(settings.flat_map(|shown| &shown.buttons))
    }

    /// Each button at the foot of a tab's settings given its availability where the person is.
    pub fn mark_availability(&mut self, availability: impl Fn(Command) -> Availability) {
        let settings = self.tabs.labels.iter_mut().filter_map(|tab| tab.settings.as_mut());
        let tiles = settings.flat_map(|shown| &mut shown.buttons);
        for placed in self.tab_buttons.iter_mut().chain(tiles) {
            placed.button.availability = availability(placed.button.action);
        }
    }

    /// The tab's list, standing first in its column group, such as a clip's patterns; none on a tab of no list.
    pub fn list(&self) -> Option<&UiListDescription> {
        self.groups.iter().find_map(|group| group.list.as_ref())
    }

    /// Whether the page's list ends in a row that adds an item to it now.
    pub fn has_adding_row(&self) -> bool {
        self.list().into_iter().flat_map(|list| &list.rows).any(UiListRow::adds_item)
    }

    /// The field of an identity.
    pub fn field(&self, id: &FieldId) -> Option<&UiFieldDescription> {
        self.fields().find(|field| field.id() == Some(id))
    }

    /// The tab shown.
    pub fn chosen_tab(&self) -> Option<&UiTabLabel> {
        self.tabs.labels.iter().find(|tab| tab.is_chosen)
    }
}

impl UiColumnDescription {
    /// The line of the column a row of its fields is on: past the blank lines above, past the column's heading, past
    /// the fields before it, each with every line it takes, and past the lines over the field.
    pub fn line_of(&self, row: usize) -> u32 {
        let before: u32 = self.fields.iter().take(row).map(UiFieldDescription::lines).sum();
        let above = self.fields.get(row).map_or(0, UiFieldDescription::lines_above);
        self.blank_lines_above + before + u32::from(self.heading.is_some()) + above
    }

    /// The field whose row is on a line of the column; none on a line of no field.
    fn field_on(&self, line: u32) -> Option<&UiFieldDescription> {
        let row = (0..self.fields.len()).find(|row| self.line_of(*row) == line)?;
        self.fields.get(row)
    }

    /// The lines the column takes: its blank lines above, its heading, its fields, each with the line under it, and its
    /// info text.
    pub fn lines(&self) -> u32 {
        let fields: u32 = self.fields.iter().map(UiFieldDescription::lines).sum();
        let around = u32::from(self.heading.is_some()) + u32::from(self.info.is_some());
        self.blank_lines_above + around + fields
    }
}

/// A row of tabs as the page draws it: its labels; none of a page or a dialog of one tab, where there is no other to
/// choose, but where that tab is a tile, which shows its settings.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTabRow {
    pub labels: Vec<UiTabLabel>,
}

impl UiTabRow {
    pub fn new(tabs: Vec<UiTabLabel>) -> UiTabRow {
        let is_shown = tabs.len() > 1 || tabs.iter().any(|tab| tab.tile.is_some());
        UiTabRow { labels: if is_shown { tabs } else { Vec::new() } }
    }
}

/// A tab: its icon, as its name declares it, its title, whether it is the one shown, whether it begins a group of tabs,
/// for a tab that switches something on, such as a generator's, whether it is on, and the tile it is chosen on, where
/// its page shows its tabs as tiles, with the field of its part's type, where that is chosen on the tile. A page's tab
/// has its name too, never shown, by which the cursor and the trail find it, and the field on it that a click on its
/// switch flips.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTabLabel {
    pub target: UiTargetId,
    pub icon: Option<Icon>,
    pub title: String,
    pub is_chosen: bool,
    pub is_group_start: bool,
    pub is_on: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tile: Option<TabTile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub type_field: Option<UiFieldDescription>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub settings: Option<UiTileSettings>,
    #[serde(skip)]
    pub name: Option<TabName>,
    #[serde(skip)]
    pub flips: Option<FieldId>,
}

/// What a tile that shows its tab's settings shows while another tab is chosen: the tab's columns and the buttons at
/// their foot, which no key reaches there, a click on the tile choosing its tab.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTileSettings {
    pub columns: Vec<UiColumnDescription>,
    pub buttons: Vec<UiPlacedButton>,
}

/// A button at the foot of a tab's settings, a place of the page by its target, as a plugin's Open.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPlacedButton {
    pub target: UiTargetId,
    pub button: UiBarButton,
}

/// The top line of the panel under a page's tiles: the name of the part shown; what the part is, such as a filter's type;
/// the names of the part's tabs, where it has several, as the Guitar's oscillators, each name the same place as the
/// page's tab that it is; and its groups of settings, the way to those that the panel has no room for.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPartPanel {
    pub title: String,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tabs: Option<UiTabRow>,
    pub groups: Vec<UiPanelGroup>,
}

/// A group of a panel's settings: its name, a place that a click is on, and its first field, which that click moves the
/// cursor to.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPanelGroup {
    pub name: String,
    pub target: UiTargetId,
    pub first: UiTargetId,
}

/// The rows of the longest of the tabs with the same buttons under them, and whether any of those tabs has remarks,
/// whose room at the page's foot is then left on each, so that the buttons are in one place from tab to tab.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTabBoxMeasure {
    pub rows: u32,
    pub has_remarks: bool,
}

/// Columns side by side, in the style of their group, the first of them a list where the group has one, such as a
/// clip's patterns before its ORDER and PLAYING.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiColumnGroupDescription {
    pub list: Option<UiListDescription>,
    pub columns: Vec<UiColumnDescription>,
    pub style: UiGroupStyle,
}

/// How a group's columns stand: as a settings page's, each field's label and value in tracks of their own; or as the
/// text UI's header over a pattern's drawing, each field its label and value in the drawing's type, the columns lining
/// up its lines' words.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiGroupStyle {
    Columns,
    Header,
}

impl UiColumnGroupDescription {
    /// Columns side by side, as a settings page's.
    pub fn new(columns: Vec<UiColumnDescription>) -> UiColumnGroupDescription {
        UiColumnGroupDescription { list: None, columns, style: UiGroupStyle::Columns }
    }

    /// Every target of the group with the place it is: the rows of its list, then its fields column by column.
    fn places(&self) -> Vec<(UiTargetId, Focus)> {
        let mut places = self.list.as_ref().map(UiListDescription::places).unwrap_or_default();
        let fields = self.columns.iter().flat_map(|column| &column.fields);
        let on_lines = fields.flat_map(UiFieldDescription::on_line);
        places.extend(on_lines.filter_map(UiFieldDescription::place));
        places
    }

    /// The lines of a header's fields, top to bottom: the field each column has on each line.
    pub fn header_lines(&self) -> Vec<Vec<UiFieldDescription>> {
        let tallest = self.columns.iter().map(UiColumnDescription::lines).max().unwrap_or(0);
        let line = |line: u32| {
            self.columns.iter().filter_map(|column| column.field_on(line).cloned()).collect()
        };
        (0..tallest).map(line).collect()
    }
}

/// The headings of what a list of a tab's items shows beside their names, over the gauge and over the text after it.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiDetailHeadings {
    pub gauge: String,
    pub text: String,
}

/// A column of fields under its heading, none over the box at the top of a tab and over a pattern's drawing, with its
/// measure; the tab's info text under its fields, where the tab has one, which may be all there is in the box at its top;
/// blank lines at its top, so that a field over a pattern's drawing is on its own line; and the box it is in, where it is
/// in one.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiColumnDescription {
    pub heading: Option<String>,
    /// The headings beside its own, where it lists a tab's items with a gauge and a text each.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub detail_headings: Option<UiDetailHeadings>,
    pub measure: UiColumnMeasure,
    pub fields: Vec<UiFieldDescription>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub info: Option<UiInfoText>,
    pub blank_lines_above: u32,
    pub frame: UiColumnFrame,
}

/// The sentence that tells a person what a tab is for, and how many boxes side by side the box it is in is as wide as,
/// whose outlines are in that width too.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiInfoText {
    pub text: String,
    pub spanned_boxes: u32,
}

/// A column's widths in character cells: its longest label, and its widest possible value with its source and the marks
/// after it; in a header, its widest label, and the rest of its widest field, whose value starts right after its label.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiColumnMeasure {
    pub label_cells: u32,
    pub value_cells: u32,
    /// The room that the texts beside its gauges take.
    pub gauge_text: UiGaugeTextCells,
    /// The widths of its lines of two fields, where it has such lines.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pair: Option<UiPairMeasure>,
}

/// The widths in character cells of the widest number and of the widest unit that any gauge of a column or a table can
/// show beside it, none where there is no gauge.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiGaugeTextCells {
    pub number: u32,
    pub unit: u32,
}

impl UiGaugeTextCells {
    /// The wider of two numbers and of two units.
    pub fn max(self, other: UiGaugeTextCells) -> UiGaugeTextCells {
        UiGaugeTextCells { number: self.number.max(other.number), unit: self.unit.max(other.unit) }
    }
}

/// The widths in character cells of the two values of a line of two fields, each with no source.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPairMeasure {
    pub first_cells: u32,
    pub second_cells: u32,
}

/// One field: its label, its value as text, how it is changed, where a value from above comes from, whether it is
/// locked, and what the field is and changes, which the window reads and the glass never does.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiFieldDescription {
    pub target: UiTargetId,
    pub label: String,
    pub value_text: String,
    pub control: UiFieldControl,
    pub source_text: Option<String>,
    pub is_locked: bool,
    /// The heading over the field, with a blank line above it, where the field is the first of a group of its column's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub heading_above: Option<String>,
    /// The line directly under the field, where its setting declares one.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub remark: Option<String>,
    /// The second place of a line of two fields; its source is the line's, the first field's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub second: Option<UiSecondPlace>,
    #[serde(skip)]
    pub subject: Option<UiFieldSubject>,
}

/// The second place of a line of two fields: its field, None where the first field's value leaves nothing to choose
/// there; and the cells of the widest value of the first, which its column measures.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSecondPlace {
    pub field: Option<Box<UiFieldDescription>>,
    #[serde(skip)]
    pub first_cells: u32,
}

impl UiFieldDescription {
    /// The field and the second of its line, where one stands there.
    pub fn on_line(&self) -> impl Iterator<Item = &UiFieldDescription> {
        let second = self.second.as_ref().and_then(|place| place.field.as_deref());
        std::iter::once(self).chain(second)
    }

    /// The lines the field takes: those over it, its own and the one under it, where it has one.
    pub fn lines(&self) -> u32 {
        self.lines_above() + 1 + u32::from(self.remark.is_some())
    }

    /// The lines over the field: those of its heading, where it has one.
    fn lines_above(&self) -> u32 {
        self.heading_above.as_ref().map_or(0, |_| HEADING_ABOVE_LINES)
    }

    /// A field that only shows its text, changing nothing, by its identity.
    pub fn fixed(
        target: UiTargetId,
        id: FieldId,
        label: String,
        value_text: String,
    ) -> UiFieldDescription {
        let subject = UiFieldSubject::of(id);
        UiFieldDescription::edited(target, label, UiFieldControl::Fixed, subject)
            .with_value(value_text)
    }

    /// A field changed by its control, of a subject, its value shown empty.
    pub fn edited(
        target: UiTargetId,
        label: String,
        control: UiFieldControl,
        subject: UiFieldSubject,
    ) -> UiFieldDescription {
        let shown = UiFieldDescription::shown_only(target, label, control);
        UiFieldDescription { subject: Some(subject), ..shown }
    }

    /// A field that no cursor goes to, since nothing is done with it, its value shown empty.
    pub fn shown_only(
        target: UiTargetId,
        label: String,
        control: UiFieldControl,
    ) -> UiFieldDescription {
        UiFieldDescription {
            target,
            label,
            value_text: String::new(),
            control,
            source_text: None,
            is_locked: false,
            remark: None,
            heading_above: None,
            second: None,
            subject: None,
        }
    }

    /// What the field is, by which the cursor finds it; none on a field that no cursor goes to, or read back from its
    /// text.
    pub fn id(&self) -> Option<&FieldId> {
        self.subject.as_ref().map(|subject| &subject.id)
    }

    /// The field's target with the place it is; none on a field that no cursor goes to.
    pub(crate) fn place(&self) -> Option<(UiTargetId, Focus)> {
        Some((self.target, Focus::Field(self.id()?.clone())))
    }

    /// The field, showing a value.
    pub fn with_value(self, value_text: String) -> UiFieldDescription {
        UiFieldDescription { value_text, ..self }
    }
}

/// How a field is changed, one variant a kind of control.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum UiFieldControl {
    /// Its lit segments, from the first of them to the one after the last, none where the two are one; the segment its
    /// mark at zero is drawn before, none where its range does not run either side of zero; its number and the unit after
    /// it, empty where it has none; and the cells of the widest of both it can show, which its column measures.
    Gauge {
        lit_from: u32,
        lit_to: u32,
        zero_at: Option<u32>,
        number: String,
        unit: String,
        #[serde(skip)]
        widest: UiGaugeTextCells,
    },
    Stepped,
    /// One of a list, chosen in its picker; its choices none where they could not be read, never sent, as the picker
    /// sends its own as it opens.
    Choice {
        #[serde(skip)]
        choices: Option<FieldPicker>,
    },
    Toggle {
        is_on: bool,
    },
    Typed,
    Prompted,
    /// ENTER opens a page of the field's own.
    OwnEditor,
    MultiPicker,
    Fixed,
    /// The level of the sound that comes in on one of an instrument's audio inputs, from 0, as the lights report it.
    Level {
        input: u32,
    },
    /// A button among a column's fields, drawn as every button of a bar is; ENTER or a press runs its command.
    Button {
        button: UiBarButton,
    },
    /// Text of several lines, shown whole in an area of the glass's characters of its own size and typed in one.
    TextArea(TextArea),
}

impl UiFieldControl {
    /// Whether a click on the field drops down a list of its choices.
    pub fn is_list(&self) -> bool {
        matches!(self, UiFieldControl::Choice { .. } | UiFieldControl::MultiPicker)
    }

    /// Whether a click on the field gives it any of its values: a list, a gauge or a switch.
    pub fn is_adjusted_by_click(&self) -> bool {
        let is_moved = matches!(self, UiFieldControl::Gauge { .. } | UiFieldControl::Toggle { .. });
        is_moved || self.is_list()
    }
}

/// What a field of a page drawn from the open set is, by its identity, and for a field of a setting or of one name's
/// switch of a row of names the rows it reads and changes the setting through.
#[derive(Clone, Debug)]
pub struct UiFieldSubject {
    pub id: FieldId,
    pub rows: Option<SharedRows>,
}

impl UiFieldSubject {
    /// A field of a setting of rows.
    pub fn setting(rows: &SharedRows, setting: SettingId) -> UiFieldSubject {
        let id = FieldId::Setting { rows: rows.address(), setting };
        UiFieldSubject { id, rows: Some(rows.clone()) }
    }

    /// A field changing nothing through rows, by its identity.
    pub fn of(id: FieldId) -> UiFieldSubject {
        UiFieldSubject { id, rows: None }
    }

    /// The rows it reads and the setting it changes, where it changes one.
    pub fn row(&self) -> Option<(&SharedRows, SettingId)> {
        match &self.id {
            FieldId::Setting { setting, .. } | FieldId::Switch { setting, .. } => {
                Some((self.rows.as_ref()?, *setting))
            }
            _ => None,
        }
    }
}

/// Two fields are the same where they are the same field; the rows are reached through its identity's address.
impl PartialEq for UiFieldSubject {
    fn eq(&self, other: &UiFieldSubject) -> bool {
        self.id == other.id
    }
}

/// A table of fields, as the Mod Matrix's lanes: each column's heading over it, as wide in character cells as its widest
/// value; its labels' width; the room that the texts beside its gauges take; and its rows.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiFieldTable {
    pub columns: Vec<UiListHeading>,
    pub label_cells: u32,
    pub gauge_text: UiGaugeTextCells,
    pub rows: Vec<UiFieldTableRow>,
}

/// A row of a table of fields: its label, a field under each column it has one in, what the row does, said under the
/// table while the cursor is on it, and whether it does nothing, as a slot of the Mod Matrix with no route.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiFieldTableRow {
    pub label: String,
    pub cells: Vec<Option<UiFieldDescription>>,
    pub remark: Option<String>,
    pub is_idle: bool,
}

impl UiFieldTable {
    /// Whether one of its fields is of an identity.
    pub fn has(&self, id: &FieldId) -> bool {
        self.cells().any(|field| field.id() == Some(id))
    }

    /// Each field of the table, row by row.
    pub fn cells(&self) -> impl Iterator<Item = &UiFieldDescription> {
        self.rows.iter().flat_map(|row| row.cells.iter().flatten())
    }
}

/// The box a column is in: none; none, its rows the names of a tab's items, so that the column after it, the chosen
/// item's, is never shown without it; or one of its own, as a field's above the tabs.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiColumnFrame {
    Unboxed,
    Items,
    Boxed,
}
