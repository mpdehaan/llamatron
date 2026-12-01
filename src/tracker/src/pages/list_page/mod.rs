// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list page: a table with a cursor, a + row at the
//! bottom where the page adds, and / searching the rows by their names; a page of a section's named things adds the keys
//! that open, rename, copy, delete, move and sort the selected one.

mod drawing;
mod named_things;
mod tabs;

use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::{fill, words};
use llamatron_strings::{messages, named};

pub use self::tabs::{choose_tab, chosen_tab};
use crate::keybindings::{
    Binding, KeyClass, ListPage as Keys, Shared as SharedBindings, TabBar as TabKeys,
};
use crate::ui::app::App;
use crate::ui::drawing::Style;
use crate::ui::keys::{in_order, KeyItem};
use crate::ui::page::{Drawn, Duration, Identity, Keyed, Page};
use crate::ui::stepping::Step;
use crate::ui::text::Text;
use crate::ui::themes::Color;
use crate::widgets::controls::list_cursor::{ListCursor, ListRows};
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::panels::table::TableColumn;
use crate::widgets::Pressed;

/// The lines over the list, its headings and the blank line under them.
pub(crate) const HEADING_LINES: usize = 2;

/// A row: what it is, by its key, and its columns' text.
pub type Row = (String, Vec<String>);

/// What a list page says of itself, besides what names and places it.
pub trait Listing: Identity + 'static {
    fn columns(&self) -> &[TableColumn<'static>];
    fn rows(&self, app: &App) -> Vec<Row>;

    /// Whether the page adds, with a + row at the bottom.
    fn can_add(&self) -> bool {
        true
    }

    /// Whether a row is the list's current item, such as the current song, a kind of place of its own.
    fn is_current(&self, _app: &App, _row: &str) -> bool {
        false
    }

    /// The page's own keys, each with the rows it is offered on and what it does there.
    fn offers(&self) -> &'static [RowOffer<Self>]
    where
        Self: Sized;

    /// Which of the keys every list of named things shares the row under the cursor offers: all of them on a section's
    /// named thing, none on a list of anything else.
    fn shared_keys(&self, _app: &App, _row: &str) -> &'static [SharedKey] {
        if self.named().is_some() {
            &EVERY_SHARED_KEY
        } else {
            &[]
        }
    }

    /// What kind of place a row is, as a walk of the program tells one row from another: the current item's row, or any
    /// other.
    fn row_place(&self, app: &App, row: &str) -> String {
        if self.is_current(app, row) {
            words::CURRENT_ROW
        } else {
            words::ROW
        }
        .to_string()
    }

    /// The row the cursor goes to when the page is next laid out, taken once, such as a thing a dialog just made.
    fn going_to(&mut self) -> Option<String> {
        None
    }

    /// Add a new thing, from `A` or ENTER on the + row, saying the row the cursor goes to after, where it moves.
    fn add_new(&mut self, _app: &mut App) -> Option<String> {
        None
    }

    fn row_style(&self, _app: &App, _row: &str) -> String {
        Style::PLAIN.to_string()
    }

    /// The labels of the page's row of tabs over its list, in order, or none for a page without one; the rows are the
    /// chosen tab's, which `chosen_tab` names.
    fn tabs(&self, _app: &App) -> Vec<String> {
        Vec::new()
    }

    /// The keys the row of tabs offers besides moving along it and into the chosen tab.
    fn tab_offers(&self) -> &'static [RowOffer<Self>]
    where
        Self: Sized,
    {
        &[]
    }

    /// Every row a search looks through: on a page of tabs, every tab's.
    fn every_row(&self, app: &App) -> Vec<Row> {
        self.rows(app)
    }

    /// The label of the tab a row is in, which a search's ENTER chooses, on a page of tabs.
    fn tab_of(&self, _app: &App, _row: &str) -> Option<String> {
        None
    }

    /// Lines the page shows over its table, such as the Open page's folder.
    fn lines_above(&self, _app: &App) -> Vec<Text> {
        Vec::new()
    }

    /// The section of the set the page lists, with the words its prompts and questions use for one of its things, where
    /// the page renames, copies, deletes, moves and sorts them as every list of named things does.
    fn named(&self) -> Option<NamedWords> {
        None
    }

    /// Whether Move mode carries the page's rows, which are not a section's named things, such as a chain's steps: carry_row
    /// moves the row at a place one place up or down, and says whether it moved.
    fn carries_rows(&self) -> bool {
        false
    }
    fn carry_row(&mut self, _app: &mut App, _place: usize, _step: Step) -> bool {
        false
    }

    /// Why the selected thing cannot be deleted at all, such as the set's last song, or None.
    fn delete_refusal(&self, _app: &App) -> Option<&'static str> {
        None
    }

    /// How wide the names' column may grow, or None for as wide as there is room.
    fn name_column_width(&self) -> Option<usize> {
        Some(MAX_NAME_LENGTH as usize)
    }
}

/// What a list of a section's named things says of them: its section, the title of the prompt that renames one, and the
/// words for one in a question, each a template taking the name.
pub struct NamedWords {
    pub section: &'static str,
    pub rename_prompt: &'static str,
    pub what: &'static str,
}

/// How many of the things that still use an item the refusal to delete it lists.
pub const MOST_USES_SHOWN: usize = 5;

/// The blank lines inside a row of tabs' box above and below the list.
const INSIDE_ABOVE: usize = 1;
const INSIDE_BELOW: usize = 1;

/// One of a list page's own keys: its binding, the rows it is offered on, and what it does to the row under the cursor,
/// None on the + row, saying the row the cursor goes to after, where it moves.
pub struct RowOffer<L: 'static> {
    pub binding: &'static Binding,
    pub on: fn(&L, &App, Option<&str>) -> bool,
    pub act: fn(&mut L, &mut App, Option<&str>) -> Option<String>,
}

/// A key offered on every row that is something, never on the + row.
pub fn on_a_thing<L>(_listing: &L, _app: &App, row: Option<&str>) -> bool {
    row.is_some()
}

/// A key offered wherever the cursor is.
pub fn anywhere<L>(_listing: &L, _app: &App, _row: Option<&str>) -> bool {
    true
}

/// A key every list of named things shares, which the list page does itself to the row under the cursor.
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

/// The keys a section's named thing offers: rename, copy, delete, move and sort.
pub const EVERY_SHARED_KEY: [SharedKey; 5] = [
    SharedKey::Rename,
    SharedKey::Copy,
    SharedKey::Delete,
    SharedKey::Move,
    SharedKey::Sort,
];

pub struct ListPage<L: Listing> {
    pub listing: L,
    /// The cursor and the search, which the list cursor widget moves and answers.
    list: ListCursor,
    /// Move mode: whether M has picked up the cursor's row, and whether it has been carried yet, so that one move is one
    /// undo step.
    moving: bool,
    carried: bool,
    /// Whether the cursor is on the row of tabs, on a page with one.
    on_tabs: bool,
}

impl<L: Listing> ListPage<L> {
    /// A row of the list, or the + row.
    fn cursor_place(&self, app: &App) -> String {
        // A search offers keys of its own, so a row found by one is a place apart from the same row otherwise.
        if self.list.is_searching() {
            return words::SEARCHING.to_string();
        }
        if self.on_tabs {
            return words::TABS.to_string();
        }
        let Some(row) = self.current(app) else {
            return words::NEW_ROW_PLACE.to_string();
        };
        self.listing.row_place(app, &row)
    }

    pub fn new(listing: L) -> ListPage<L> {
        ListPage {
            listing,
            list: ListCursor::default(),
            moving: false,
            carried: false,
            on_tabs: false,
        }
    }

    /// The rows' names, as the search reads them, with how many rows there are, the + row among them.
    fn named_rows(&self, app: &App) -> (Vec<String>, usize) {
        let names = self
            .listed_rows(app)
            .into_iter()
            .map(|(_, cells)| cells[0].clone())
            .collect();
        (names, self.rows_with_plus(app).len())
    }

    fn bind(&self, binding: &'static Binding) -> KeyItem {
        KeyItem::of(self.listing.class(), binding)
    }

    /// The rows listed: the chosen tab's, or every tab's while searching.
    fn listed_rows(&self, app: &App) -> Vec<Row> {
        if self.list.is_searching() {
            self.listing.every_row(app)
        } else {
            self.listing.rows(app)
        }
    }

    /// The rows with the + row at the bottom where the page adds.
    fn rows_with_plus(&self, app: &App) -> Vec<Option<Row>> {
        let mut rows: Vec<Option<Row>> = self.listed_rows(app).into_iter().map(Some).collect();
        if self.listing.can_add() {
            rows.push(None);
        }
        rows
    }

    fn place(&self, _app: &App) -> usize {
        self.list.place()
    }

    /// The selected row's key, or None on the + row.
    fn current(&self, app: &App) -> Option<String> {
        let rows = self.listed_rows(app);
        rows.get(self.place(app)).map(|(key, _)| key.clone())
    }

    /// The places of the rows a search keeps, or of every row and the + row when not searching.
    fn matches(&self, app: &App) -> Vec<usize> {
        let (names, count) = self.named_rows(app);
        self.list.matches(ListRows {
            names: &names,
            count,
        })
    }

    /// A key of the listing's own, or `A` or ENTER on the + row adding, the cursor following the row it names afterwards.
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
        if let Some(place) = rows.iter().position(|(found, _)| *found == row) {
            self.list.set_place(place);
        }
    }

    /// Do what the listing's own key does where the row under the cursor offers it, saying the row the cursor goes to.
    fn act_own(&mut self, app: &mut App, item: &KeyItem, current: Option<&str>) -> Option<String> {
        let offers = self.listing.offers();
        let offer = offers.iter().find(|offer| item.is(offer.binding))?;
        if !(offer.on)(&self.listing, app, current) {
            return None;
        }
        (offer.act)(&mut self.listing, app, current)
    }

    /// The status line's `/ba` while searching, saying what is typed.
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
        if self.on_tabs {
            keys.extend(self.tab_row_keys(app));
            return keys;
        }
        if self.listing.can_add() {
            keys.push(self.bind(&Keys::ADD));
        }
        let current = self.current(app);
        for offer in self.listing.offers() {
            if (offer.on)(&self.listing, app, current.as_deref()) {
                keys.push(self.bind(offer.binding));
            }
        }
        if let Some(row) = &current {
            for shared in self.listing.shared_keys(app, row) {
                keys.push(self.bind(shared.binding()));
            }
        }
        if self.has_tabs(app) {
            keys.push(self.bind(&SharedBindings::TO_TABS));
            keys.push(self.bind(&TabKeys::TAB_PAGES));
        }
        keys
    }

    /// Whether the cursor is on the first row shown, not searching.
    fn on_first_row(&self, app: &App) -> bool {
        !self.list.is_searching() && self.matches(app).first() == Some(&self.list.place())
    }

    /// A search's start or its ENTER, on a page of tabs: the cursor stays on the row it was on, which a search finds among
    /// every tab's rows and ENTER finds again in its own tab, which it chooses.
    fn follow_search(&mut self, app: &mut App, item: &KeyItem, before: Option<String>) {
        let Some(row) = before else {
            return;
        };
        if item.is(&Keys::SEARCH_KEEP) {
            if let Some(tab) = self.listing.tab_of(app, &row) {
                choose_tab(app, self.listing.name(), &tab);
            }
        } else if !item.is(&Keys::SEARCH) {
            return;
        }
        self.put_cursor_on(app, &row);
    }

    /// Put the cursor on the row of a name.
    fn put_cursor_on(&mut self, app: &App, name: &str) {
        if let Some(place) = self
            .listed_rows(app)
            .iter()
            .position(|(key, _)| key == name)
        {
            self.list.set_place(place);
        }
    }
}

impl<L: Listing> Keyed for ListPage<L> {
    /// The cursor kept on the list as rows go.
    fn lay_out(&mut self, app: &App, _screen: Size) {
        if let Some(row) = self.listing.going_to() {
            self.put_cursor_on(app, &row);
        }
        let count = self.rows_with_plus(app).len();
        self.list.kept_within(count);
    }

    fn name(&self) -> &'static str {
        self.listing.name()
    }

    fn class(&self) -> &'static KeyClass {
        self.listing.class()
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        self.list_keys(app)
    }

    fn page_key_table(&self, app: &App) -> Vec<KeyItem> {
        let class = self.listing.class();
        if self.moving {
            return in_order(class, vec![self.bind(&Keys::DROP), self.bind(&Keys::CARRY)]);
        }
        if self.list.is_searching() {
            return in_order(class, self.list.keys(class));
        }
        let mut table = in_order(class, self.list_keys(app));
        if self.listing.can_add() && self.current(app).is_none() {
            table.insert(1, self.bind(&Keys::ADD_HERE));
        }
        table.push(self.bind(&Keys::SEARCH));
        in_order(class, table)
    }

    fn takes_text(&self) -> bool {
        self.list.is_searching()
    }

    /// A character typed into the search, which keeps the rows holding what was typed.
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
        if self.on_tabs && self.press_on_tabs(app, item, key) {
            return;
        }
        let tabbed = self.has_tabs(app);
        if tabbed && !self.list.is_searching() && self.press_under_tabs(app, item, key) {
            return;
        }
        if self.press_shared(app, item, key) {
            return;
        }
        if item.is(&Keys::BACK) {
            app.go_back();
            return;
        }
        // The cursor and the search answer their own keys; the rest are the listing's.
        let (names, count) = self.named_rows(app);
        let rows = ListRows {
            names: &names,
            count,
        };
        let before = self.current(app);
        match self.list.press(item, key, rows) {
            Pressed::Passed => self.press_listing_key(app, item),
            _ => self.show_search(app),
        }
        if tabbed {
            self.follow_search(app, item, before);
        }
    }
}

impl<L: Listing> Page for ListPage<L> {
    fn go_to_row(&mut self, app: &App, row: &str) {
        self.on_tabs = false;
        self.put_cursor_on(app, row);
    }

    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        self.listing.follow_renames(renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        self.listing.still_exists(app)
    }

    fn caption(&self, app: &App) -> String {
        self.listing.caption(app).unwrap_or_else(|| {
            self.listing
                .crumbs(app)
                .last()
                .map(|crumb| crumb.to_uppercase())
                .unwrap_or_default()
        })
    }

    /// The body's lines; the page reports nothing it drew, so the map is empty.
    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        let mut map = Map::default();
        map.mark_place(&self.cursor_place(app));
        Drawn {
            lines: self.body_lines(app, width, height),
            map,
        }
    }

    fn crumbs(&self, app: &App) -> Vec<String> {
        self.listing.crumbs(app)
    }

    fn theme(&self) -> Option<Color> {
        self.listing.theme()
    }

    fn duration(&self, app: &App) -> Duration {
        self.listing.duration(app)
    }
}
