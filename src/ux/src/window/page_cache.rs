// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page last described, stored with what it was described from, so that the many questions every key asks of the
//! page shown (what the cursor is on, which actions apply) are answered from one description, built again only once
//! the set or the visit changes.

use std::cell::RefCell;
use std::sync::Arc;

use crate::description::page::UiPageDescription;
use crate::window::page_trail::UiPageVisit;

/// The page last described, with the set's revision and the visit it was described from.
#[derive(Default)]
pub struct UiPageCache {
    last: RefCell<Option<(u64, UiPageVisit, Arc<UiPageDescription>)>>,
}

impl UiPageCache {
    /// The page a set's revision and a visit describe: the last one where both are as it was described from, else the
    /// one built now, stored in its place.
    pub fn page(
        &self,
        revision: u64,
        visit: &UiPageVisit,
        build: impl FnOnce() -> UiPageDescription,
    ) -> Arc<UiPageDescription> {
        if let Some((at, seen, page)) = self.last.borrow().as_ref() {
            if *at == revision && seen == visit {
                return Arc::clone(page);
            }
        }
        let page = Arc::new(build());
        *self.last.borrow_mut() = Some((revision, visit.clone(), Arc::clone(&page)));
        page
    }
}
