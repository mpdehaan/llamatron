// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The details look: any object's tabs of column groups of columns of fields.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::BarButton;
use crate::description::envelope::EnvelopeDrawing;
use crate::description::grid::CharacterGrid;
use crate::description::list::ListDescription;
use crate::window::cursor_place::{CursorPlace, FieldName};
use crate::window::targets::TargetId;

/// One object's page: its stripe, with the caption the glass shows first; its sides and tabs; and what the chosen tab
/// holds: its column groups stacked top to bottom, a list, such as a clip's patterns, a drawing as the terminal draws
/// it, or sections that open and close, as the draws'; on a page with more than one view, the switch between them; and
/// the page's own buttons under its tab box, as the tracker draws a page's buttons, such as the song page's Save.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DetailsDescription {
    pub stripe: PageStripe,
    pub list: Option<ListDescription>,
    pub grid: Option<CharacterGrid>,
    pub sections: Vec<PageSection>,
    pub sides: Vec<TabLabel>,
    pub tabs: Vec<TabLabel>,
    pub tab_box: TabBoxMeasure,
    pub groups: Vec<ColumnGroupDescription>,
    pub cursor: Option<TargetId>,
    pub view_switch: Option<Box<ViewSwitch>>,
    pub buttons: Vec<BarButton>,
}

/// The button over the glass's top right corner that switches a page between its views, such as a pattern's piano
/// roll and steps, beside the name of the view shown.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ViewSwitch {
    pub view: String,
    pub button: BarButton,
}

/// A section of a page that opens and closes, as each of the draws' does: its title, whether it is open, and its lines
/// as the terminal draws them while it is open.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PageSection {
    pub target: TargetId,
    pub title: String,
    pub is_open: bool,
    pub grid: CharacterGrid,
}

impl DetailsDescription {
    /// Every target with the place it stands for: the sides and tabs, the list's rows, the sections, then the fields,
    /// group by group and column by column.
    pub fn places(&self) -> Vec<(TargetId, CursorPlace)> {
        let labels = self.sides.iter().chain(&self.tabs);
        let mut places: Vec<(TargetId, CursorPlace)> =
            labels.map(|tab| (tab.target, CursorPlace::Tab(tab.title.clone()))).collect();
        places.extend(self.list.as_ref().map(ListDescription::places).unwrap_or_default());
        places.extend(
            self.sections
                .iter()
                .map(|section| (section.target, CursorPlace::Section(section.title.clone()))),
        );
        let columns = self.groups.iter().flat_map(|group| &group.columns);
        places.extend(columns.flat_map(|column| {
            let named = |field: &FieldDescription| {
                (field.target, CursorPlace::Field(column.name_of(field)))
            };
            column.fields.iter().map(named)
        }));
        places
    }

    /// Every field of the chosen tab, group by group and column by column.
    pub fn fields(&self) -> impl Iterator<Item = &FieldDescription> {
        self.groups.iter().flat_map(|group| &group.columns).flat_map(|column| &column.fields)
    }

    /// The field with a name.
    pub fn field(&self, name: &FieldName) -> Option<&FieldDescription> {
        let columns = self.groups.iter().flat_map(|group| &group.columns);
        let mut headed = columns.filter(|column| column.heading == name.heading);
        headed.find_map(|column| column.fields.iter().find(|field| field.label == name.label))
    }

    /// The field with a name, to change its value.
    pub fn field_mut(&mut self, name: &FieldName) -> Option<&mut FieldDescription> {
        let columns = self.groups.iter_mut().flat_map(|group| &mut group.columns);
        let mut headed = columns.filter(|column| column.heading == name.heading);
        headed.find_map(|column| column.fields.iter_mut().find(|field| field.label == name.label))
    }

    /// Leave out every field with one of these labels, and a column left with none.
    pub fn leave_out_fields(&mut self, labels: &[&str]) {
        for group in &mut self.groups {
            for column in &mut group.columns {
                column.fields.retain(|field| !labels.contains(&field.label.as_str()));
            }
            group.columns.retain(|column| !column.fields.is_empty());
        }
    }

    /// Open a closed section, or close an open one, by its title; false where the page has no section by that title.
    pub fn open_or_close(&mut self, title: &str) -> bool {
        let section = self.sections.iter_mut().find(|section| section.title == title);
        section.map(|section| section.is_open = !section.is_open).is_some()
    }

    /// The tab shown.
    pub fn chosen_tab(&self) -> Option<&TabLabel> {
        self.tabs.iter().find(|tab| tab.is_chosen)
    }
}

impl ColumnDescription {
    /// A field of the column by its heading and its label.
    pub fn name_of(&self, field: &FieldDescription) -> FieldName {
        FieldName { heading: self.heading.clone(), label: field.label.clone() }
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
pub struct PageStripe {
    pub color: PageColor,
    pub caption: String,
}

/// The families of pages, each with its color in the page's style sheet; Home is Arrange's own grid, the page under
/// every other, whose stripe stands light gray (1341), apart from the pages reached from it.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
pub enum PageColor {
    Home,
    Arrange,
    Songs,
    Patterns,
    Generators,
    Scales,
    Grooves,
    Mixers,
    Instruments,
    Draws,
    SetFile,
    Wizard,
}

/// A tab or a side: which it is, its title, whether it is the one shown, whether it begins a group of tabs, and, for a
/// tab that switches something on, such as a generator's, whether it is on.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TabLabel {
    pub target: TargetId,
    pub id: TabId,
    pub title: String,
    pub is_chosen: bool,
    pub is_group_start: bool,
    pub is_on: Option<bool>,
}

/// Every kind of tab and side, by the name a front end finds its icon by: a track's sides; a track's, a clip's, a
/// scene's and an instrument's tabs; the song's, the set's; and any mixer's.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabId {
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
    File,
    Mixer,
    KeyboardNavigation,
    About,
}

/// The rows of the tallest tab, so that the tab box keeps its size from tab to tab.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TabBoxMeasure {
    pub rows: u32,
}

/// Columns side by side.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ColumnGroupDescription {
    pub columns: Vec<ColumnDescription>,
}

/// A column of fields under an optional heading, with its measure; as the tracker draws it, some of its fields may
/// stand above its heading (an effect's choice above the heading of its first column of settings), and blank lines at
/// its top, so that its heading stands beside a heading lower in the column before it; and, under its fields, the
/// drawing of the envelope or the light its fields set, where it has one.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ColumnDescription {
    pub heading: Option<String>,
    pub measure: ColumnMeasure,
    pub fields: Vec<FieldDescription>,
    pub fields_above_heading: u32,
    pub blank_lines_above: u32,
    pub envelope: Option<EnvelopeDrawing>,
}

/// A column's widths in character cells: its longest label, and its widest possible value with its source.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ColumnMeasure {
    pub label_cells: u32,
    pub value_cells: u32,
}

/// One field: its label, its value as text, how it is changed, where a value from above comes from, and whether it is
/// locked.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FieldDescription {
    pub target: TargetId,
    pub label: String,
    pub value_text: String,
    pub control: FieldControl,
    pub source_text: Option<String>,
    pub is_locked: bool,
}

/// How a field is changed, one variant a kind of control.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum FieldControl {
    /// How far along its track the value is, from 0 to 1, and whether it fills out from its center.
    Gauge {
        fraction: f64,
        is_centered: bool,
    },
    Stepped,
    /// One of a list, chosen in its picker; its choices none where they could not be read.
    Choice {
        choices: Option<FieldChoices>,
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
}

impl FieldControl {
    /// Whether a digit typed on the field enters its value, as on the tracker's numbers and typed text (1340).
    pub fn is_typed_into(&self) -> bool {
        matches!(self, FieldControl::Gauge { .. } | FieldControl::Stepped | FieldControl::Typed)
    }
}

/// A choice field's choices in its picker's order, and the place of the one it holds.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FieldChoices {
    pub choices: Vec<FieldChoice>,
    pub current: u32,
}

/// One choice of a picker: its name, and what it does where the picker says.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FieldChoice {
    pub name: String,
    pub description: Option<String>,
}
