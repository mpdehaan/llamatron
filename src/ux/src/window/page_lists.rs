// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lists a page shows on a tab: a clip's patterns, the first column of its Settings, a track's, a scene's or
//! a clip's More Generators, and a new song's sections. Each works as every other list: ENTER or a double click on a row opens what it names, `Bksp`
//! takes it out of the list, and "+ Add" or Ctrl+N adds one, each change the model's operation and one step of the set's
//! history. A clip adds a pattern it chooses among those of its track's kind, or a new one it names; More Generators
//! adds one of the set's generators; a new song adds a section like the one chosen.

use llamatron_model::addresses::listed_generators::{LIST_GENERATOR, UNLIST_GENERATOR};
use llamatron_model::addresses::listed_item::{ListedItem, DELETE};
use llamatron_model::addresses::GeneratorOwner;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::pending_items::{PendingItem, ADD_ITEM};
use llamatron_model::objects::song::clip_patterns::{ADD_TO_CLIP, REMOVE_CLIP_PATTERN};
use llamatron_model::objects::song::clipboard::ArrangePlace;
use llamatron_model::pages::page_tab::PageListKind;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::page_address::PageAddress;

use crate::description::list::UiListRow;
use crate::description::page::UiPageDescription;
use crate::window::UiWindow;

/// The list a page's tab shows: a clip's patterns, by its cell, what a track, a scene or a clip lists on its More
/// Generators tab, or the items of a pending object, by the one chosen.
enum UiPageList {
    Patterns(ArrangePlace),
    Generators(GeneratorOwner),
    Items(PendingItem),
}

impl UiPageList {
    /// The operations of the list: what its Add runs, and what `Bksp` on a row runs.
    fn operations(&self) -> (&'static Operation, &'static Operation) {
        match self {
            UiPageList::Patterns(_) => (&ADD_TO_CLIP, &REMOVE_CLIP_PATTERN),
            UiPageList::Generators(_) => (&LIST_GENERATOR, &UNLIST_GENERATOR),
            UiPageList::Items(_) => (&ADD_ITEM, &DELETE),
        }
    }

    /// The row of the list that adds to it.
    fn adding_row(&self) -> Focus {
        match self {
            UiPageList::Patterns(_) | UiPageList::Generators(_) => Focus::NewItem,
            UiPageList::Items(_) => Focus::Field(FieldId::NewItem),
        }
    }

    /// What the list's operations act on: the clip's cell, the holder of the generators, or the item chosen.
    fn into_target(self, is_playing: bool) -> Target {
        match self {
            UiPageList::Patterns(place) => Target::Arranged { place, is_playing },
            UiPageList::Generators(holder) => Target::Generators(holder),
            UiPageList::Items(item) => {
                Target::Listed { item: ListedItem::Pending(item), is_playing }
            }
        }
    }
}

impl UiWindow {
    /// The list the page's tab shows, and the place of a row of it among the items it lists, counted from 0; none on
    /// a tab of no such list.
    fn page_list(&self, place: Option<&Focus>) -> Option<(UiPageList, Option<usize>)> {
        let page = self.describe_page();
        let UiPageDescription::Details(details) = &*page else { return None };
        let rows =
            details.list().into_iter().flat_map(|list| &list.rows).filter(|row| row.is_item());
        let at = match place {
            Some(Focus::Row(row)) => row.index(rows.map(UiListRow::name)),
            _ => None,
        };
        let document = &self.session.document;
        let visit = self.session.navigation.trail().top();
        if let Some(item) = visit.item_added_to(document.scope()) {
            return Some((UiPageList::Items(item), None));
        }
        let shown = visit.shown_list(document.scope())?;
        let list = match (shown, self.page_address()) {
            (PageListKind::ClipPatterns, &PageAddress::Clip { track, scene }) => {
                UiPageList::Patterns(ArrangePlace::Cell { scene, track })
            }
            (PageListKind::Generators, address) => {
                UiPageList::Generators(address.generator_owner(document.song())?)
            }
            (PageListKind::ClipPatterns, _) => return None,
        };
        Some((list, at))
    }

    /// Whether the page's tab shows a list that an item can be added to now, by the row that adds to it.
    pub(super) fn can_add_to_page_list(&self) -> bool {
        let (_, page) = self.laid_out_page();
        let UiPageDescription::Details(details) = &*page else { return false };
        details.has_adding_row() || details.field(&FieldId::NewItem).is_some()
    }

    /// The row that adds to the page's list, pressed, or Ctrl+N, the cursor going to that row: a clip asks where its new
    /// pattern comes from; More Generators offers the generators its holder may list; a new song adds a section, the
    /// cursor then on it.
    pub(crate) fn add_on_page(&mut self) {
        let Some((list, _)) = self.page_list(None) else { return };
        self.session.navigation.trail_mut().top_mut().cursor = Some(list.adding_row());
        let (add, _) = list.operations();
        let target = list.into_target(self.session.playback.transport().is_playing());
        self.run_operation(add, Request::new(target));
    }

    /// ENTER or a double click on a row of the page's list: a clip's pattern's page opens over the clip's; a listed
    /// generator's page opens, the keys on it.
    pub(crate) fn open_listed(&mut self, place: &Focus) {
        let (Some((list, Some(at))), Focus::Row(row)) = (self.page_list(Some(place)), place) else {
            return;
        };
        match list {
            UiPageList::Patterns(_) => {
                self.open(PageAddress::pattern(row.name()));
            }
            UiPageList::Generators(holder) => {
                let Some(name) = holder.listed(self.session.document.scope()).get(at).cloned()
                else {
                    return;
                };
                self.open_with_keys(PageAddress::Item { mode: SidebarMode::Generators, name });
            }
            // An item's own columns show beside the list, so that it opens no page.
            UiPageList::Items(_) => {}
        }
    }

    /// `Bksp` on a row of the page's list: what it names taken out of the list, a clip's last pattern refused.
    pub(crate) fn remove_listed(&mut self, place: &Focus) {
        let Some((list, Some(row))) = self.page_list(Some(place)) else { return };
        let (_, remove) = list.operations();
        let list = Box::new(list.into_target(self.session.playback.transport().is_playing()));
        self.run_operation(remove, Request::new(Target::Row { list, row }));
    }
}
