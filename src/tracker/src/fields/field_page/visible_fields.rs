// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a settings page shows now, as built from its form: its fields in their order, its tab box and the tab chosen.

use crate::fields::field::Field;
use crate::fields::field_page::nodes::Node;
use crate::fields::tab_box::TabBox;

/// What a settings page shows now: its fields, its box and its chosen tab.
#[derive(Default)]
pub(super) struct VisibleFields {
    pub(super) nodes: Vec<Node>,
    pub(super) fields: Vec<Field>,
    pub(super) chosen: usize,
}

impl VisibleFields {
    pub(super) fn tab_box(&self) -> Option<&TabBox> {
        self.nodes.iter().find_map(|node| match node {
            Node::TabBox(tab_box) => Some(tab_box),
            Node::Field(_) => None,
        })
    }

    pub(super) fn every_field(&self) -> impl Iterator<Item = &Field> {
        self.nodes.iter().filter_map(|node| match node {
            Node::Field(field) => Some(field.as_ref()),
            Node::TabBox(_) => None,
        })
    }

    pub(super) fn box_place(&self) -> Option<usize> {
        self.fields.iter().position(Field::is_tab_row)
    }

    pub(super) fn box_field_count(&self) -> usize {
        self.tab_box()
            .map_or(0, |tab_box| tab_box.tabs[self.chosen].field_count())
    }

    /// Where the page's own buttons start: the run of buttons at the end, after the chosen tab's fields.
    pub(super) fn first_button_place(&self) -> usize {
        let mut start = self.fields.len();
        while start > 0 && self.fields[start - 1].is_button() {
            start -= 1;
        }
        match self.box_place() {
            None => start,
            Some(row) => start.max(row + 1 + self.box_field_count()),
        }
    }
}
