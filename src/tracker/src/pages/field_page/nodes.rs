// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of a settings page's form, a field or a tab box of fields, and a change made to every field among them.

use crate::fields::field::Field;
use crate::widgets::panels::tab_box::TabBox;

/// A part of a settings page's form: a field, or a tab box of fields.
pub enum Node {
    Field(Box<Field>),
    TabBox(TabBox),
}

/// A form with every field changed by a function, a tab box's and a row's cells among them.
pub(crate) fn map_fields(nodes: Vec<Node>, change: &dyn Fn(Field) -> Field) -> Vec<Node> {
    let mut mapped = Vec::new();
    for node in nodes {
        mapped.push(match node {
            Node::Field(field) => Node::Field(Box::new(map_field(*field, change))),
            Node::TabBox(tab_box) => Node::TabBox(map_tab_box(tab_box, change)),
        });
    }
    mapped
}

/// A field changed by a function, and each of its cells.
fn map_field(field: Field, change: &dyn Fn(Field) -> Field) -> Field {
    let mut changed = change(field);
    let cells = std::mem::take(&mut changed.cells);
    changed.cells = cells
        .into_iter()
        .map(|cell| map_field(cell, change))
        .collect();
    changed
}

/// A tab box with every field of every tab changed by a function: its top, its columns and what stands beside them.
fn map_tab_box(mut tab_box: TabBox, change: &dyn Fn(Field) -> Field) -> TabBox {
    for tab in &mut tab_box.tabs {
        let top = std::mem::take(&mut tab.top);
        tab.top = top
            .into_iter()
            .map(|field| map_field(field, change))
            .collect();
        for column in &mut tab.columns {
            let fields = std::mem::take(&mut column.fields);
            column.fields = fields
                .into_iter()
                .map(|field| map_field(field, change))
                .collect();
            for beside in &mut column.beside {
                beside.field = beside.field.take().map(|field| map_field(field, change));
            }
        }
    }
    tab_box
}
