// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The details look: any object's tabs of column groups of columns of fields.

use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_model::addresses::addressed::SharedRows;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::UiActionId;
use crate::description::button_bar::UiBarButton;
use crate::description::grid::{UiCharacterGrid, UiGridMark};
use crate::description::list::{UiListDescription, UiListHeading};
use crate::window::cursor_place::{UiCursorPlace, UiFieldName};
use crate::window::targets::UiTargetId;

/// One object's page: its stripe, with the caption the glass shows first; its sides and tabs; and what the chosen tab
/// holds: its column groups stacked top to bottom, a list, such as a clip's patterns, a drawing as the terminal draws
/// it, or sections that open and close, as the draws', and the rule closing their box under the last; on a page with more than one view, the switch between them; and
/// the page's own buttons under its tab box, as the tracker draws a page's buttons, such as the song page's Save, with
/// the one the keys' cursor is on while the keys are on them.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiDetailsDescription {
    pub stripe: UiPageStripe,
    pub list: Option<UiListDescription>,
    pub grid: Option<UiCharacterGrid>,
    pub sections: Vec<UiPageSection>,
    pub closing: Option<UiCharacterGrid>,
    pub sides: Vec<UiTabLabel>,
    pub tabs: Vec<UiTabLabel>,
    pub tab_box: UiTabBoxMeasure,
    pub groups: Vec<UiColumnGroupDescription>,
    pub cursor: Option<UiTargetId>,
    pub buttons: Vec<UiBarButton>,
    pub button_cursor: Option<UiActionId>,
    pub table: Option<UiFieldTable>,
    pub legend: Vec<UiLegendKey>,
}

/// A key of the short legend at the foot of a pattern's drawing (the user, 2026-12-14): its keys as the tracker shows
/// them, and its action's title.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiLegendKey {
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
            list: None,
            grid: None,
            sections: Vec::new(),
            closing: None,
            sides: Vec::new(),
            tabs: Vec::new(),
            tab_box: UiTabBoxMeasure { rows: 0 },
            groups: Vec::new(),
            cursor: None,
            buttons: Vec::new(),
            button_cursor: None,
            table: None,
            legend: Vec::new(),
        }
    }

    /// Every target with the place it stands for: the sides and tabs, the list's rows, the sections, then the fields,
    /// group by group and column by column, and last the drawing that holds its own cursor.
    pub fn places(&self) -> Vec<(UiTargetId, UiCursorPlace)> {
        let labels = self.sides.iter().chain(&self.tabs);
        let mut places: Vec<(UiTargetId, UiCursorPlace)> =
            labels.filter_map(|tab| Some((tab.target, UiCursorPlace::Tab(tab.name?)))).collect();
        places.extend(self.list.as_ref().map(UiListDescription::places).unwrap_or_default());
        places.extend(
            self.sections
                .iter()
                .map(|section| (section.target, UiCursorPlace::Section(section.title.clone()))),
        );
        let columns = self.groups.iter().flat_map(|group| &group.columns);
        places.extend(columns.flat_map(|column| {
            let named = |field: &UiFieldDescription| {
                (field.target, UiCursorPlace::Field(column.name_of(field)))
            };
            column.fields.iter().map(named)
        }));
        let cells = self.table.iter().flat_map(UiFieldTable::named_cells);
        places.extend(cells.map(|(name, field)| (field.target, UiCursorPlace::Field(name))));
        // Of the steps' drawings, one a section, the one marking a cursor cell has the cursor; a page's only drawing, as
        // the piano roll's, has it wherever it draws it, a note under the cursor drawn shaded rather than marked.
        let grids = self.grid.iter().chain(self.sections.iter().map(|section| &section.grid));
        let is_only = self.sections.is_empty();
        let drawn =
            grids.filter(|grid| is_only || grid.marked(UiGridMark::Cursor).next().is_some());
        places.extend(drawn.filter_map(|grid| Some((grid.target?, UiCursorPlace::Drawing))));
        places
    }

    /// Every field of the chosen tab, group by group and column by column, then the table's, row by row.
    #[cfg(any(test, feature = "testing"))]
    pub fn fields(&self) -> impl Iterator<Item = &UiFieldDescription> {
        let columns = self.groups.iter().flat_map(|group| &group.columns);
        let cells = self.table.iter().flat_map(UiFieldTable::named_cells);
        columns.flat_map(|column| &column.fields).chain(cells.map(|(_, field)| field))
    }

    /// The field with a name.
    pub fn field(&self, name: &UiFieldName) -> Option<&UiFieldDescription> {
        let columns = self.groups.iter().flat_map(|group| &group.columns);
        let mut headed = columns.filter(|column| column.heading == name.heading);
        let in_columns =
            headed.find_map(|column| column.fields.iter().find(|field| field.label == name.label));
        let mut cells = self.table.iter().flat_map(UiFieldTable::named_cells);
        in_columns.or_else(|| cells.find(|(each, _)| each == name).map(|(_, field)| field))
    }

    /// The tab shown.
    pub fn chosen_tab(&self) -> Option<&UiTabLabel> {
        self.tabs.iter().find(|tab| tab.is_chosen)
    }
}

impl UiColumnDescription {
    /// A field of the column by its heading and its label.
    pub fn name_of(&self, field: &UiFieldDescription) -> UiFieldName {
        UiFieldName { heading: self.heading.clone(), label: field.label.clone() }
    }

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

/// The page's color family, painted only in the stripe above the glass, and its caption.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPageStripe {
    pub color: UiPageColor,
    pub caption: String,
}

/// The families of pages, each with its color in the page's style sheet; Home is Arrange's own grid, the page under
/// every other, whose stripe stands light gray (1341), apart from the pages reached from it.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
pub enum UiPageColor {
    Home,
    Arrange,
    Patterns,
    Generators,
    Scales,
    Grooves,
    Mixers,
    Instruments,
    Draws,
    SetFile,
}

/// A tab or a side: which it is, its title, whether it is the one shown, whether it begins a group of tabs, and, for a
/// tab that switches something on, such as a generator's, whether it is on. A page's tab carries its name, never shown,
/// by which the cursor and the trail find it.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTabLabel {
    pub target: UiTargetId,
    pub id: UiTabId,
    pub title: String,
    pub is_chosen: bool,
    pub is_group_start: bool,
    pub is_on: Option<bool>,
    #[serde(skip)]
    pub name: Option<TabName>,
}

/// Every kind of tab and side, by the name a front end finds its icon by: a track's sides; a track's, a clip's, a
/// scene's and an instrument's tabs; the song's, the set's; and any mixer's.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiTabId {
    TrackSide,
    InstrumentSide,
    TrackSettings,
    MidiCcs,
    Chords,
    Arp,
    Accompaniment,
    Musician,
    Timing,
    Phrasing,
    Hocket,
    Drift,
    Shapes,
    MoreGenerators,
    Patterns,
    Settings,
    Velocity,
    TempoRamps,
    ResetDraws,
    InstrumentSettings,
    Oscillators,
    Envelopes,
    Filter,
    Amp,
    Fx,
    Modulators,
    ModMatrix,
    Voice,
    Song,
    Set,
    Mixer,
    KeyboardNavigation,
    About,
    Details,
    Kit,
    Roll,
    Grid,
}

/// The rows of the tallest tab, so that the tab box keeps its size from tab to tab.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTabBoxMeasure {
    pub rows: u32,
}

/// Columns side by side.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiColumnGroupDescription {
    pub columns: Vec<UiColumnDescription>,
}

/// A column of fields under an optional heading, with its measure; as the tracker draws it, some of its fields may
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

/// A column's widths in character cells: its longest label, and its widest possible value with its source.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiColumnMeasure {
    pub label_cells: u32,
    pub value_cells: u32,
}

/// One field: its label, its value as text, how it is changed, where a value from above comes from, whether it is
/// locked, and, on a page drawn from the open set, what it changes, which the window keeps and the glass never reads.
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
    pub edit: Option<UiFieldEdit>,
}

impl UiFieldDescription {
    /// A field that only shows its text, changing nothing.
    pub fn fixed(target: UiTargetId, label: String, value_text: String) -> UiFieldDescription {
        UiFieldDescription {
            target,
            label,
            value_text,
            control: UiFieldControl::Fixed,
            source_text: None,
            is_locked: false,
            edit: None,
        }
    }

    /// A field changed by its control, making its edit, its value shown empty.
    pub fn edited(
        target: UiTargetId,
        label: String,
        control: UiFieldControl,
        edit: UiFieldEdit,
    ) -> UiFieldDescription {
        UiFieldDescription {
            control,
            edit: Some(edit),
            ..UiFieldDescription::fixed(target, label, String::new())
        }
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
        choices: Option<UiFieldChoices>,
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
    TextArea(UiTextArea),
}

/// The size of an area text of several lines is shown and typed in, in characters: its rows and its columns.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiTextArea {
    pub rows: u32,
    pub columns: u32,
}

impl UiFieldControl {
    /// Whether a digit typed on the field enters its value, as on the tracker's numbers and typed text (1340).
    pub fn is_typed_into(&self) -> bool {
        matches!(
            self,
            UiFieldControl::Gauge { .. }
                | UiFieldControl::Stepped
                | UiFieldControl::Typed
                | UiFieldControl::TextArea(_)
        )
    }
}

/// A choice field's choices in its picker's order, and the place of the one it holds.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiFieldChoices {
    pub choices: Vec<UiFieldChoice>,
    pub current: u32,
}

/// One choice of a picker: its name, and what it does where the picker says.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiFieldChoice {
    pub name: String,
    pub description: Option<String>,
}

/// What a field of a page drawn from the open set changes: a setting through the rows of the object or generator its
/// tab shows, one name's switch of a row of names, the name the page calls its object by, the current song, a pattern's
/// count of steps, or the name of a kit's voice by its number from 1, whose settings the cursor on it shows.
#[derive(Clone, Debug)]
pub enum UiFieldEdit {
    Setting {
        rows: SharedRows,
        setting: SettingId,
    },
    Switch {
        rows: SharedRows,
        setting: SettingId,
        name: String,
    },
    Name,
    CurrentSong,
    /// A pattern's count of steps, which Size changes.
    Size,
    KitVoice {
        number: usize,
    },
}

/// Two fields change the same where they change the same setting, or the same name of it, whatever they reach it
/// through.
impl PartialEq for UiFieldEdit {
    fn eq(&self, other: &UiFieldEdit) -> bool {
        match (self, other) {
            (UiFieldEdit::Setting { setting, .. }, UiFieldEdit::Setting { setting: other, .. }) => {
                setting == other
            }
            (
                UiFieldEdit::Switch { setting, name, .. },
                UiFieldEdit::Switch { setting: other, name: other_name, .. },
            ) => setting == other && name == other_name,
            (UiFieldEdit::Name, UiFieldEdit::Name)
            | (UiFieldEdit::CurrentSong, UiFieldEdit::CurrentSong)
            | (UiFieldEdit::Size, UiFieldEdit::Size) => true,
            (UiFieldEdit::KitVoice { number }, UiFieldEdit::KitVoice { number: other }) => {
                number == other
            }
            _ => false,
        }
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
    /// Whether one of its fields has a name.
    pub fn has(&self, name: &UiFieldName) -> bool {
        self.named_cells().any(|(each, _)| each == *name)
    }

    /// Each field of the table, row by row, by its column's heading and its own label.
    pub fn named_cells(&self) -> impl Iterator<Item = (UiFieldName, &UiFieldDescription)> {
        self.rows.iter().flat_map(|row| {
            let cells = self.columns.iter().zip(&row.cells);
            cells.filter_map(|(column, cell)| {
                let field = cell.as_ref()?;
                let heading = Some(column.title.clone());
                Some((UiFieldName { heading, label: field.label.clone() }, field))
            })
        })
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
