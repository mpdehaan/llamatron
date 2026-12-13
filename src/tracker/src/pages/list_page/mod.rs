// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page that shows a list in a table, with a search and a row that adds an item.

mod drawing;
mod named_things;
mod tabs;
#[cfg(test)]
mod tests;

use llamatron_core::editing::listing::ListActionKind;
use llamatron_model::constants::problem_keys;
use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_model::objects::setlist::Setlist;
use llamatron_session::drawing::geometry::Size;
use llamatron_session::drawing::map::Map;
use llamatron_session::drawing::Styles;
use llamatron_strings::messages;

pub(crate) use self::tabs::{choose_tab, chosen_tab, TabbedListPage, TabbedListing};
use crate::constants::pages;
use crate::keybindings::{Binding, KeyClass, ListPage as Keys};
use crate::keys::shown::{in_order, KeyItem};
use crate::keys::stepping::StepWay;
use crate::page_core::move_mode::MoveMode;
use crate::page_core::page::{
    legend_lines, HasKeyClass, Identity, Keyed, LegendCount, Page, PageImage,
};
use crate::prelude::*;
use crate::widgets::controls::list_cursor::{ListCursor, ListRows};
use crate::widgets::panels::table::TableColumn;
use crate::widgets::PressOutcome;

pub(crate) const HEADING_LINES: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ListRow {
    pub(crate) key: String,
    pub(crate) cells: Vec<String>,
}

impl ListRow {
    pub(crate) fn new(key: String, cells: Vec<String>) -> ListRow {
        ListRow { key, cells }
    }
}

pub(crate) trait ListPageContent: Identity + 'static {
    fn columns(&self) -> &[TableColumn<'static>];
    fn rows(&self, app: &App) -> Vec<ListRow>;

    /// Whether the list ends in a row that adds an item: for the set's items, as their section says, a list of several
    /// sections adding to every one; always for places in a list the page holds; never for files.
    fn can_add(&self) -> bool {
        match self.row_source() {
            RowSource::SetItems => {
                self.named().is_none_or(|words| Setlist::offers(words.section, ListActionKind::Add))
            }
            RowSource::Places => true,
            RowSource::Files => false,
        }
    }

    fn is_current(&self, _app: &App, _row: &str) -> bool {
        false
    }

    fn key_entries(&self) -> &'static [ListKeyEntry<Self>]
    where
        Self: Sized;

    /// The actions the list offers on a row: on the set's item, those the set offers on it; on a place in a list the
    /// page holds, the move; on a file, none.
    fn shared_keys(&self, app: &App, row: &str) -> Vec<ListActionKind> {
        match self.row_source() {
            RowSource::SetItems => self
                .words_of(app, row)
                .map_or(Vec::new(), |words| app.session.document.actions_on(words.section, row)),
            RowSource::Places => vec![ListActionKind::Move],
            RowSource::Files => Vec::new(),
        }
    }

    /// Tells the key walk which rows to treat as different places.
    fn row_kind(&self, app: &App, row: &str) -> String {
        if self.is_current(app, row) { pages::CURRENT_ROW } else { problem_keys::ROW }.to_string()
    }

    /// Returns the row to move the cursor to, if it moves.
    fn add_new(&mut self, _app: &mut App) -> Option<String> {
        None
    }

    fn row_style(&self, _app: &App, _row: &str) -> String {
        Styles::PLAIN.to_string()
    }

    fn every_row(&self, app: &App) -> Vec<ListRow> {
        self.rows(app)
    }

    fn lines_above(&self, _app: &App) -> Vec<Text> {
        Vec::new()
    }

    /// None if the rows are not the items of one section.
    fn named(&self) -> Option<ItemWords> {
        None
    }

    /// The words of a row's item: the list's own, unless its rows are the items of several sections.
    fn words_of(&self, _app: &App, _row: &str) -> Option<ItemWords> {
        self.named()
    }

    fn row_source(&self) -> RowSource {
        RowSource::SetItems
    }
    /// Returns whether the row moved.
    fn carry_row(&mut self, _app: &mut App, _place: usize, _step: StepWay) -> bool {
        false
    }

    fn name_column_width(&self) -> Option<usize> {
        Some(MAX_NAME_LENGTH as usize)
    }
}

/// What a list page's rows are, which says what the list can do to them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowSource {
    /// Items of the set's sections, which the set says what may be done to.
    SetItems,
    /// Places in a list the page holds in order, as a chain's steps are: it adds at the end and carries a row by place.
    Places,
    /// Files of a folder, which the list only opens.
    Files,
}

/// The section of a list's items, the prompt that renames one and the words for one, each text filling in its name.
pub(crate) struct ItemWords {
    pub(crate) section: &'static str,
    pub(crate) rename_prompt: String,
    pub(crate) what: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CursorMark {
    Shown,
    Hidden,
}

/// A key of the page's own. The action returns the row to move the cursor to, if it moves.
pub(crate) struct ListKeyEntry<L: 'static> {
    pub(crate) binding: &'static Binding,
    pub(crate) when: fn(&L, &App, Option<&str>) -> bool,
    pub(crate) action: fn(&mut L, &mut App, Option<&str>) -> Option<String>,
}

pub(crate) fn on_item<L>(_listing: &L, _app: &App, row: Option<&str>) -> bool {
    row.is_some()
}

pub(crate) fn anywhere<L>(_listing: &L, _app: &App, _row: Option<&str>) -> bool {
    true
}

/// The key that asks a list for an action.
fn binding_of(action: ListActionKind) -> &'static Binding {
    match action {
        ListActionKind::Add => &Keys::ADD,
        ListActionKind::Rename => &Keys::RENAME,
        ListActionKind::Copy => &Keys::COPY,
        ListActionKind::Delete => &Keys::DELETE,
        ListActionKind::Move => &Keys::MOVE,
        ListActionKind::Sort => &Keys::SORT,
    }
}

pub(crate) struct ListPage<L: ListPageContent> {
    pub(crate) listing: L,
    list: ListCursor,
    move_mode: MoveMode,
    /// The most lines the legend takes with the cursor on any row, kept for it.
    legend_lines: usize,
    /// What the legend's lines were counted for, so that they are counted again only when it changes.
    legend_counted: Option<LegendCount>,
}

/// The most lines the legend of a page holding a list takes with the list's cursor on any of its rows, the cursor left
/// where it was.
fn longest_legend<P: Page, L: ListPageContent>(
    page: &mut P,
    list: fn(&mut P) -> &mut ListPage<L>,
    app: &App,
    count: LegendCount,
) -> usize {
    let held = list(page).list.row();
    let mut most = 0;
    for row in 0..count.places {
        list(page).list.set_row(row);
        most = most.max(legend_lines(&*page, app, count.width));
    }
    list(page).list.set_row(held);
    most
}

impl<L: ListPageContent> ListPage<L> {
    fn cursor_place(&self, app: &App) -> String {
        // A search has different keys, so the key walk treats it as a place of its own.
        if self.list.is_searching() {
            return pages::SEARCHING.to_string();
        }
        let Some(row) = self.current(app) else {
            return pages::NEW_ROW_PLACE.to_string();
        };
        self.listing.row_kind(app, &row)
    }

    pub(crate) fn new(listing: L) -> ListPage<L> {
        ListPage {
            listing,
            list: ListCursor::default(),
            move_mode: MoveMode::default(),
            legend_lines: 0,
            legend_counted: None,
        }
    }

    /// Puts the cursor back inside the list's rows, and gives what the legend's lines would now be counted for.
    fn clamp_cursor(&mut self, app: &App, width: usize) -> LegendCount {
        let rows = self.rows_with_plus(app).len();
        self.list.clamp_to_count(rows);
        LegendCount { width, revision: app.session.document.revision(), places: rows }
    }

    fn named_rows(&self, app: &App) -> (Vec<String>, usize) {
        let names = self.listed_rows(app).into_iter().map(|row| row.cells[0].clone()).collect();
        (names, self.rows_with_plus(app).len())
    }

    fn bind(&self, binding: &'static Binding) -> KeyItem {
        KeyItem::of(self.listing.class(), binding)
    }

    fn listed_rows(&self, app: &App) -> Vec<ListRow> {
        if self.list.is_searching() {
            self.listing.every_row(app)
        } else {
            self.listing.rows(app)
        }
    }

    fn rows_with_plus(&self, app: &App) -> Vec<Option<ListRow>> {
        let mut rows: Vec<Option<ListRow>> = self.listed_rows(app).into_iter().map(Some).collect();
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
        self.list.matches(ListRows { names: &names, count })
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
        app.say(&named(messages::MSG_SEARCH_STATUS, &[(fill::TEXT, self.list.typed().into())]));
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
            for action in self.listing.shared_keys(app, row) {
                keys.push(self.bind(binding_of(action)));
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

impl<L: ListPageContent> HasKeyClass for ListPage<L> {
    fn name(&self) -> &'static str {
        self.listing.name()
    }

    fn class(&self) -> &'static KeyClass {
        self.listing.class()
    }
}

impl<L: ListPageContent> Keyed for ListPage<L> {
    fn lay_out(&mut self, app: &App, screen: Size) {
        let count = self.clamp_cursor(app, screen.width);
        if self.legend_counted != Some(count) {
            self.legend_lines = longest_legend(self, |page| page, app, count);
            self.legend_counted = Some(count);
        }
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
        self.list.type_character(character, ListRows { names: &names, count });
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
        let rows = ListRows { names: &names, count };
        match self.list.press(item, key, rows) {
            PressOutcome::NotHandled => self.press_listing_key(app, item),
            _ => self.show_search(app),
        }
    }
}

impl<L: ListPageContent> Page for ListPage<L> {
    fn go_to_row(&mut self, app: &App, row: &str) {
        self.put_cursor_on(app, row);
    }

    fn drawn(&self, app: &App, width: usize, height: usize) -> PageImage {
        let mut map = Map::default();
        map.mark_place(&self.cursor_place(app));
        PageImage { lines: self.table_lines(app, Size { width, height }, CursorMark::Shown), map }
    }

    fn reserved_legend_lines(&self) -> usize {
        self.legend_lines
    }

    fn identity(&self) -> &dyn Identity {
        &self.listing
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        &mut self.listing
    }
}
