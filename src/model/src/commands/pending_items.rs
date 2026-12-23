// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An item of a pending object's list, such as a section of a new song: what a list does to it, each edit made on
//! a changed copy of the object, and the operation that adds one.

use llamatron_core::editing::listing::ListActionKind;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::text::window::ActionTitle;

use crate::addresses::listed_item::ListedItem;
use crate::addresses::scope::EditScope;
use crate::commands::operation::{Change, Operation, Target};
use crate::commands::outcome::Outcome;
use crate::commands::pending_object::SharedPending;
use crate::pages::page_tab::TabItemId;

/// What a list does to one of its items.
const ITEM_ACTIONS: [ListActionKind; 3] =
    [ListActionKind::Copy, ListActionKind::Move, ListActionKind::Delete];

/// An edit of an item of a pending object's list: another added after them all, like it; it copied just after
/// itself, deleted, or moved to the place of another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingItemEdit<'a> {
    Add,
    Copy,
    Delete,
    MoveOnto(&'a TabItemId),
}

/// An item that differs between the lists of two copies of a pending object: where the cursor goes to show it, and the words
/// for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedItem {
    pub item: TabItemId,
    pub words: String,
}

/// An item a tab of a pending object lists, and the object as it was when the item was reached.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingItem {
    pub object: SharedPending,
    pub item: TabItemId,
}

impl PendingItem {
    /// The item's place among those its list copies, moves and deletes; none for an item that only shows what it is of,
    /// such as the song over its sections.
    pub fn place(&self) -> Option<usize> {
        self.object.item_place(&self.item)
    }

    /// What its list does to the item.
    pub fn actions(&self) -> Vec<ListActionKind> {
        self.place().map(|_| ITEM_ACTIONS.to_vec()).unwrap_or_default()
    }

    /// The words for the item in a question, such as "section (verse 2)".
    pub(crate) fn words(&self) -> Option<String> {
        self.object.item_words(&self.item)
    }

    /// Why the item cannot be deleted; none where it can.
    pub(crate) fn deletion_refusal(&self) -> Option<ValueError> {
        self.object.item_deletion_refusal(&self.item)
    }

    /// An edit of the item, made on the object as the change under way leaves it.
    pub(crate) fn edit(
        &self,
        edited: &mut EditScope<'_>,
        edit: PendingItemEdit<'_>,
    ) -> Result<Outcome, Refused> {
        let object = edited.pending.as_ref().unwrap_or(&self.object).clone();
        let mut outcome = Outcome::default();
        let changed = object.changed(|copy| {
            outcome = copy.edit_item(&self.item, edit)?;
            Ok(())
        })?;
        edited.pending = Some(changed);
        Ok(outcome)
    }
}

/// Another item added to the list of a pending object, like the one shown; the cursor then on it.
pub static ADD_ITEM: Operation = Operation::immediate(
    ActionTitle::ADD,
    Change::Edit(|edited, request, _| match &request.target {
        Target::Listed { item: ListedItem::Pending(item), .. } => {
            item.edit(edited, PendingItemEdit::Add)
        }
        _ => Ok(Outcome::default()),
    }),
);
