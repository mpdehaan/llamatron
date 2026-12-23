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
use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::Target;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::pages::artwork::PageArtwork;
use llamatron_model::pages::page::{Page, PageGroup};
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::text::window::MSG_WINDOW_MORE_TABS;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::UiBarButton;
use crate::description::drawing::UiDrawing;
use crate::description::list::{UiListDescription, UiListHeading};
use crate::window::targets::UiTargetId;

/// The lines a heading over a field takes: a blank one, and its own.
pub(crate) const HEADING_ABOVE_LINES: u32 = 2;

/// One object's page: its group, whose color the top bar's stripe and the path's circle show; its tabs; and what the chosen tab
/// holds: a drawing over the rest, such as a dialog's remarks above its fields; its column groups stacked top to bottom, the first of a tab's columns a list where it has one, such as a clip's patterns; a drawing in character cells, or sections that open and close, as the draws', and the rule closing their box under the last; on a page with more than one view, the switch between them; and
/// the page's own buttons under its tab box, such as the song page's Save, with
/// the one the keys' cursor is on while the keys are on them; the marks at
/// a pattern editor's upper right, each a button showing a setting of the set by its face; and the picture printed
/// under the glass with the page's kind in words, where the page has one.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiDetailsDescription {
    pub color: PageGroup,
    pub opening: Option<UiDrawing>,
    pub grid: Option<UiDrawing>,
    pub sections: Vec<UiPageSection>,
    pub closing: Option<UiDrawing>,
    pub tabs: UiTabRow,
    pub tab_box: UiTabBoxMeasure,
    pub groups: Vec<UiColumnGroupDescription>,
    pub cursor: Option<UiTargetId>,
    pub buttons: Vec<UiBarButton>,
    pub button_cursor: Option<Command>,
    pub table: Option<UiFieldTable>,
    pub marks: Vec<UiBarButton>,
    pub artwork: Option<PageArtwork>,
}

/// A section of a page that opens and closes, as a pattern's steps' do: its title, its heading's line as the terminal
/// draws it, the box's sides at either end, whether it is open, and its lines as the terminal draws them while it is
/// open.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPageSection {
    pub target: UiTargetId,
    #[serde(skip)]
    pub section: Option<RowSection>,
    pub title: String,
    pub line: String,
    pub is_open: bool,
    pub grid: UiDrawing,
}

impl UiDetailsDescription {
    /// A page of a group alone, everything under it empty.
    pub fn new(color: PageGroup) -> UiDetailsDescription {
        UiDetailsDescription {
            color,
            opening: None,
            grid: None,
            sections: Vec::new(),
            closing: None,
            tabs: UiTabRow::new(Vec::new()),
            tab_box: UiTabBoxMeasure { rows: 0 },
            groups: Vec::new(),
            cursor: None,
            buttons: Vec::new(),
            button_cursor: None,
            table: None,
            marks: Vec::new(),
            artwork: None,
        }
    }

    /// Every target with the place it stands for, top to bottom: the tabs; group by group, the rows of the group's
    /// list, then its fields column by column; the table's fields; then the sections, and last the drawing that holds
    /// its own cursor.
    pub fn places(&self) -> Vec<(UiTargetId, Focus)> {
        let mut places: Vec<(UiTargetId, Focus)> = self
            .tabs
            .labels
            .iter()
            .filter_map(|tab| Some((tab.target, Focus::Tab(tab.name?))))
            .collect();
        let field_place =
            |field: &UiFieldDescription| Some((field.target, Focus::Field(field.id()?.clone())));
        for group in &self.groups {
            places.extend(group.list.as_ref().map(UiListDescription::places).unwrap_or_default());
            let fields = group.columns.iter().flat_map(|column| &column.fields);
            places.extend(fields.flat_map(UiFieldDescription::on_line).filter_map(field_place));
        }
        places.extend(self.table.iter().flat_map(UiFieldTable::cells).filter_map(field_place));
        places.extend(
            self.sections
                .iter()
                .filter_map(|section| Some((section.target, Focus::Section(section.section?)))),
        );
        // Of the steps' drawings, one a section, the one marking a cursor cell has the cursor; a page's only drawing, as
        // the piano roll's, has it wherever it draws it, a note under the cursor drawn shaded rather than marked.
        let grids = self.grid.iter().chain(self.sections.iter().map(|section| &section.grid));
        let is_only = self.sections.is_empty();
        let drawn = grids.filter(|grid| is_only || grid.drawing.has_cursor());
        places.extend(drawn.filter_map(|grid| Some((grid.target?, Focus::GridCell))));
        places
    }

    /// The steps a pattern's drawing has on screen, from the first to before the last, as the first of its grids where
    /// the play head can stand says; none on a page with no drawing of steps.
    pub fn steps_on_screen(&self) -> Option<Range<usize>> {
        let grids = self.grid.iter().chain(self.sections.iter().map(|section| &section.grid));
        let span = grids.into_iter().find_map(|grid| grid.drawing.play_head)?;
        Some(span.first_step as usize..span.last_step as usize)
    }

    /// Every field of the chosen tab, group by group, column by column and line by line, then the table's, row by row.
    pub fn fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        self.column_fields().chain(self.table.iter().flat_map(UiFieldTable::cells))
    }

    /// Every field of the chosen tab's columns, group by group, column by column and line by line.
    pub fn column_fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        let columns = self.groups.iter().flat_map(|group| &group.columns);
        columns.flat_map(|column| &column.fields).flat_map(UiFieldDescription::on_line)
    }

    /// The tab's list, standing first in its column group, such as a clip's patterns; none on a tab of no list.
    pub fn list(&self) -> Option<&UiListDescription> {
        self.groups.iter().find_map(|group| group.list.as_ref())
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
    /// The line of the column a row of its fields stands on: past the blank lines above, past the heading where the row
    /// is under it, past the fields before it, each with every line it takes, and past the lines above the field.
    pub fn line_of(&self, row: usize) -> u32 {
        let before: u32 = self.fields.iter().take(row).map(UiFieldDescription::lines).sum();
        let above = self.fields.get(row).map_or(0, UiFieldDescription::lines_above);
        let row = u32::try_from(row).unwrap_or(u32::MAX);
        let is_under_heading = self.heading.is_some() && row >= self.fields_above_heading;
        self.blank_lines_above + before + u32::from(is_under_heading) + above
    }

    /// The lines under its fields that are longer than its values, which run on over the columns after it.
    pub fn lines_running_on(&self) -> Vec<u32> {
        let is_long = |field: &UiFieldDescription| {
            let cells = field.remark.as_deref().map_or(0, |remark| remark.chars().count());
            u32::try_from(cells).unwrap_or(u32::MAX) > self.measure.value_cells
        };
        let rows = self.fields.iter().enumerate().filter(|(_, field)| is_long(field));
        rows.map(|(row, _)| self.line_of(row) + 1).collect()
    }

    /// Leave some lines of the column blank, the first of them first.
    pub fn leave_blank(&mut self, lines: &[u32]) {
        for line in lines {
            self.lower_under(*line);
        }
    }

    /// Lower the field that is on a line of the column with the heading over it or the line under it, under that line.
    fn lower_under(&mut self, line: u32) {
        let first_line = |row: usize| self.line_of(row) - self.fields[row].heading_lines();
        let is_on_line = |row: &usize| {
            let last = self.line_of(*row) + u32::from(self.fields[*row].remark.is_some());
            (first_line(*row)..=last).contains(&line)
        };
        if let Some(row) = (0..self.fields.len()).find(is_on_line) {
            let lowered = line + 1 - first_line(row);
            self.fields[row].blank_lines_above += lowered;
        }
    }

    /// The lines the column takes: its blank lines above, its heading and its fields, each with the line under it.
    pub fn lines(&self) -> u32 {
        let fields: u32 = self.fields.iter().map(UiFieldDescription::lines).sum();
        self.blank_lines_above + u32::from(self.heading.is_some()) + fields
    }
}

/// The group of an object's page, as the model declares it, whose color is
/// painted only in the stripe of the top bar and the circle starting the path (3394).
pub fn page_color(object: &PageObject) -> PageGroup {
    Page::of(object).stripe().group
}

/// A row of tabs as the page draws it: its labels, and the word of the marks that show more of them past
/// either end.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTabRow {
    pub labels: Vec<UiTabLabel>,
    pub more: String,
}

impl UiTabRow {
    /// A row of these labels, marked More where more of them stand past an end.
    pub fn new(labels: Vec<UiTabLabel>) -> UiTabRow {
        UiTabRow { labels, more: MSG_WINDOW_MORE_TABS.to_string() }
    }
}

/// A tab: its icon, as its name declares it, its title, whether it is the one shown, whether it begins a group of tabs, and, for a
/// tab that switches something on, such as a generator's, whether it is on. A page's tab carries its name, never shown,
/// by which the cursor and the trail find it.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTabLabel {
    pub target: UiTargetId,
    pub icon: Option<Icon>,
    pub title: String,
    pub is_chosen: bool,
    pub is_group_start: bool,
    pub is_on: Option<bool>,
    #[serde(skip)]
    pub name: Option<TabName>,
}

/// The rows of the tallest tab, so that the tab box keeps its size from tab to tab.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTabBoxMeasure {
    pub rows: u32,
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

    /// The lines of a header's fields, top to bottom: each column's field at each place.
    pub fn header_lines(&self) -> Vec<Vec<UiFieldDescription>> {
        let tallest = self.columns.iter().map(|column| column.fields.len()).max().unwrap_or(0);
        let line = |place: usize| {
            self.columns.iter().filter_map(|column| column.fields.get(place).cloned()).collect()
        };
        (0..tallest).map(line).collect()
    }
}

/// A column of fields under an optional heading, with its measure; some of its fields may
/// stand above its heading (an effect's choice above the heading of its first column of settings), and blank lines at
/// its top, so that its heading stands beside a heading lower in the column before it; and the box it stands in, where
/// it stands in one.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiColumnDescription {
    pub heading: Option<String>,
    pub measure: UiColumnMeasure,
    pub fields: Vec<UiFieldDescription>,
    pub fields_above_heading: u32,
    pub blank_lines_above: u32,
    pub frame: UiColumnFrame,
}

/// A column's widths in character cells: its longest label, and its widest possible value with its source, and with the
/// marks after it where the column has lines of two fields, whose marks stand inside their values; in a header, the
/// widest label and whole field shown now of its fields that are not their line's last.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiColumnMeasure {
    pub label_cells: u32,
    pub value_cells: u32,
    /// The widths of its lines of two fields, where it has such lines.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pair: Option<UiPairMeasure>,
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
    /// The blank lines above the field, which a line under a field of a column before it runs over.
    pub blank_lines_above: u32,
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

    /// The lines the field takes: those above it, its own and the one under it, where it has one.
    pub fn lines(&self) -> u32 {
        self.lines_above() + 1 + u32::from(self.remark.is_some())
    }

    /// The lines between the field and the one before it: the blank ones, then those of the heading over it.
    fn lines_above(&self) -> u32 {
        self.blank_lines_above + self.heading_lines()
    }

    /// The lines the heading over the field takes; none where it has no heading.
    fn heading_lines(&self) -> u32 {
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
        UiFieldDescription {
            target,
            label,
            value_text: String::new(),
            control,
            source_text: None,
            is_locked: false,
            remark: None,
            blank_lines_above: 0,
            heading_above: None,
            second: None,
            subject: Some(subject),
        }
    }

    /// What the field is, by which the cursor finds it; none on a field read back from its text.
    pub fn id(&self) -> Option<&FieldId> {
        self.subject.as_ref().map(|subject| &subject.id)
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
    /// Its segments in order, each lit or not, and the cells of the widest text it can show, which its column measures.
    Gauge {
        lit: Vec<bool>,
        #[serde(skip)]
        widest_cells: u32,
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
    /// Text of several lines, shown whole in an area of the glass's characters of its own size and typed in one.
    TextArea(TextArea),
}

/// What a field of a page drawn from the open set is, by its identity, for a field of a setting or of one name's
/// switch of a row of names the rows it reads and changes the setting through, and for the name of a tab's item what an
/// operation on the item is asked of.
#[derive(Clone, Debug)]
pub struct UiFieldSubject {
    pub id: FieldId,
    pub rows: Option<SharedRows>,
    pub target: Option<Target>,
}

impl UiFieldSubject {
    /// A field of a setting of rows.
    pub fn setting(rows: &SharedRows, setting: SettingId) -> UiFieldSubject {
        let id = FieldId::Setting { rows: rows.address(), setting };
        UiFieldSubject { rows: Some(rows.clone()), ..UiFieldSubject::of(id) }
    }

    /// A field changing nothing through rows, by its identity.
    pub fn of(id: FieldId) -> UiFieldSubject {
        UiFieldSubject { id, rows: None, target: None }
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
/// value; its labels' width; and its rows.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiFieldTable {
    pub columns: Vec<UiListHeading>,
    pub label_cells: u32,
    pub rows: Vec<UiFieldTableRow>,
}

/// A row of a table of fields: its label, a field under each column it has one in, and what the row does, said under
/// the table while the cursor is on it.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiFieldTableRow {
    pub label: String,
    pub cells: Vec<Option<UiFieldDescription>>,
    pub remark: Option<String>,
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

/// The box a column stands in: none; none, its rows the names of a tab's items, so that the column after it, the chosen
/// item's, is never shown without it; one of its own, as an effect block's or a Modulators slot's; or the box of the
/// column before it, as one more column of the same effect.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiColumnFrame {
    Unboxed,
    Items,
    Boxed,
    Joined,
}
