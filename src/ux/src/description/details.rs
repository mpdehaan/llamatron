// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The details look: any object's tabs of column groups of columns of fields.

use llamatron_core::editing::control::TextArea;
use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::commands::command::Command;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::pages::page::{Page, PageGroup};
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::text::window::MSG_WINDOW_MORE_TABS;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::UiBarButton;
use crate::description::grid::{UiCharacterGrid, UiGridMark};
use crate::description::list::{UiListDescription, UiListHeading};
use crate::window::targets::UiTargetId;

/// One object's page: its stripe, with the caption the glass shows first; its sides and tabs; and what the chosen tab
/// holds: a drawing over the rest, such as a dialog's remarks above its fields; its column groups stacked top to bottom, a list, such as a clip's patterns, a drawing in character cells, or sections that open and close, as the draws', and the rule closing their box under the last; on a page with more than one view, the switch between them; and
/// the page's own buttons under its tab box, such as the song page's Save, with
/// the one the keys' cursor is on while the keys are on them.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiDetailsDescription {
    pub stripe: UiPageStripe,
    pub opening: Option<UiCharacterGrid>,
    pub list: Option<UiListDescription>,
    pub grid: Option<UiCharacterGrid>,
    pub sections: Vec<UiPageSection>,
    pub closing: Option<UiCharacterGrid>,
    pub sides: UiTabRow,
    pub tabs: UiTabRow,
    pub tab_box: UiTabBoxMeasure,
    pub groups: Vec<UiColumnGroupDescription>,
    pub cursor: Option<UiTargetId>,
    pub buttons: Vec<UiBarButton>,
    pub button_cursor: Option<Command>,
    pub table: Option<UiFieldTable>,
    pub legend: Vec<UiLegendKey>,
}

/// A key of the short legend at the foot of a pattern's drawing (the user, 2026-12-14): the command a click on it gives,
/// as its keys do (2474); its keys as the key table names them, and its command's title.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiLegendKey {
    pub command: Command,
    pub keys: String,
    pub title: String,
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
    pub grid: UiCharacterGrid,
}

impl UiDetailsDescription {
    /// A page of a stripe alone, everything under it empty.
    pub fn new(stripe: UiPageStripe) -> UiDetailsDescription {
        UiDetailsDescription {
            stripe,
            opening: None,
            list: None,
            grid: None,
            sections: Vec::new(),
            closing: None,
            sides: UiTabRow::new(Vec::new()),
            tabs: UiTabRow::new(Vec::new()),
            tab_box: UiTabBoxMeasure { rows: 0 },
            groups: Vec::new(),
            cursor: None,
            buttons: Vec::new(),
            button_cursor: None,
            table: None,
            legend: Vec::new(),
        }
    }

    /// Every target with the place it stands for, top to bottom: the sides and tabs, the list's rows, the fields, group
    /// by group and column by column, then the sections, and last the drawing that holds its own cursor.
    pub fn places(&self) -> Vec<(UiTargetId, Focus)> {
        let labels = self.sides.labels.iter().chain(&self.tabs.labels);
        let mut places: Vec<(UiTargetId, Focus)> =
            labels.filter_map(|tab| Some((tab.target, Focus::Tab(tab.name?)))).collect();
        places.extend(self.list.as_ref().map(UiListDescription::places).unwrap_or_default());
        let fields = self.fields();
        places.extend(
            fields.filter_map(|field| Some((field.target, Focus::Field(field.id()?.clone())))),
        );
        places.extend(
            self.sections
                .iter()
                .filter_map(|section| Some((section.target, Focus::Section(section.section?)))),
        );
        // Of the steps' drawings, one a section, the one marking a cursor cell has the cursor; a page's only drawing, as
        // the piano roll's, has it wherever it draws it, a note under the cursor drawn shaded rather than marked.
        let grids = self.grid.iter().chain(self.sections.iter().map(|section| &section.grid));
        let is_only = self.sections.is_empty();
        let drawn =
            grids.filter(|grid| is_only || grid.marked(UiGridMark::Cursor).next().is_some());
        places.extend(drawn.filter_map(|grid| Some((grid.target?, Focus::GridCell))));
        places
    }

    /// Every field of the chosen tab, group by group and column by column, then the table's, row by row.
    pub fn fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        let columns = self.groups.iter().flat_map(|group| &group.columns);
        columns
            .flat_map(|column| &column.fields)
            .chain(self.table.iter().flat_map(UiFieldTable::cells))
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
    /// The line of the column a row of its fields stands on: past the blank lines above, and past the heading where the
    /// row stands under it.
    pub fn line_of(&self, row: usize) -> u32 {
        let row = u32::try_from(row).unwrap_or(u32::MAX);
        let is_under_heading = self.heading.is_some() && row >= self.fields_above_heading;
        self.blank_lines_above + row + u32::from(is_under_heading)
    }

    /// The lines the column takes: its blank lines above, its heading and its fields.
    pub fn lines(&self) -> u32 {
        let fields = u32::try_from(self.fields.len()).unwrap_or(u32::MAX);
        self.blank_lines_above + u32::from(self.heading.is_some()) + fields
    }
}

/// The page's group, whose color is painted only in the stripe above the glass, and its caption.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPageStripe {
    pub color: PageGroup,
    pub caption: String,
}

impl UiPageStripe {
    /// The stripe over an object's page on its side of a name, else over the page, as the model declares it: its group
    /// and its caption; none where the caption names what the set does not hold.
    pub fn of(
        object: &PageObject,
        side: Option<TabName>,
        scope: ReadScope<'_>,
    ) -> Option<UiPageStripe> {
        let stripe = Page::of(object).stripe(side);
        Some(UiPageStripe { color: stripe.group, caption: stripe.caption(object, scope)? })
    }
}

/// A row of tabs or of sides as the page draws it: its labels, and the word of the marks that show more of them past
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

/// A tab or a side: its icon, as its name declares it, its title, whether it is the one shown, whether it begins a group of tabs, and, for a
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

/// Columns side by side, in the style of their group.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiColumnGroupDescription {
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
        UiColumnGroupDescription { columns, style: UiGroupStyle::Columns }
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

/// A column's widths in character cells: its longest label, and its widest possible value with its source; in a
/// header, the widest label and whole field shown now of its fields that are not their line's last.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiColumnMeasure {
    pub label_cells: u32,
    pub value_cells: u32,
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
    #[serde(skip)]
    pub subject: Option<UiFieldSubject>,
}

impl UiFieldDescription {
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
    /// Its segments in order, each lit or not.
    Gauge {
        lit: Vec<bool>,
    },
    Stepped,
    /// One of a list, chosen in its picker; its choices none where they could not be read.
    Choice {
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

/// What a field of a page drawn from the open set is, by its identity, and, for a field of a setting or of one name's
/// switch of a row of names, the rows it reads and changes the setting through.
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

/// The box a column stands in: none; one of its own, as an effect block's or a Modulators slot's; or the box of the
/// column before it, as one more column of the same effect.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiColumnFrame {
    Unboxed,
    Boxed,
    Joined,
}
