// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The trees of the song wizard's tabs: each node a row of the tab's tree column, the cursor coming to it choosing
//! whose panel stands beside the tree.

use llamatron_strings::marks;

use super::state::TreeTab;
use super::SharedState;
use crate::fields::controls::tree_node::{NodeKind, TreeNodeControl};
use crate::fields::field::Field;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::widgets::controls::tree_node::{Carried, NodeFigures};

/// One node of a tree, as a tab asks for it: its name, what it is, how deep it stands, what it sums up, and its place
/// in the list it is one of.
pub(super) struct NodeEntry {
    pub(super) name: String,
    pub(super) kind: NodeKind,
    pub(super) depth: usize,
    pub(super) figures: Option<NodeFigures>,
    pub(super) place: Option<usize>,
}

impl NodeEntry {
    /// A node at the top of the tree whose panel ENTER opens.
    pub(super) fn leaf(name: &str) -> NodeEntry {
        NodeEntry {
            name: name.to_string(),
            kind: NodeKind::Leaf,
            depth: 0,
            figures: None,
            place: None,
        }
    }

    /// A node under the node that holds it.
    pub(super) fn under(name: &str) -> NodeEntry {
        NodeEntry {
            depth: 1,
            ..NodeEntry::leaf(name)
        }
    }

    /// A node that holds the nodes listed after it, which Space or ENTER opens and closes.
    pub(super) fn holder(name: &str) -> NodeEntry {
        NodeEntry {
            kind: NodeKind::Holder,
            ..NodeEntry::leaf(name)
        }
    }

    /// One of a list of nodes, such as a section of the form, with its figures.
    pub(super) fn listed(name: &str, place: usize, figures: NodeFigures) -> NodeEntry {
        NodeEntry {
            figures: Some(figures),
            place: Some(place),
            ..NodeEntry::leaf(name)
        }
    }

    /// The row that adds to the list.
    pub(super) fn new_row() -> NodeEntry {
        NodeEntry {
            kind: NodeKind::New,
            ..NodeEntry::leaf(marks::MSG_NEW_ROW)
        }
    }
}

/// A tree's nodes as rows of its column, the chosen node marked and the carried one drawn carried.
pub(super) struct TreeRows<'a> {
    pub(super) state: &'a SharedState,
    pub(super) tab: TreeTab,
    pub(super) carried: Option<usize>,
}

impl TreeRows<'_> {
    /// The tab: the tree's nodes beside the chosen node's panel. ENTER opens a node's panel only where the panel has a
    /// field to go to.
    pub(super) fn tab(
        &self,
        label: &str,
        entries: Vec<NodeEntry>,
        panel: Option<TabColumn>,
    ) -> Tab {
        let chosen = self.chosen(entries.len());
        let panel_takes_cursor = panel.as_ref().is_some_and(|panel| !panel.fields.is_empty());
        let mut rows = Vec::new();
        for (index, mut entry) in entries.into_iter().enumerate() {
            let is_chosen = index == chosen;
            if is_chosen && !panel_takes_cursor && entry.kind == NodeKind::Leaf {
                entry.kind = NodeKind::Bare;
            }
            rows.push(self.row(index, &entry, is_chosen));
        }
        let mut columns = vec![TabColumn::tree(rows)];
        columns.extend(panel);
        Tab::new(label, columns)
    }

    /// The chosen node, or the last where the tree has fewer nodes than it had.
    pub(super) fn chosen(&self, count: usize) -> usize {
        let chosen = self.state.borrow().chosen(self.tab);
        chosen.min(count.saturating_sub(1))
    }

    fn row(&self, index: usize, entry: &NodeEntry, is_chosen: bool) -> Field {
        let is_carried = entry.place.is_some() && entry.place == self.carried;
        let control = TreeNodeControl {
            kind: entry.kind,
            depth: entry.depth,
            figures: entry.figures,
            is_chosen,
            carried: if is_carried {
                Carried::Yes
            } else {
                Carried::No
            },
            place: entry.place,
        };
        let state = self.state.clone();
        let tab = self.tab;
        Field::tree_node(&entry.name, control)
            .on_focus(move |_| state.borrow_mut().choose(tab, index))
    }
}
