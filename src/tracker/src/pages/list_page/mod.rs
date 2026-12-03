// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page that shows a list in a table, with a search and a row that adds an item.

mod drawing;
mod named_things;
mod tabs;
#[cfg(test)]
mod tests;

use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::{fill, page_names, problem_keys};
use llamatron_strings::{messages, named};

pub use self::tabs::{choose_tab, chosen_tab, TabbedListPage, TabbedListing};
use crate::keybindings::{Binding, KeyClass, ListPage as Keys};
use crate::keys::shown::{in_order, KeyItem};
use crate::keys::stepping::Step;
use crate::page_core::app::App;
use crate::page_core::move_mode::MoveMode;
use crate::page_core::page::{Drawn, Identity, Keyed, Named, Page};
use crate::screen::drawing::Style;
use crate::screen::text::Text;
use crate::widgets::controls::list_cursor::{ListCursor, ListRows};
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::panels::table::TableColumn;
use crate::widgets::PressOutcome;

pub(crate) const HEADING_LINES: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub key: String,
    pub cells: Vec<String>,
}

impl Row {
    pub fn new(key: String, cells: Vec<String>) -> Row {
        Row { key, cells }
    }
}

pub trait Listing: Identity + 'static {
    fn columns(&self) -> &[TableColumn<'static>];
    fn rows(&self, app: &App) -> Vec<Row>;

    fn can_add(&self) -> bool {
        true
    }

    fn is_current(&self, _app: &App, _row: &str) -> bool {
        false
    }

    fn key_entries(&self) -> &'static [ListKeyEntry<Self>]
    where
        Self: Sized;

    fn shared_keys(&self, _app: &App, _row: &str) -> &'static [SharedKey] {
        if self.named().is_some() {
            &ALL_SHARED_KEYS
        } else {
            &[]
        }
    }

    /// Tells the key walk which rows to treat as different places.
    fn row_kind(&self, app: &App, row: &str) -> String {
        if self.is_current(app, row) {
            page_names::CURRENT_ROW
        } else {
            problem_keys::ROW
        }
        .to_string()
    }

    /// The row to move the cursor to, returned only once.
    fn requested_row(&mut self) -> Option<String> {
        None
    }

    /// Returns the row to move the cursor to, if it moves.
    fn add_new(&mut self, _app: &mut App) -> Option<String> {
        None
    }

    fn row_style(&self, _app: &App, _row: &str) -> String {
        Style::PLAIN.to_string()
    }

    fn every_row(&self, app: &App) -> Vec<Row> {
        self.rows(app)
    }

    fn lines_above(&self, _app: &App) -> Vec<Text> {
        Vec::new()
    }

    /// None if the rows are not the items of a section.
    fn named(&self) -> Option<ItemWords> {
        None
    }

    fn carries_rows(&self) -> bool {
        false
    }
    /// Returns whether the row moved.
    fn carry_row(&mut self, _app: &mut App, _place: usize, _step: Step) -> bool {
        false
    }

    fn delete_refusal(&self, _app: &App) -> Option<&'static str> {
        None
    }

    fn name_column_width(&self) -> Option<usize> {
        Some(MAX_NAME_LENGTH as usize)
    }
}

pub struct ItemWords {
    pub section: &'static str,
    pub rename_prompt: &'static str,
    pub what: &'static str,
}

pub const MAX_LISTED_USES: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CursorMark {
    Shown,
    Hidden,
}

/// A key of the page's own. The action returns the row to move the cursor to, if it moves.
pub struct ListKeyEntry<L: 'static> {
    pub binding: &'static Binding,
    pub when: fn(&L, &App, Option<&str>) -> bool,
    pub action: fn(&mut L, &mut App, Option<&str>) -> Option<String>,
}

pub fn on_item<L>(_listing: &L, _app: &App, row: Option<&str>) -> bool {
    row.is_some()
}

pub fn anywhere<L>(_listing: &L, _app: &App, _row: Option<&str>) -> bool {
    true
}

#[derive(Clone, Copy)]
pub enum SharedKey {
    Rename,
    Copy,
    Delete,
    Move,
    Sort,
}

impl SharedKey {
    fn binding(self) -> &'static Binding {
        match self {
            SharedKey::Rename => &Keys::RENAME,
            SharedKey::Copy => &Keys::COPY,
            SharedKey::Delete => &Keys::DELETE,
            SharedKey::Move => &Keys::MOVE,
            SharedKey::Sort => &Keys::SORT,
        }
    }
}

pub const ALL_SHARED_KEYS: [SharedKey; 5] = [
    SharedKey::Rename,
    SharedKey::Copy,
    SharedKey::Delete,
    SharedKey::Move,
    SharedKey::Sort,
];

pub struct ListPage<L: Listing> {
    pub listing: L,
    list: ListCursor,
    move_mode: MoveMode,
}

impl<L: Listing> ListPage<L> {
    fn cursor_place(&self, app: &App) -> String {
        // A search has different keys, so the key walk treats it as a place of its own.
        if self.list.is_searching() {
            return page_names::SEARCHING.to_string();
        }
        let Some(row) = self.current(app) else {
            return page_names::NEW_ROW_PLACE.to_string();
        };
        self.listing.row_kind(app, &row)
    }

    pub fn new(listing: L) -> ListPage<L> {
        ListPage {
            listing,
            list: ListCursor::default(),
            move_mode: MoveMode::default(),
        }
    }

    fn named_rows(&self, app: &App) -> (Vec<String>, usize) {
        let names = self
            .listed_rows(app)
            .into_iter()
            .map(|row| row.cells[0].clone())
            .collect();
        (names, self.rows_with_plus(app).len())
    }

    fn bind(&self, binding: &'static Binding) -> KeyItem {
        KeyItem::of(self.listing.class(), binding)
    }

    fn listed_rows(&self, app: &App) -> Vec<Row> {
        if self.list.is_searching() {
            self.listing.every_row(app)
        } else {
            self.listing.rows(app)
        }
    }

    fn rows_with_plus(&self, app: &App) -> Vec<Option<Row>> {
        let mut rows: Vec<Option<Row>> = self.listed_rows(app).into_iter().map(Some).collect();
        if self.listing.can_add() {
            rows.push(None);
        }
        rows
    }

    fn place(&self, _app: &App) -> usize {
        self.list.row()
    }

    fn current(&self, app: &App) -> Option<String> {
        let rows = self.listed_rows(app);
        rows.get(self.place(app)).map(|row| row.key.clone())
    }

    fn matches(&self, app: &App) -> Vec<usize> {
        let (names, count) = self.named_rows(app);
        self.list.matches(ListRows {
            names: &names,
            count,
        })
    }

    fn press_listing_key(&mut self, app: &mut App, item: &KeyItem) {
        let current = self.current(app);
        let adds = item.is(&Keys::ADD) || item.is(&Keys::ADD_HERE);
        let moved_to = if adds && self.listing.can_add() {
            self.listing.add_new(app)
        } else {
            self.act_own(app, item, current.as_deref())
        };
        let Some(row) = moved_to else {
            return;
        };
        let rows = self.listed_rows(app);
        if let Some(place) = rows.iter().position(|found| found.key == row) {
            self.list.set_row(place);
        }
    }

    fn act_own(&mut self, app: &mut App, item: &KeyItem, current: Option<&str>) -> Option<String> {
        let entries = self.listing.key_entries();
        let entry = entries.iter().find(|entry| item.is(entry.binding))?;
        if !(entry.when)(&self.listing, app, current) {
            return None;
        }
        (entry.action)(&mut self.listing, app, current)
    }

    fn show_search(&self, app: &mut App) {
        if !self.list.is_searching() {
            return;
        }
        app.say(&named(
            messages::MSG_SEARCH_STATUS,
            &[(fill::TEXT, self.list.typed().into())],
        ));
    }

    fn list_keys(&self, app: &App) -> Vec<KeyItem> {
        let mut keys = vec![self.bind(&Keys::BACK)];
        keys.extend(self.list.keys(self.listing.class()));
        if self.listing.can_add() {
            keys.push(self.bind(&Keys::ADD));
        }
        let current = self.current(app);
        for entry in self.listing.key_entries() {
            if (entry.when)(&self.listing, app, current.as_deref()) {
                keys.push(self.bind(entry.binding));
            }
        }
        if let Some(row) = &current {
            for shared in self.listing.shared_keys(app, row) {
                keys.push(self.bind(shared.binding()));
            }
        }
        keys
    }

    fn key_table_of(&self, app: &App, keys: Vec<KeyItem>) -> Vec<KeyItem> {
        let class = self.listing.class();
        if self.move_mode.is_carrying() {
            return in_order(class, vec![self.bind(&Keys::DROP), self.bind(&Keys::CARRY)]);
        }
        if self.list.is_searching() {
            return in_order(class, self.list.keys(class));
        }
        let mut table = in_order(class, keys);
        if self.listing.can_add() && self.current(app).is_none() {
            table.insert(1, self.bind(&Keys::ADD_HERE));
        }
        table.push(self.bind(&Keys::SEARCH));
        in_order(class, table)
    }

    fn on_first_row(&self, app: &App) -> bool {
        !self.list.is_searching() && self.matches(app).first() == Some(&self.list.row())
    }

    fn put_cursor_on(&mut self, app: &App, name: &str) {
        if let Some(place) = self.listed_rows(app).iter().position(|row| row.key == name) {
            self.list.set_row(place);
        }
    }
}

impl<L: Listing> Named for ListPage<L> {
    fn name(&self) -> &'static str {
        self.listing.name()
    }

    fn class(&self) -> &'static KeyClass {
        self.listing.class()
    }
}

impl<L: Listing> Keyed for ListPage<L> {
    fn lay_out(&mut self, app: &App, _screen: Size) {
        if let Some(row) = self.listing.requested_row() {
            self.put_cursor_on(app, &row);
        }
        let count = self.rows_with_plus(app).len();
        self.list.clamp_to_count(count);
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        self.list_keys(app)
    }

    fn page_key_table(&self, app: &App) -> Vec<KeyItem> {
        self.key_table_of(app, self.list_keys(app))
    }

    fn takes_text(&self) -> bool {
        self.list.is_searching()
    }

    fn type_text(&mut self, app: &mut App, character: char) {
        let (names, count) = self.named_rows(app);
        self.list.type_character(
            character,
            ListRows {
                names: &names,
                count,
            },
        );
        self.show_search(app);
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if self.press_shared(app, item, key) {
            return;
        }
        if item.is(&Keys::BACK) {
            app.go_back();
            return;
        }
        let (names, count) = self.named_rows(app);
        let rows = ListRows {
            names: &names,
            count,
        };
        match self.list.press(item, key, rows) {
            PressOutcome::NotHandled => self.press_listing_key(app, item),
            _ => self.show_search(app),
        }
    }
}

impl<L: Listing> Page for ListPage<L> {
    fn go_to_row(&mut self, app: &App, row: &str) {
        self.put_cursor_on(app, row);
    }

    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        let mut map = Map::default();
        map.mark_place(&self.cursor_place(app));
        Drawn {
            lines: self.table_lines(app, Size { width, height }, CursorMark::Shown),
            map,
        }
    }

    fn identity(&self) -> &dyn Identity {
        &self.listing
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        &mut self.listing
    }
}
