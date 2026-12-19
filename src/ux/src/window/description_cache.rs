// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A region last described, the page or the sidebar, stored with what it was described from, so that the many questions
//! every key asks of it (what the cursor is on, which actions apply) are answered from one description, built again
//! only once the set or what the region shows changes.

use std::cell::RefCell;
use std::sync::Arc;

/// A region last described, with the set's revision and what the region showed: the page's visit, or the sidebar's
/// mode, filter and folded groups.
pub struct UiDescriptionCache<Shown, Description> {
    last: RefCell<Option<(u64, Shown, Arc<Description>)>>,
}

impl<Shown, Description> Default for UiDescriptionCache<Shown, Description> {
    fn default() -> UiDescriptionCache<Shown, Description> {
        UiDescriptionCache { last: RefCell::new(None) }
    }
}

impl<Shown: PartialEq + Clone, Description> UiDescriptionCache<Shown, Description> {
    /// The region a set's revision and what it shows describe: the last one where both are as it was described from,
    /// else the one built now, stored in its place.
    pub fn description(
        &self,
        revision: u64,
        shown: &Shown,
        build: impl FnOnce() -> Description,
    ) -> Arc<Description> {
        if let Some((at, seen, described)) = self.last.borrow().as_ref() {
            if *at == revision && seen == shown {
                return Arc::clone(described);
            }
        }
        let described = Arc::new(build());
        *self.last.borrow_mut() = Some((revision, shown.clone(), Arc::clone(&described)));
        described
    }
}
