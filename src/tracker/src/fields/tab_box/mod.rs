// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tab box: a row of tabs over a box holding the chosen tab's settings, each tab with fields across its top and
//! columns under headings. The box owns everything of it: its tabs here, where each field stands and where each arrow
//! leads in `layout`, and how it is drawn in `drawing`.

mod drawing;
mod layout;

use llamatron_names::fill;
use llamatron_strings::{marks, named};

pub(crate) use self::drawing::TAB_ROW_LINES;
pub use self::drawing::{box_rows, drawn_tab_box, spots_of, BoxView, BoxWindow};
pub use self::layout::{BoxMove, TabLayout, TabPosition};
use crate::fields::field::Field;
use crate::widgets::panels::tab_bar::TabName;

/// Where the cursor stands in a tab box: on its row of tabs, or on a field of the chosen tab, by its place among the
/// tab's fields in the cursor's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxCursor {
    Tabs,
    Field(usize),
}

impl BoxCursor {
    /// The place of the field the cursor is on, where it is on one.
    pub fn field(self) -> Option<usize> {
        match self {
            BoxCursor::Tabs => None,
            BoxCursor::Field(place) => Some(place),
        }
    }
}

#[derive(Clone, Debug)]
pub struct TabColumn {
    pub heading: Option<String>,
    pub fields: Vec<Field>,
    /// The fields drawn beside some of its fields, in a narrow column of their own inside the same box.
    pub beside: Vec<Beside>,
    /// Whether it stands in a row of its own under the row of columns, as a button for the whole tab does; every other
    /// column keeps to the one row, which scrolls sideways where it does not fit.
    pub footer: bool,
    pub boxed: bool,
}

/// A field drawn beside one of a column's fields, on its line, such as a Mod Matrix slot's CC number beside its Source;
/// where the field would mean nothing, its label stands over a dash and the cursor passes it by.
#[derive(Clone, Debug)]
pub struct Beside {
    /// The place among the column's fields of the field it stands beside.
    pub of: usize,
    pub label: String,
    pub field: Option<Field>,
}

impl TabColumn {
    /// The fields beside its own that the cursor stops on, in order, after its own fields.
    pub fn fields_beside(&self) -> impl Iterator<Item = &Field> {
        self.beside
            .iter()
            .filter_map(|beside| beside.field.as_ref())
    }

    /// How many fields the cursor stops on in it, its own and those beside.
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
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Tab {
    pub label: String,
    pub top: Vec<Field>,
    pub columns: Vec<TabColumn>,
    /// Whether the built-in generator it shows is on, or None for a tab that shows none.
    pub on: Option<bool>,
    pub remarks: Vec<String>,
    pub not_ready: bool,
}

impl Tab {
    pub fn new(label: &str, columns: Vec<TabColumn>) -> Tab {
        Tab {
            label: label.to_string(),
            columns,
            ..Tab::default()
        }
    }

    /// The tab's fields in the order the cursor goes through them: across the top, then column by column.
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

    /// The tab as the bar of tabs shows it.
    pub fn tab_name(&self) -> TabName {
        TabName {
            name: self.shown_name(),
            dim: self.is_dim(),
        }
    }

    pub fn is_dim(&self) -> bool {
        self.on == Some(false) || self.not_ready
    }

    /// The tab's name as its tab shows it, with the mark of its generator being on or off where it shows one.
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
    /// The place of the tab of a name, or the first's where none has it.
    pub fn tab_named(&self, name: Option<&str>) -> usize {
        self.tabs
            .iter()
            .position(|tab| Some(tab.label.as_str()) == name)
            .unwrap_or(0)
    }
}

/// The columns of a run of sections, each heading's fields a column under the heading's name.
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
