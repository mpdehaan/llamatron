// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A box with a row of tabs, each of which holds columns of fields.

mod drawing;
mod layout;

use llamatron_names::fill;
use llamatron_strings::{marks, named};

pub(crate) use self::drawing::TAB_ROW_LINES;
pub use self::drawing::{box_rows, draw_tab_box, field_positions, BoxView, BoxWindow};
pub use self::layout::{BoxMove, TabLayout, TabPosition};
use crate::fields::field::Field;
use crate::keys::shown::KeyItem;
use crate::screen::text::cell_width;
use crate::widgets::panels::tab_bar::TabName;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxCursor {
    Tabs,
    Field(usize),
}

impl BoxCursor {
    pub fn field(self) -> Option<usize> {
        match self {
            BoxCursor::Tabs => None,
            BoxCursor::Field(index) => Some(index),
        }
    }
}

#[derive(Clone, Debug)]
pub struct TabColumn {
    pub heading: Option<String>,
    pub fields: Vec<Field>,
    pub beside: Vec<Beside>,
    pub footer: bool,
    pub boxed: bool,
    /// Whether it is drawn inside the box of the column before it, as one more column of the same thing.
    pub joined: bool,
    /// The fewest lines it takes, its fields' and blank ones after them, so that a column whose fields come and go
    /// keeps its height.
    pub reserved_lines: usize,
    /// How many of its fields stand above its heading, which otherwise stands at its top, such as an effect's choice
    /// above the heading of the effect's first column of settings.
    pub fields_above_heading: usize,
    /// Blank lines at its top, so that its heading stands beside a heading lower in the column before it.
    pub blank_lines_above: usize,
    /// Whether a rule stands after it, between it and the column beside, as between a tree of nodes and the panel of
    /// the node under its cursor.
    pub ruled: bool,
    /// Lines under its fields that only report, such as what a panel's node sums up, which take no cursor.
    pub remarks: Vec<String>,
    /// Whether a blank line stands between its heading and its fields.
    pub gap_under_heading: bool,
}

#[derive(Clone, Debug)]
pub struct Beside {
    pub of: usize,
    pub label: String,
    pub field: Option<Field>,
}

impl TabColumn {
    /// Whether it takes its tab's shared label width: a boxed column of settings, not a table.
    pub fn shares_labels(&self) -> bool {
        self.boxed && !self.fields.iter().all(Field::is_table_row)
    }

    pub fn fields_beside(&self) -> impl Iterator<Item = &Field> {
        self.beside
            .iter()
            .filter_map(|beside| beside.field.as_ref())
    }

    pub fn field_count(&self) -> usize {
        self.fields.len() + self.fields_beside().count()
    }

    pub fn new(heading: Option<&str>, fields: Vec<Field>) -> TabColumn {
        TabColumn {
            heading: heading.map(str::to_string),
            fields,
            beside: Vec::new(),
            footer: false,
            boxed: false,
            joined: false,
            reserved_lines: 0,
            fields_above_heading: 0,
            blank_lines_above: 0,
            ruled: false,
            remarks: Vec::new(),
            gap_under_heading: false,
        }
    }

    /// A panel: its heading, a blank line, then its fields.
    pub fn panel(heading: &str, fields: Vec<Field>) -> TabColumn {
        let mut column = TabColumn::new(Some(heading), fields);
        column.gap_under_heading = true;
        column
    }

    /// The lines its heading takes, with the blank line under it where it has one.
    pub fn heading_lines(&self) -> usize {
        match self.heading {
            Some(_) => 1 + usize::from(self.gap_under_heading),
            None => 0,
        }
    }

    /// A tree of nodes, with a rule after it between it and the panel of the node under its cursor.
    pub fn tree(nodes: Vec<Field>) -> TabColumn {
        let mut column = TabColumn::new(None, nodes);
        column.ruled = true;
        column
    }

    /// The column with lines under its fields that only report.
    pub fn with_remarks(mut self, remarks: Vec<String>) -> TabColumn {
        self.remarks = remarks;
        self
    }

    /// A row of its own under the tab's other columns, such as a button for the whole tab.
    pub fn footer_row(fields: Vec<Field>) -> TabColumn {
        let mut column = TabColumn::new(None, fields);
        column.footer = true;
        column
    }

    /// The line of the drawn column each line of its fields takes, after the blank lines above and the heading, which
    /// stands before the field that starts at a line of the fields.
    pub fn line_of_field_line(&self, line: usize, heading_before: usize) -> usize {
        let past_heading = line >= heading_before;
        let heading = if past_heading {
            self.heading_lines()
        } else {
            0
        };
        self.blank_lines_above + line + heading
    }
}

#[derive(Clone, Debug, Default)]
pub struct Tab {
    pub label: String,
    pub top: Vec<Field>,
    pub columns: Vec<TabColumn>,
    pub on: Option<bool>,
    pub remarks: Vec<String>,
    pub not_ready: bool,
    /// Whether the tab starts a group of unlike tabs, drawn with a gap before it.
    pub starts_group: bool,
    /// Keys said on the box's last line while the tab is chosen, such as the keys that turn to the tab before and
    /// after.
    pub foot: Vec<KeyItem>,
}

impl Tab {
    pub fn new(label: &str, columns: Vec<TabColumn>) -> Tab {
        Tab {
            label: label.to_string(),
            columns,
            ..Tab::default()
        }
    }

    /// The tab with keys said on the box's last line while it is chosen.
    pub fn with_foot(mut self, foot: Vec<KeyItem>) -> Tab {
        self.foot = foot;
        self
    }

    /// Whether its first column is a tree of nodes beside a panel.
    pub fn has_tree(&self) -> bool {
        self.columns.first().is_some_and(|column| column.ruled)
    }

    /// The tab, drawn after a gap that sets it and the tabs after it apart from those before.
    pub fn after_gap(mut self) -> Tab {
        self.starts_group = true;
        self
    }

    /// The widest label of its fields above its columns and in its boxes, which each of them takes so that their values
    /// start alike. Columns side by side without boxes keep their own, so that they still fit beside each other.
    pub fn widest_label(&self) -> usize {
        let in_columns = self
            .columns
            .iter()
            .filter(|column| column.shares_labels())
            .flat_map(|column| column.fields.iter());
        self.top
            .iter()
            .chain(in_columns)
            .map(|field| cell_width(&field.display_label()))
            .max()
            .unwrap_or(0)
    }

    pub fn every_field(&self) -> Vec<&Field> {
        let mut fields: Vec<&Field> = self.top.iter().collect();
        for column in &self.columns {
            fields.extend(column.fields.iter());
            fields.extend(column.fields_beside());
        }
        fields
    }

    pub fn field_count(&self) -> usize {
        self.top.len()
            + self
                .columns
                .iter()
                .map(TabColumn::field_count)
                .sum::<usize>()
    }

    pub fn tab_name(&self) -> TabName {
        TabName {
            name: self.shown_name(),
            dim: self.is_dim(),
            starts_group: self.starts_group,
        }
    }

    pub fn is_dim(&self) -> bool {
        self.on == Some(false) || self.not_ready
    }

    pub fn shown_name(&self) -> String {
        match self.on {
            None => self.label.clone(),
            Some(on) => {
                let mark = if on {
                    marks::MSG_TOGGLE_ON
                } else {
                    marks::MSG_FIELD_TOGGLE_OFF
                };
                named(
                    marks::MSG_TAB_WITH_MARK,
                    &[
                        (fill::NAME, self.label.as_str().into()),
                        (fill::MARK, mark.into()),
                    ],
                )
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct TabBox {
    pub label: String,
    pub tabs: Vec<Tab>,
}

impl TabBox {
    pub fn tab_named(&self, name: Option<&str>) -> usize {
        self.tabs
            .iter()
            .position(|tab| Some(tab.label.as_str()) == name)
            .unwrap_or(0)
    }
}

pub fn columns_of_sections(fields: Vec<Field>) -> Vec<TabColumn> {
    let mut columns = Vec::new();
    let mut current = TabColumn::new(None, Vec::new());
    for field in fields {
        if field.is_heading() {
            if !current.fields.is_empty() {
                columns.push(current);
            }
            current = TabColumn::new(Some(&field.label), Vec::new());
        } else {
            current.fields.push(field);
        }
    }
    if !current.fields.is_empty() {
        columns.push(current);
    }
    columns
}
