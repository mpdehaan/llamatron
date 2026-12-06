// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Makes a node of a tree work as a row of a tab's tree column: ENTER opens its panel, Space or ENTER opens or closes
//! a node that holds nodes, and ENTER on the tree's `+ (New)` row adds.

use llamatron_strings::legends;

use crate::fields::controls::{Control, DrawOptions, RowDrawing};
use crate::fields::field::{Edit, Enter, Field, KeyContext, SlotKeys};
use crate::fields::question::KeyOutcome;
use crate::keybindings::TreeView as TreeKeys;
use crate::keys::shown::KeyItem;
use crate::screen::text::Text;
use crate::widgets::controls::tree_node::{Branch, Carried, Focus, NodeFigures, TreeNode};

/// What a node of a tree is: one whose panel ENTER opens, one whose panel only reports and so takes no cursor, one
/// that holds nodes, or the row that adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NodeKind {
    Leaf,
    Bare,
    Holder,
    New,
}

#[derive(Clone, Debug)]
pub(crate) struct TreeNodeControl {
    pub(crate) kind: NodeKind,
    pub(crate) depth: usize,
    pub(crate) figures: Option<NodeFigures>,
    pub(crate) is_chosen: bool,
    pub(crate) carried: Carried,
    /// The node's place in the list it is one of, such as a section's in the form.
    pub(crate) place: Option<usize>,
}

impl TreeNodeControl {
    fn branch(&self, is_open: bool) -> Branch {
        if self.kind != NodeKind::Holder {
            return Branch::Leaf;
        }
        if is_open {
            Branch::Open
        } else {
            Branch::Closed
        }
    }
}

impl Control for TreeNodeControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn lines(&self, row: &Field, options: &DrawOptions<'_>, drawing: RowDrawing) -> Vec<Text> {
        let node = TreeNode {
            name: row.value().to_string(),
            depth: self.depth,
            branch: self.branch((options.open)(row)),
            figures: self.figures,
            focus: Focus::of(drawing.is_selected, self.is_chosen),
            carried: self.carried,
        };
        vec![node.line()]
    }

    fn allows_gap_below(&self) -> bool {
        false
    }

    fn label(&self, _row: &Field) -> String {
        String::new()
    }

    fn enter(&self) -> Option<Enter> {
        match self.kind {
            NodeKind::Leaf => Enter::with_legend(legends::What::OPEN),
            NodeKind::New => Enter::with_legend(legends::What::ADD),
            NodeKind::Holder | NodeKind::Bare => None,
        }
    }

    fn value_keys(&self, _row: &Field, at: &KeyContext) -> Vec<KeyItem> {
        if self.kind == NodeKind::Holder {
            let binding = if at.open {
                &TreeKeys::CLOSE
            } else {
                &TreeKeys::OPEN
            };
            return vec![KeyItem::of(&TreeKeys::CLASS, binding)];
        }
        let enter = self.enter();
        enter
            .map(|enter| self.enter_key(enter.legend_word(), at))
            .into_iter()
            .collect()
    }

    fn key_outcome(
        &self,
        row: &Field,
        item: &KeyItem,
        slot_keys: Option<SlotKeys>,
    ) -> Option<KeyOutcome> {
        let is_tree_key = item.is(&TreeKeys::OPEN) || item.is(&TreeKeys::CLOSE);
        if self.kind == NodeKind::Holder && is_tree_key {
            return Some(KeyOutcome::Section);
        }
        row.value_key_outcome(item, slot_keys)
    }

    fn enter_outcome(&self, _row: &Field) -> KeyOutcome {
        match self.kind {
            NodeKind::Leaf => KeyOutcome::Across,
            NodeKind::Holder => KeyOutcome::Section,
            NodeKind::New | NodeKind::Bare => KeyOutcome::Edit(Edit::Enter),
        }
    }

    fn list_index(&self) -> Option<usize> {
        self.place
    }

    fn is_last_in_list(&self) -> bool {
        self.kind == NodeKind::New
    }

    fn is_tree_node(&self) -> bool {
        true
    }

    fn is_chosen_node(&self) -> bool {
        self.is_chosen
    }
}
