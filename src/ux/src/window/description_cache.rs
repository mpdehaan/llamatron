// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The last descriptions of a region, the page or the sidebar, each with what it was described from, so that the questions
//! every key asks of it (what the cursor is on, which actions apply) are answered from one description, built again
//! only once the set or what the region shows changes.

use std::cell::RefCell;
use std::sync::Arc;

/// While a window of settings is open, each input asks for the page in it and the page on the glass under it in turn.
const LAST_DESCRIPTIONS: usize = 2;

struct UiCachedDescription<Shown, Description> {
    revision: u64,
    shown: Shown,
    description: Arc<Description>,
}

/// The last descriptions of a region, each with the set's revision and what the region showed: the page's visit, or the
/// sidebar's mode, filter and folded groups.
pub struct UiDescriptionCache<Shown, Description> {
    newest_first: RefCell<Vec<UiCachedDescription<Shown, Description>>>,
}

impl<Shown, Description> Default for UiDescriptionCache<Shown, Description> {
    fn default() -> UiDescriptionCache<Shown, Description> {
        UiDescriptionCache { newest_first: RefCell::new(Vec::new()) }
    }
}

impl<Shown: PartialEq + Clone, Description> UiDescriptionCache<Shown, Description> {
    /// The region a set's revision and what it shows describe: a cached one where both are as it was described from, else
    /// the one built now, stored in place of the oldest.
    pub fn description(
        &self,
        revision: u64,
        shown: &Shown,
        build: impl FnOnce() -> Description,
    ) -> Arc<Description> {
        if let Some(cached) = self.cached(revision, shown) {
            return cached;
        }
        let description = Arc::new(build());
        let newest = UiCachedDescription {
            revision,
            shown: shown.clone(),
            description: Arc::clone(&description),
        };
        let mut newest_first = self.newest_first.borrow_mut();
        newest_first.insert(0, newest);
        newest_first.truncate(LAST_DESCRIPTIONS);
        description
    }

    fn cached(&self, revision: u64, shown: &Shown) -> Option<Arc<Description>> {
        let cached = self.newest_first.borrow();
        let same = cached.iter().find(|each| each.revision == revision && each.shown == *shown);
        same.map(|each| Arc::clone(&each.description))
    }
}
