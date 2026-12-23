// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lists' edits, each through the session and one step of the set's
//! history: the sidebar's rows added, renamed, copied, deleted (as the model's Delete asks or refuses), moved and
//! sorted, its cursor kept in the list where an edit takes its row away; the Patterns mode's patterns put in a group,
//! new or not, and its groups renamed; and the songs of the songs' dropdown added, renamed, copied and deleted. An edit
//! that asks first is the model's operation, run by the session's prompt state machine.

#[cfg(test)]
mod tests;

use llamatron_core::editing::listing::ListActionKind;
use llamatron_model::addresses::listed_item::{ListedItem, COPY, DELETE};
use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::objects::generators::new_generator::ADD_GENERATOR;
use llamatron_model::objects::groove::new_groove::ADD_GROOVE;
use llamatron_model::objects::scale::new_scale::ADD_SCALE;
use llamatron_model::objects::setlist::new_song::NEW_SONG;
use llamatron_model::objects::setlist::pattern_groups::ADD_PATTERN;
use llamatron_model::pages::lists::{songs_by_name, ListGroupKind, ListRowId};
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::commands::dispatcher::KeyScope;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::prompts::{Dropdown, PromptState};

use crate::looks::lists::shown_mode;
use crate::window::targets::UiTargetTable;
use crate::window::UiWindow;

impl UiWindow {
    /// The item a list's edit acts on: the song under the songs' dropdown's cursor while it is open; else, with no
    /// other subwindow open and the keys not above the sidebar's list, the item of its row under its cursor.
    pub(in crate::window) fn listed_item(&self) -> Option<ListedItem> {
        let document = &self.session.document;
        if self.is_songs_dropdown_open() {
            let (_, cursor) = self.session.picker()?;
            return Some(ListedItem::song(songs_by_name(document.setlist()).get(cursor)?));
        }
        if self.has_subwindow() || self.key_scope() == KeyScope::AboveList {
            return None;
        }
        self.list_row_item()
    }

    /// Whether the dropdown of the set's songs is open.
    pub(in crate::window) fn is_songs_dropdown_open(&self) -> bool {
        self.session.prompt().and_then(PromptState::dropdown) == Some(&Dropdown::Songs)
    }

    /// The item of the sidebar's list's row under its cursor, wherever the keys are, which the foot's buttons act on.
    pub(in crate::window) fn list_row_item(&self) -> Option<ListedItem> {
        let document = &self.session.document;
        let sidebar = self.sidebar();
        let list = &sidebar.list;
        let row = list.rows.iter().find(|row| Some(row.target) == list.cursor)?;
        let name = row.name().to_string();
        let section = self.shown_mode().list().row_section(document.scope(), &name)?;
        Some(ListedItem::Named { section, name })
    }

    /// Whether the list's edit of a kind is offered on the item under the cursor, as the set's list offers it there.
    pub(crate) fn offers(&self, kind: ListActionKind) -> bool {
        self.offers_on(self.listed_item(), kind)
    }

    /// Whether the list's edit of a kind is offered on an item, as the set's list offers it.
    pub(in crate::window) fn offers_on(
        &self,
        item: Option<ListedItem>,
        kind: ListActionKind,
    ) -> bool {
        item.is_some_and(|item| item.actions(self.session.document.scope()).contains(&kind))
    }

    /// The item the keys are on in a list: the song under the songs' dropdown's cursor, or the sidebar's row while the
    /// keys are on its list or on its foot, whose buttons act on that row; none on the glass or the top bar.
    fn item_in_list(&self) -> Option<ListedItem> {
        let is_on_foot = self.session.navigation.region() == KeyRegion::Foot;
        let in_list =
            is_on_foot || matches!(self.key_scope(), KeyScope::SidebarList | KeyScope::Dialog);
        self.listed_item().filter(|_| in_list)
    }

    /// The item the page shown stands for, which its Rename and Delete act on.
    pub(in crate::window) fn page_item(&self) -> Option<ListedItem> {
        self.session.navigation.trail().top().item(self.session.document.scope())
    }

    /// The item a list's edit of a kind acts on where the keys are (3439): on the glass or its buttons, the page's own
    /// item of that edit; else the one the keys are on in a list.
    fn edited_item(&self, kind: ListActionKind) -> Option<ListedItem> {
        let is_on_page = self.key_scope() == KeyScope::Page
            || self.session.navigation.region() == KeyRegion::PageButtons;
        match is_on_page {
            true => self.page_edited_item(kind),
            false => self.item_in_list(),
        }
    }

    /// The page's own item a list's edit of a kind acts on: Copy the item of a page a sidebar mode's row opened, or the
    /// item chosen of a pending object's list; any other edit the item the page stands for, the song on the song's page
    /// included.
    fn page_edited_item(&self, kind: ListActionKind) -> Option<ListedItem> {
        let is_listed =
            matches!(self.page_address(), PageAddress::Item { .. } | PageAddress::Pending(_));
        let item = self.page_item();
        match kind {
            ListActionKind::Copy => item.filter(|_| is_listed),
            _ => item,
        }
    }

    /// Whether Copy copies here: the item it acts on, where the set's list copies it.
    pub(crate) fn can_copy(&self) -> bool {
        self.offers_on(self.edited_item(ListActionKind::Copy), ListActionKind::Copy)
    }

    /// Whether the page shown has its own item a list's edit of a kind acts on, so that the page's button of that edit
    /// shows.
    pub(in crate::window) fn page_offers(&self, kind: ListActionKind) -> bool {
        self.offers_on(self.page_edited_item(kind), kind)
    }

    /// Whether Delete deletes here: the item it acts on, where the set's list deletes it.
    pub(crate) fn can_delete(&self) -> bool {
        self.offers_on(self.edited_item(ListActionKind::Delete), ListActionKind::Delete)
    }

    /// The name of the set's group of patterns whose heading the sidebar's list's cursor is on while the keys are in
    /// the list, nothing open over it; none on the heading of the patterns in no group and on anything else.
    pub(crate) fn group_under_cursor(&self) -> Option<String> {
        if self.key_scope() != KeyScope::SidebarList {
            return None;
        }
        match self.sidebar_cursor_place() {
            Some(Focus::Group(ListGroupKind::Named(name))) => Some(name),
            _ => None,
        }
    }

    /// The sidebar's mode shown.
    pub(crate) fn shown_mode(&self) -> SidebarMode {
        shown_mode(self.session.navigation.sidebar())
    }

    /// Add an item to the sidebar's list, as its Add and its last row do: a scale or a groove at once, named as new;
    /// a pattern in no group, by the name asked; a generator of the kind chosen in a dialog of every kind.
    pub(crate) fn add_to_list(&mut self) {
        match self.shown_mode() {
            SidebarMode::Scales => self.run_operation(&ADD_SCALE, Request::new(Target::Song)),
            SidebarMode::Grooves => self.run_operation(&ADD_GROOVE, Request::new(Target::Song)),
            SidebarMode::Patterns => self.run_operation(&ADD_PATTERN, Request::new(Target::Song)),
            SidebarMode::Generators => {
                self.run_operation(&ADD_GENERATOR, Request::new(Target::Song));
            }
            SidebarMode::Mixers | SidebarMode::Draws => {}
        }
    }

    /// Ask a new song's name in a box on the glass, a name new to the set first, as the songs' dropdown's last row and
    /// the set's page's choice of songs do.
    pub(crate) fn add_song(&mut self) {
        self.run_operation(&NEW_SONG, Request::new(Target::Song));
    }

    /// A new item's row of the sidebar's list under its cursor, its page open.
    pub(in crate::window) fn open_new_row(&mut self, name: &str) {
        self.session.navigation.sidebar_mut().cursor = Some(Focus::Row(ListRowId::new(name)));
        let mode = self.shown_mode();
        self.open_with_keys(PageAddress::Item { mode, name: name.to_string() });
    }

    /// Run an operation of an item a list shows, or a track or a scene, such as Rename or Delete.
    pub(crate) fn run_on_listed(&mut self, operation: &'static Operation, item: ListedItem) {
        self.run_operation(operation, Request::new(self.listed_target(item)));
    }

    /// An item a list shows, or a track or a scene, as an operation acts on it, with whether the song is playing.
    pub(crate) fn listed_target(&self, item: ListedItem) -> Target {
        let is_playing = self.session.playback.transport().is_playing();
        Target::Listed { item, is_playing }
    }

    /// Copy the item Copy acts on, one of the set's under a name made from its own, the cursor going to the copy.
    pub(crate) fn copy_row(&mut self) {
        let edited = self.edited_item(ListActionKind::Copy);
        let Some(item @ (ListedItem::Named { .. } | ListedItem::Pending(_))) = edited else {
            return;
        };
        self.session.close_prompt();
        self.run_on_listed(&COPY, item);
    }

    /// Delete the item Delete acts on where the keys are: the page's own on the glass or its buttons, else in a list.
    pub(crate) fn delete_row(&mut self) {
        if let Some(item) = self.edited_item(ListActionKind::Delete) {
            self.run_on_listed(&DELETE, item);
        }
    }

    /// The places of the sidebar's list its cursor goes to where a change takes away what it is on, nearest first:
    /// the items' rows after it, then those before it, then the groups' headings after and before it; none where the
    /// cursor is on none.
    pub(in crate::window) fn sidebar_neighbours(&self) -> Vec<Focus> {
        let places: Vec<Focus> =
            self.sidebar().list.places().into_iter().map(|(_, at)| at).collect();
        let cursor = self.session.navigation.sidebar().cursor.as_ref();
        let Some(at) = cursor.and_then(|cursor| places.iter().position(|place| place == cursor))
        else {
            return Vec::new();
        };
        let nearest = places[at + 1..].iter().chain(places[..at].iter().rev());
        let (rows, headings): (Vec<&Focus>, Vec<&Focus>) =
            nearest.partition(|place| matches!(place, Focus::Row(_)));
        rows.into_iter().chain(headings).cloned().collect()
    }

    /// The sidebar's cursor kept in its list where a change took away the row or heading it stood on, such as a
    /// deletion: on the first of its neighbours the list still shows, as the arrows put it there, the keys in the
    /// sidebar going to the list; else, the list showing none of them, on the foot's Add, the keys in the sidebar
    /// going there (3401 A).
    pub(in crate::window) fn keep_sidebar_cursor(&mut self, neighbours: &[Focus]) {
        let Some(cursor) = self.session.navigation.sidebar().cursor.clone() else { return };
        let places = UiTargetTable::of(self.sidebar().list.places());
        if places.target(&cursor).is_some() {
            return;
        }
        let is_in_sidebar = self.session.navigation.region().is_in_sidebar();
        if let Some(next) = neighbours.iter().find(|place| places.target(place).is_some()) {
            if is_in_sidebar {
                self.session.navigation.give_keys(KeyRegion::List);
            }
            self.browse_sidebar(next.clone());
            return;
        }
        self.session.navigation.sidebar_mut().cursor = None;
        let add = self.bar_actions(KeyRegion::Foot).iter().position(|each| *each == Command::Add);
        if let Some(at) = add.filter(|_| is_in_sidebar) {
            self.session.navigation.set_bar_cursor(KeyRegion::Foot, at);
            self.session.navigation.give_keys(KeyRegion::Foot);
        }
    }
}
