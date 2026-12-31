// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The details look: any object's tabs of column groups of columns of fields.

use std::ops::Range;

use llamatron_core::editing::control::TextArea;
use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_drawing::ramp_graph::RampPicture;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::bars::{Bar, PAGE_BUTTONS};
use llamatron_model::commands::command::Command;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::pages::artwork::PageArtwork;
use llamatron_model::pages::own_editors::EditedSetting;
use llamatron_model::pages::page_tab::TabTile;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_session::navigation::focus::{FieldId, Focus};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::{UiBarButton, UiButtonFace};
use crate::description::drawing::UiDrawing;
use crate::description::list::UiListHeading;
use crate::description::pattern_row::UiPatternRow;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The lines a heading over a field takes: a blank one, and its own.
pub(crate) const HEADING_ABOVE_LINES: u32 = 2;

/// One object's page: its header; the fields above its tabs, each in a box of its own; its tabs, with the buttons at their right;
/// the row of a clip's patterns; the top line of the panel under the tabs, where they are tiles; and what the chosen tab
/// contains: a drawing over the rest, such as a dialog's remarks above its fields; its column groups stacked top to
/// bottom; a drawing in character cells, and the buttons under it that open the boxes of a pattern's settings step by
/// step; and the page's own buttons under its tab box, such as the song page's Save, with the one the keys' cursor is on
/// while the keys are on them; the chosen tab's remarks at the page's foot; and the picture printed under the glass with
/// the page's kind in words, where the page has one.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiDetailsDescription {
    pub opening: Option<UiDrawing>,
    pub grid: Option<UiDrawing>,
    pub box_buttons: Vec<UiBoxButton>,
    /// A line of fields at the top of the page, a column each.
    pub header: Vec<UiColumnDescription>,
    pub above_tabs: Vec<UiColumnDescription>,
    pub tabs: UiTabRow,
    pub tab_row_buttons: Vec<UiPlacedButton>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pattern_row: Option<UiPatternRow>,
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
    pub artwork: Option<PageArtwork>,
}

/// A button under a pattern's notes that opens or closes the box of some of its settings step by step: the settings, its
/// icon and its label, and whether their box is open.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiBoxButton {
    pub target: UiTargetId,
    #[serde(skip)]
    pub section: Option<RowSection>,
    pub icon: Option<Icon>,
    pub label: String,
    pub is_open: bool,
}

/// A page with nothing on it, its buttons every page's.
impl Default for UiDetailsDescription {
    fn default() -> UiDetailsDescription {
        UiDetailsDescription {
            opening: None,
            grid: None,
            box_buttons: Vec::new(),
            header: Vec::new(),
            above_tabs: Vec::new(),
            tabs: UiTabRow::new(Vec::new()),
            tab_row_buttons: Vec::new(),
            pattern_row: None,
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
            artwork: None,
        }
    }
}

impl UiDetailsDescription {
    /// Every target with the place it is, top to bottom: the header; the fields above the tabs; the tabs and the buttons at their
    /// right; the row of a clip's patterns; the types of the parts on their tiles; the drawing over the rest, where it has
    /// the cursor; group by group, the group's fields column by column; the buttons at the foot of the tab's settings;
    /// the table's fields; then the drawing under them that has its own cursor, and last the buttons under it.
    pub fn places(&self) -> Vec<(UiTargetId, Focus)> {
        let grid_place = |grid: &UiDrawing| Some((grid.target?, Focus::GridCell));
        let over_tabs = self.header_fields().chain(self.fields_above_tabs());
        let mut places: Vec<_> = over_tabs.filter_map(UiFieldDescription::place).collect();
        places.extend(
            self.tabs.labels.iter().filter_map(|tab| Some((tab.target, Focus::Tab(tab.name?)))),
        );
        places.extend(self.tab_row_buttons.iter().map(UiPlacedButton::place));
        places.extend(self.pattern_row.iter().flat_map(UiPatternRow::places));
        places.extend(self.type_fields().filter_map(UiFieldDescription::place));
        places.extend(self.opening.iter().filter_map(grid_place));
        places.extend(self.group_places());
        places.extend(self.groups.iter().flat_map(UiColumnGroupDescription::places));
        places.extend(self.tab_buttons.iter().map(UiPlacedButton::place));
        let cells = self.table.iter().flat_map(UiFieldTable::cells);
        places.extend(cells.filter_map(UiFieldDescription::place));
        places.extend(self.grid.iter().filter_map(grid_place));
        let button =
            |button: &UiBoxButton| Some((button.target, Focus::BoxButton(button.section?)));
        places.extend(self.box_buttons.iter().filter_map(button));
        places
    }

    /// Whether the cursor goes on the drawing over the fields, as on a chord's lists.
    pub fn has_cursor_above_fields(&self) -> bool {
        self.opening.as_ref().is_some_and(|opening| opening.target.is_some())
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

    /// The steps a pattern's drawing has on screen, from the first to before the last; none on a page with no drawing of
    /// steps.
    pub fn steps_on_screen(&self) -> Option<Range<usize>> {
        let span = self.grid.as_ref()?.drawing.play_head?;
        Some(span.first_step as usize..span.last_step as usize)
    }

    /// Every field of the page: the header's, those above the tabs, the counts of a clip's patterns, the types of the
    /// parts on their tiles, then the chosen tab's, group by group, column by column and line by line, then the table's,
    /// row by row.
    pub fn fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        let counts = self.pattern_row.iter().flat_map(UiPatternRow::counts);
        let over_tabs = self.header_fields().chain(self.fields_above_tabs());
        over_tabs.chain(counts).chain(self.type_fields()).chain(self.tab_fields())
    }

    /// The fields of the header, from the left.
    pub fn header_fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        self.header.iter().flat_map(|column| &column.fields)
    }

    /// Every field of the chosen tab: its columns', then its table's, row by row.
    pub fn tab_fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        self.column_fields().chain(self.table.iter().flat_map(UiFieldTable::cells))
    }

    /// The fields above the tabs, from the left.
    pub fn fields_above_tabs(&self) -> impl Iterator<Item = &UiFieldDescription> {
        self.above_tabs.iter().flat_map(|column| &column.fields)
    }

    /// Whether the buttons that open windows are at the end of the line of fields above the tabs, as a page with such a
    /// line has them, rather than at the right of the tabs.
    pub fn has_buttons_above(&self) -> bool {
        !self.above_tabs.is_empty()
    }

    /// The buttons that open windows, from the left: a row for each group above the tabs, else the one row that the tabs
    /// are in.
    pub fn button_rows(&self) -> Vec<Vec<Focus>> {
        let mut rows: Vec<Vec<Focus>> = Vec::new();
        for placed in &self.tab_row_buttons {
            let (_, place) = placed.place();
            let starts_row = placed.button.starts_group && self.has_buttons_above();
            match rows.last_mut().filter(|_| !starts_row) {
                Some(row) => row.push(place),
                None => rows.push(vec![place]),
            }
        }
        rows
    }

    /// Every field of the chosen tab's columns, group by group, column by column and line by line.
    pub fn column_fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        let columns = self.groups.iter().flat_map(|group| &group.columns);
        columns.flat_map(UiColumnDescription::every_field)
    }

    /// Every field of the tiles that show their tabs' settings while another tab is chosen.
    pub fn tile_fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        let settings = self.tabs.labels.iter().filter_map(|tab| tab.settings.as_ref());
        settings.flat_map(|shown| &shown.columns).flat_map(UiColumnDescription::every_field)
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

    /// Every field of the header, above the tabs, of the chosen tab's columns and of the tiles that show their settings, to
    /// be marked.
    pub(crate) fn fields_mut(&mut self) -> impl Iterator<Item = &mut UiFieldDescription> {
        let columns = self.groups.iter_mut().flat_map(|group| &mut group.columns);
        let settings = self.tabs.labels.iter_mut().filter_map(|tab| tab.settings.as_mut());
        let tiles = settings.flat_map(|shown| &mut shown.columns);
        let over_tabs = self.header.iter_mut().chain(&mut self.above_tabs);
        let every_column = over_tabs.chain(columns).chain(tiles);
        every_column.flat_map(|column| column.switch.iter_mut().chain(&mut column.fields))
    }

    /// Every button that is a place of the page: at the right of the tabs, in the row of a clip's patterns, and at the
    /// foot of a tab's settings, the chosen tab's and those the tiles show.
    pub fn placed_buttons(&self) -> impl Iterator<Item = &UiPlacedButton> {
        let settings = self.tabs.labels.iter().filter_map(|tab| tab.settings.as_ref());
        let of_patterns = self.pattern_row.iter().flat_map(|row| &row.buttons);
        let of_tabs = settings.flat_map(|shown| &shown.buttons);
        self.tab_row_buttons.iter().chain(of_patterns).chain(&self.tab_buttons).chain(of_tabs)
    }

    /// Each button that is a place of the page given its availability where the person is.
    pub fn mark_availability(&mut self, availability: impl Fn(Command) -> Availability) {
        let settings = self.tabs.labels.iter_mut().filter_map(|tab| tab.settings.as_mut());
        let of_tabs = settings.flat_map(|shown| &mut shown.buttons);
        let of_patterns = self.pattern_row.iter_mut().flat_map(|row| &mut row.buttons);
        let of_page = self.tab_row_buttons.iter_mut().chain(&mut self.tab_buttons);
        for placed in of_page.chain(of_patterns).chain(of_tabs) {
            placed.button.availability = availability(placed.button.action);
        }
    }

    /// Give each button at the right of the tabs that shows a global setting the face it has now.
    pub fn show_faces(&mut self, faces: &[(Command, UiButtonFace)]) {
        for placed in &mut self.tab_row_buttons {
            let face = faces.iter().find(|(command, _)| *command == placed.button.action);
            placed.button.face = face.map(|(_, face)| Box::new(face.clone()));
        }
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
    /// Every field of the column, the switch in its heading first.
    pub fn every_field(&self) -> impl Iterator<Item = &UiFieldDescription> {
        self.switch.iter().chain(&self.fields)
    }

    /// The line of the column a row of its fields is on: past the column's heading, past the fields before it, each with
    /// every line it takes, and past the lines over the field.
    pub fn line_of(&self, row: usize) -> u32 {
        let before: u32 = self.fields.iter().take(row).map(UiFieldDescription::lines).sum();
        let above = self.fields.get(row).map_or(0, UiFieldDescription::lines_above);
        before + u32::from(self.heading.is_some()) + above
    }

    /// The lines the column takes: its heading, its fields, each with the line under it, and its blank lines.
    pub fn lines(&self) -> u32 {
        let fields: u32 = self.fields.iter().map(UiFieldDescription::lines).sum();
        u32::from(self.heading.is_some()) + fields + self.blank_lines
    }
}

/// The tabs as the page draws them, across the top of what they show; none of a page or a dialog of one tab, where there
/// is no other to choose, but where that tab is a tile, which shows its settings.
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
/// and the tile it is chosen on, where its page shows its tabs as tiles, with the field of its part's type, where that is
/// chosen on the tile. A page's tab has its name too, never shown, by which the cursor and the trail find it.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTabLabel {
    pub target: UiTargetId,
    pub icon: Option<Icon>,
    pub title: String,
    pub is_chosen: bool,
    pub is_group_start: bool,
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
}

/// What a tile that shows its tab's settings shows while another tab is chosen: the tab's columns and the buttons at
/// their foot, which no key reaches there, a click on the tile choosing its tab.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTileSettings {
    pub columns: Vec<UiColumnDescription>,
    pub buttons: Vec<UiPlacedButton>,
}

/// A button that is a place of the page by its target, as a plugin's Open.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPlacedButton {
    pub target: UiTargetId,
    pub button: UiBarButton,
}

impl UiPlacedButton {
    pub(crate) fn place(&self) -> (UiTargetId, Focus) {
        (self.target, Focus::Button(self.button.action))
    }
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

/// Columns side by side, in the style of their group.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiColumnGroupDescription {
    pub columns: Vec<UiColumnDescription>,
    pub style: UiGroupStyle,
}

/// How a group's columns are placed: as boxes of settings or a panel's columns; or as a line of fields side by side, over
/// a pattern's drawing. A field looks the same in the panel and in the line.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiGroupStyle {
    Columns,
    Header,
}

impl UiColumnGroupDescription {
    /// Columns side by side, as a settings page's.
    pub fn new(columns: Vec<UiColumnDescription>) -> UiColumnGroupDescription {
        UiColumnGroupDescription { columns, style: UiGroupStyle::Columns }
    }

    /// Every target of the group with the place it is, column by column.
    fn places(&self) -> impl Iterator<Item = (UiTargetId, Focus)> + '_ {
        let fields = self.columns.iter().flat_map(UiColumnDescription::every_field);
        fields.filter_map(UiFieldDescription::place)
    }

    /// The fields of its columns, from the left.
    pub fn fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        self.columns.iter().flat_map(|column| &column.fields)
    }
}

/// The box at the top of a tab and the columns over a pattern's drawing have no heading. The switch is in the heading,
/// labeled with its text, and is on where the graph is not gray. The blank lines under the fields are for those that
/// another choice shows; a column of blank lines alone is an empty place.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiColumnDescription {
    pub heading: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub switch: Option<UiFieldDescription>,
    pub measure: UiColumnMeasure,
    pub fields: Vec<UiFieldDescription>,
    pub blank_lines: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub graph: Option<RampPicture>,
    pub frame: UiColumnFrame,
}

/// A column's widths in character cells: its longest label, and its widest possible value with its source and the marks
/// after it.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiColumnMeasure {
    pub label_cells: u32,
    pub value_cells: u32,
    /// The room that the texts beside its gauges take.
    pub gauge_text: UiGaugeTextCells,
}

impl UiColumnMeasure {
    /// The wider of two labels, of two values and of two texts beside a gauge.
    pub fn max(self, other: UiColumnMeasure) -> UiColumnMeasure {
        UiColumnMeasure {
            label_cells: self.label_cells.max(other.label_cells),
            value_cells: self.value_cells.max(other.value_cells),
            gauge_text: self.gauge_text.max(other.gauge_text),
        }
    }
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
    /// Whether the settings beside the field leave it without effect. It is then gray, and no cursor goes to it.
    pub has_no_effect: bool,
    /// The heading over the field, with a blank line above it, where the field is the first of a group of its column's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub heading_above: Option<String>,
    /// The line directly under the field, where its setting declares one.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub remark: Option<String>,
    #[serde(skip)]
    pub subject: Option<UiFieldSubject>,
}

impl UiFieldDescription {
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
            has_no_effect: false,
            remark: None,
            heading_above: None,
            subject: None,
        }
    }

    /// The row of steps that the field is; None for any other field.
    pub fn steps(&self) -> Option<&UiDrawing> {
        match &self.control {
            UiFieldControl::Steps { steps } => Some(steps),
            _ => None,
        }
    }

    /// What the field is, by which the cursor finds it; none on a field that no cursor goes to, or read back from its
    /// text.
    pub fn id(&self) -> Option<&FieldId> {
        self.subject.as_ref().map(|subject| &subject.id)
    }

    /// The field's target with the place it is; none on a field that no cursor goes to.
    pub(crate) fn place(&self) -> Option<(UiTargetId, Focus)> {
        let id = self.id().filter(|_| !self.has_no_effect)?;
        Some((self.target, Focus::Field(id.clone())))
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
    /// it, empty where it has none; and, which its column measures, the cells of the widest of both it can show and those
    /// of where its value comes from where a level above gives it, none where none can.
    Gauge {
        lit_from: u32,
        lit_to: u32,
        zero_at: Option<u32>,
        number: String,
        unit: String,
        #[serde(skip)]
        widest: UiGaugeTextCells,
        #[serde(skip)]
        source_cells: u32,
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
    /// A row of steps drawn across the box, with the cursor on one of them and no label.
    Steps {
        steps: UiDrawing,
    },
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

    /// The setting that the field changes, where it is edited as a row of steps.
    pub fn edited_setting(&self) -> Option<EditedSetting> {
        let (rows, setting) = self.row()?;
        Some(EditedSetting { rows: rows.clone(), setting })
            .filter(|edited| edited.editor().is_some())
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

/// The box a column is in: none, or one of its own, as a field's above the tabs.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiColumnFrame {
    Unboxed,
    Boxed,
}
