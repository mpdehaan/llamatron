// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list page: a table with a cursor, a + row at the
//! bottom where the page adds, and / searching the rows by their names; a page of a section's named things adds the keys
//! that open, rename, copy, delete, move and sort the selected one.

use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::{fill, words};
use llamatron_strings::{marks, messages, named};

use crate::dialogs::rename::ask_rename;
use crate::dialogs::Answer;
use crate::dialogs::MessageDialog;
use crate::dialogs::{ConfirmDialog, OpensOn};
use crate::keybindings::{Binding, KeyClass, ListPage as Keys};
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
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::list::{ListColumn, ListTable};
use crate::widgets::viewport::Window;
use crate::widgets::Pressed;

/// The lines over the list, its headings and the blank line under them.
pub(crate) const HEADING_LINES: usize = 2;

/// A row: what it is, by its key, and its columns' text.
pub type Row = (String, Vec<String>);

/// What a list page says of itself, besides what names and places it.
pub trait Listing: Identity + 'static {
    fn columns(&self) -> &[ListColumn];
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
    fn going_to(&self) -> Option<String> {
        None
    }

    /// Add a new thing, from `A` or ENTER on the + row, saying the row the cursor goes to after, where it moves.
    fn add_new(&mut self, _app: &mut App) -> Option<String> {
        None
    }

    fn row_style(&self, _app: &App, _row: &str) -> &'static str {
        Style::PLAIN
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
}

impl<L: Listing> ListPage<L> {
    /// A row of the list, or the + row.
    fn cursor_place(&self, app: &App) -> String {
        // A search offers keys of its own, so a row found by one is a place apart from the same row otherwise.
        if self.list.is_searching() {
            return words::SEARCHING.to_string();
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
        }
    }

    /// The rows' names, as the search reads them, with how many rows there are, the + row among them.
    fn named_rows(&self, app: &App) -> (Vec<String>, usize) {
        let names = self
            .listing
            .rows(app)
            .into_iter()
            .map(|(_, cells)| cells[0].clone())
            .collect();
        (names, self.rows_with_plus(app).len())
    }

    fn bind(&self, binding: &'static Binding) -> KeyItem {
        KeyItem::of(self.listing.class(), binding)
    }

    /// The rows with the + row at the bottom where the page adds.
    fn rows_with_plus(&self, app: &App) -> Vec<Option<Row>> {
        let mut rows: Vec<Option<Row>> = self.listing.rows(app).into_iter().map(Some).collect();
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
        let rows = self.listing.rows(app);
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
        let moved_to = if item.is(&Keys::ADD) || item.is(&Keys::ADD_HERE) {
            self.listing.add_new(app)
        } else {
            self.act_own(app, item, current.as_deref())
        };
        let Some(row) = moved_to else {
            return;
        };
        let rows = self.listing.rows(app);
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
        keys
    }

    /// Do what Move mode's keys do, or a key every list of named things shares where the row under the cursor offers it,
    /// and say whether the key was one.
    fn press_shared(&mut self, app: &mut App, item: &KeyItem, key: &str) -> bool {
        if self.moving {
            self.press_moving(app, item, key);
            return true;
        }
        let Some(name) = self.current(app) else {
            return false;
        };
        let offered = self.listing.shared_keys(app, &name);
        let Some(shared) = offered.iter().find(|shared| item.is(shared.binding())) else {
            return false;
        };
        self.act_shared(app, *shared, &name);
        true
    }

    /// Do what a shared key does to the named row: Move mode picks up any row, and the rest act on a section's named
    /// thing.
    fn act_shared(&mut self, app: &mut App, shared: SharedKey, name: &str) {
        if let SharedKey::Move = shared {
            self.pick_up(app);
            return;
        }
        let Some(words) = self.listing.named() else {
            return;
        };
        match shared {
            SharedKey::Rename => self.rename(app, &words, name),
            SharedKey::Copy => self.copy(app, &words, name),
            SharedKey::Delete => self.delete(app, &words, name),
            SharedKey::Sort => self.sort(app, &words, name),
            SharedKey::Move => {}
        }
    }

    /// A key in Move mode: ENTER, ESC or M drops the row carried, and the arrows carry it.
    fn press_moving(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&Keys::DROP) {
            self.moving = false;
        } else if item.is(&Keys::CARRY) {
            self.carry(app, item.step_of(key));
        }
    }

    /// Pick up the row under the cursor in Move mode, saying so.
    fn pick_up(&mut self, app: &mut App) {
        self.moving = true;
        self.carried = false;
        self.say_moving(app);
    }

    /// Copy the named thing under the cursor, the cursor going to the copy.
    fn copy(&mut self, app: &mut App, words: &NamedWords, name: &str) {
        match app.document.copy_named(words.section, name) {
            Ok(new) => {
                app.say(&named(
                    messages::MSG_COPIED_TO,
                    &[(fill::NAME, new.as_str().into())],
                ));
                self.put_cursor_on(app, &new);
            }
            Err(problem) => app.refuse(&problem),
        }
    }

    /// Sort the list for good, the cursor staying on the thing it was on.
    fn sort(&mut self, app: &mut App, words: &NamedWords, name: &str) {
        match app.document.sort_named(words.section) {
            Ok(()) => self.put_cursor_on(app, name),
            Err(problem) => app.refuse(&problem),
        }
    }

    /// Ask for the selected thing's new name, which cannot be empty or another's.
    fn rename(&self, app: &mut App, words: &NamedWords, name: &str) {
        ask_rename(app, words.section, name, words.rename_prompt);
    }

    /// Delete the selected thing after asking, or say what still uses it.
    fn delete(&self, app: &mut App, words: &NamedWords, name: &str) {
        if let Some(refusal) = self.listing.delete_refusal(app) {
            app.refuse(refusal);
            return;
        }
        delete_after_checks(app, words.section, words.what, name);
    }

    /// Carry the picked-up row one place up or down, every carry of one move making one undo step.
    fn carry(&mut self, app: &mut App, step: Step) {
        let offset = step.offset();
        if self.listing.carries_rows() {
            if self.carried {
                app.document.continue_edit();
            }
            self.carried = true;
            let place = self.list.place();
            if self.listing.carry_row(app, place, step) {
                self.list.set_place((place as i64 + offset).max(0) as usize);
            }
            self.say_moving(app);
            return;
        }
        let (Some(words), Some(name)) = (self.listing.named(), self.current(app)) else {
            return;
        };
        let Some(own) = app
            .document
            .get_setlist()
            .items(words.section)
            .iter()
            .position(|(each, _)| *each == name)
        else {
            return;
        };
        if self.carried {
            app.document.continue_edit();
        }
        self.carried = true;
        if app.document.move_named(words.section, own, offset) {
            self.list
                .set_place((self.list.place() as i64 + offset).max(0) as usize);
        }
        self.say_moving(app);
    }

    /// Say what Move mode carries.
    fn say_moving(&self, app: &mut App) {
        let rows = self.listing.rows(app);
        let shown = rows
            .get(self.list.place())
            .map(|(_, cells)| cells[0].clone())
            .unwrap_or_default();
        let row = named(
            messages::MSG_MOVING_ROW,
            &[(fill::NAME, shown.as_str().into())],
        );
        app.say(&named(
            messages::MSG_MOVING,
            &[(fill::WHAT, row.as_str().into())],
        ));
    }

    /// Put the cursor on the row of a name.
    fn put_cursor_on(&mut self, app: &App, name: &str) {
        if let Some(place) = self
            .listing
            .rows(app)
            .iter()
            .position(|(key, _)| key == name)
        {
            self.list.set_place(place);
        }
    }

    /// The list's columns laid out across a width.
    fn table(&self, width: usize) -> ListTable<'_> {
        ListTable::across(
            self.listing.columns(),
            self.listing.name_column_width(),
            width,
        )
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
        match self.list.press(item, key, rows) {
            Pressed::Passed => self.press_listing_key(app, item),
            _ => self.show_search(app),
        }
    }
}

impl<L: Listing> ListPage<L> {
    /// The lines between the header and the status line.
    fn body_lines(&self, app: &App, width: usize, height: usize) -> Vec<Text> {
        let table = self.table(width);
        let mut lines = self.listing.lines_above(app);
        let height = height.saturating_sub(lines.len());
        lines.extend(table.heading_lines());
        let rows = self.rows_with_plus(app);
        let matches = self.matches(app);
        if matches.is_empty() {
            return lines;
        }
        let room = height.saturating_sub(HEADING_LINES).max(1);
        let cursor = self.list.place();
        let at = matches
            .iter()
            .position(|place| *place == cursor)
            .unwrap_or(0);
        let start = Window::centered_on(matches.len(), at, room).start;
        let empty = vec![String::new(); self.listing.columns().len().saturating_sub(1)];
        for place in matches.iter().skip(start).take(room) {
            let (values, style) = match &rows[*place] {
                Some((key, cells)) => (cells.clone(), self.listing.row_style(app, key)),
                None => {
                    let mut plus = vec![marks::MSG_NEW_ROW.to_string()];
                    plus.extend(empty.iter().cloned());
                    (plus, Style::PLAIN)
                }
            };
            let selected = *place == cursor;
            if selected && self.moving {
                lines.push(table.carried(&values, style));
            } else {
                lines.push(table.row(&values, style, selected));
            }
        }
        lines
    }
}

impl<L: Listing> Page for ListPage<L> {
    fn go_to_row(&mut self, app: &App, row: &str) {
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

/// Refuse to delete a named thing of a section that anything still uses, listing up to a few of the uses, and otherwise
/// ask and delete it on YES; what is the template of its words in a question, taking its name.
pub fn delete_after_checks(app: &mut App, section: &'static str, what: &str, name: &str) {
    let what = named(what, &[(fill::NAME, name.into())]);
    let uses = crate::uses::uses_of(app.document.get_setlist(), section, name);
    if !uses.is_empty() {
        let mut lines = vec![named(
            llamatron_strings::errors::ERR_STILL_USED,
            &[(fill::WHAT, what.as_str().into())],
        )];
        lines.extend(uses.iter().take(MOST_USES_SHOWN).cloned());
        if uses.len() > MOST_USES_SHOWN {
            lines.push(named(
                llamatron_strings::errors::ERR_AND_MORE,
                &[(fill::COUNT, (uses.len() - MOST_USES_SHOWN).into())],
            ));
        }
        app.show_dialog(Box::new(MessageDialog::new(
            llamatron_strings::errors::ERR_CANT_DELETE_TITLE,
            lines,
        )));
        return;
    }
    let name = name.to_string();
    let question = named(
        messages::MSG_DELETE_QUESTION,
        &[(fill::WHAT, what.as_str().into())],
    );
    let confirm = ConfirmDialog::new(&question, Vec::new(), OpensOn::Yes, Asks::ToDelete).then(
        Box::new(move |app: &mut App, _: &Answer| {
            if let Err(problem) = app.document.delete_named(section, &name) {
                app.refuse(&problem);
            }
        }),
    );
    app.show_dialog(Box::new(confirm));
}
