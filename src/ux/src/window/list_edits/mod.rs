// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lists' edits, as the tracker's list pages make them, each through the session and one step of the set's
//! history: the sidebar's rows added, renamed, copied, deleted (refused with its uses where anything uses the item, and
//! asked first otherwise), moved and sorted; the Patterns mode's patterns put in a group, new or not, and its groups
//! renamed and copied; and the songs of the songs' dropdown added, renamed, copied and deleted. An edit that asks
//! first is the model's operation, run by the session's prompt state machine.

#[cfg(test)]
mod tests;

use llamatron_core::editing::listing::ListActionKind;
use llamatron_core::editing::refused::Refused;
use llamatron_model::addresses::listed_item::{ListedItem, DELETE, RENAME};
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::generators::registry::kinds_by_label;
use llamatron_model::objects::setlist::new_song::NEW_SONG;
use llamatron_model::objects::setlist::pattern_groups::{
    ADD_PATTERN, COPY_GROUP, PUT_IN_GROUP, RENAME_GROUP,
};
use llamatron_session::document::Document;
use llamatron_strings::text::messages::{MSG_COPIED_TO, MSG_NEW_GENERATOR_KIND_TITLE};
use llamatron_strings::text::names::{MSG_NEW_GROOVE_WORD, MSG_NEW_SCALE_WORD};
use llamatron_strings::{fill, named};

use crate::actions::UiActionScope;
use crate::description::sidebar::UiModeId;
use crate::description::status::UiStatus;
use crate::looks::lists::{
    pattern_group_place, row_section, shown_mode, shown_pattern_group, songs_by_name,
    UNGROUPED_PLACE,
};
use crate::window::cursor_place::UiCursorPlace;
use crate::window::input::UiKeyRegion;
use crate::window::page_address::UiPageAddress;
use crate::window::picker::{UiPicker, UiPickerFrame, UiPickerSubject};
use crate::window::UiWindow;

impl UiWindow {
    /// The item a list's edit acts on: the song under the songs' dropdown's cursor while it is open; else, with no
    /// other subwindow open and the keys not above the sidebar's list, the item of its row under its cursor.
    fn listed_item(&self) -> Option<ListedItem> {
        let document = &self.session.document;
        if let Some(picker) =
            self.picker.as_ref().filter(|picker| picker.subject == UiPickerSubject::Songs)
        {
            return Some(ListedItem::song(songs_by_name(document).get(picker.cursor)?));
        }
        if self.has_subwindow() || self.key_scope() == UiActionScope::Modes {
            return None;
        }
        let list = self.sidebar().list;
        let row =
            list.rows.iter().find(|row| Some(row.target) == list.cursor && !row.is_new_item)?;
        let name = row.name().to_string();
        let section = row_section(document, self.shown_mode(), &name)?;
        Some(ListedItem::Named { section, name })
    }

    /// Whether the list's edit of a kind is offered on the item under the cursor, as the set's list offers it there.
    pub(crate) fn offers(&self, kind: ListActionKind) -> bool {
        self.offers_on(self.listed_item(), kind)
    }

    /// Whether the list's edit of a kind is offered on an item, as the set's list offers it.
    fn offers_on(&self, item: Option<ListedItem>, kind: ListActionKind) -> bool {
        let Some(ListedItem::Named { section, name }) = item else {
            return false;
        };
        self.session.document.actions_on(section, &name).contains(&kind)
    }

    /// The item the keys are on in a list: the song under the songs' dropdown's cursor, or the sidebar's row while the
    /// keys are on its list; none on the glass or the top bar.
    fn item_in_list(&self) -> Option<ListedItem> {
        let scope = self.key_scope();
        let in_list = matches!(scope, UiActionScope::Sidebar | UiActionScope::Window);
        self.listed_item().filter(|_| in_list)
    }

    /// The item the page shown stands for: the current song on the set's page's Song tab, or an item's a sidebar mode
    /// lists, by its name.
    fn page_item(&self) -> Option<ListedItem> {
        let document = &self.session.document;
        match self.page_address() {
            UiPageAddress::SetFile if self.is_on_song_tab() => {
                Some(ListedItem::song(document.current_song_name()))
            }
            UiPageAddress::Item { mode, name } => {
                let section = row_section(document, *mode, name)?;
                Some(ListedItem::Named { section, name: name.clone() })
            }
            _ => None,
        }
    }

    /// The item Delete acts on: on the glass, the one the page stands for; on the sidebar's foot, where its Delete
    /// stands, the list's row's; else the one the keys are on in a list.
    fn deleted_item(&self) -> Option<ListedItem> {
        match (self.key_scope(), self.key_region) {
            (UiActionScope::Page, _) => self.page_item(),
            (_, UiKeyRegion::Foot) => self.listed_item(),
            _ => self.item_in_list(),
        }
    }

    /// Whether Copy copies here: the item the keys are on in a list, where the set's list copies it.
    pub(crate) fn can_copy(&self) -> bool {
        self.offers_on(self.item_in_list(), ListActionKind::Copy)
    }

    /// Whether Delete deletes here: the item it acts on, where the set's list deletes it.
    pub(crate) fn can_delete(&self) -> bool {
        self.offers_on(self.deleted_item(), ListActionKind::Delete)
    }

    /// Whether the sidebar's cursor is on its list's last row, the one that adds an item.
    pub(crate) fn is_on_new_row(&self) -> bool {
        let list = self.sidebar().list;
        list.rows.iter().any(|row| row.is_new_item && Some(row.target) == list.cursor)
    }

    /// Whether the sidebar's cursor is on a pattern's row of the Patterns mode.
    pub(crate) fn is_on_pattern_row(&self) -> bool {
        let item = self.listed_item();
        matches!(item, Some(ListedItem::Named { section: SetSectionWords::PATTERNS, .. }))
    }

    /// Whether the keys are on the name of the group of patterns the sidebar shows, with nothing open over it.
    pub(crate) fn is_on_group_name(&self) -> bool {
        self.key_region == UiKeyRegion::Group
            && !self.has_subwindow()
            && shown_pattern_group(&self.session.document, &self.sidebar).is_some()
    }

    /// The group of patterns the sidebar shows, where it shows one.
    pub(crate) fn shown_pattern_group(&self) -> Option<String> {
        shown_pattern_group(&self.session.document, &self.sidebar)
    }

    /// The sidebar's mode shown.
    pub(crate) fn shown_mode(&self) -> UiModeId {
        shown_mode(&self.sidebar)
    }

    /// Add an item to the sidebar's list, as its Add and its last row do: a scale or a groove at once, named as new;
    /// a pattern of the group shown, by the name asked; a generator of the kind chosen in a dialog of every kind.
    pub(crate) fn add_to_list(&mut self) {
        match self.shown_mode() {
            UiModeId::Scales => {
                self.add_named(SetSectionWords::SCALES, MSG_NEW_SCALE_WORD, Document::add_scale);
            }
            UiModeId::Grooves => {
                self.add_named(SetSectionWords::GROOVES, MSG_NEW_GROOVE_WORD, Document::add_groove);
            }
            UiModeId::Patterns => {
                let group = Target::Group(self.shown_pattern_group());
                self.run_operation(&ADD_PATTERN, Request::new(group));
            }
            UiModeId::Generators => {
                let labels =
                    kinds_by_label().into_iter().map(|kind| kind.label.to_string()).collect();
                let frame = UiPickerFrame::dialog(MSG_NEW_GENERATOR_KIND_TITLE);
                let subject = UiPickerSubject::GeneratorKind;
                self.open_picker(UiPicker::of_names(subject, frame, labels, None));
            }
            UiModeId::Mixers | UiModeId::Draws => {}
        }
    }

    /// Ask a new song's name in a box on the glass, a name new to the set first, as the songs' dropdown's last row and
    /// the set's page's choice of songs do.
    pub(crate) fn add_song(&mut self) {
        self.run_operation(&NEW_SONG, Request::new(Target::Song));
    }

    /// Add a generator of a kind, by its place among every kind, named from its label, and open its page.
    pub(crate) fn add_generator_of_kind(&mut self, at: usize) {
        let Some(kind) = kinds_by_label().get(at).copied() else {
            return;
        };
        match self.session.document.add_listed_generator(kind) {
            Ok(name) => self.show_added(&name),
            Err(problem) => self.show_refusal(problem),
        }
    }

    /// Add an item of a section named as new from a word, and open its page.
    fn add_named(
        &mut self,
        section: &str,
        word: &str,
        add: fn(&mut Document, &str) -> Result<(), Refused>,
    ) {
        let name = self.session.document.setlist().new_name(section, word);
        match add(&mut self.session.document, &name) {
            Ok(()) => self.show_added(&name),
            Err(problem) => self.show_refusal(problem),
        }
    }

    /// An item added to the sidebar's list: one step of the history, the cursor on its row and its page open.
    fn show_added(&mut self, name: &str) {
        self.record_edit();
        self.open_new_row(name);
    }

    /// A new item's row of the sidebar's list under its cursor, its page open.
    pub(in crate::window) fn open_new_row(&mut self, name: &str) {
        self.sidebar.cursor = Some(UiCursorPlace::Row(name.to_string()));
        let mode = self.shown_mode();
        self.open_with_keys(UiPageAddress::Item { mode, name: name.to_string() });
    }

    /// Rename the item under the list's cursor.
    pub(crate) fn rename_row(&mut self) {
        if let Some(item) = self.listed_item() {
            self.run_on_listed(&RENAME, item);
        }
    }

    /// Run an operation of an item a list shows, or a track or a scene, such as Rename or Delete.
    pub(crate) fn run_on_listed(&mut self, operation: &'static Operation, item: ListedItem) {
        let is_playing = self.session.transport.is_playing();
        self.run_operation(operation, Request::new(Target::Listed { item, is_playing }));
    }

    /// Copy the item the keys are on in a list under a name made from its own, the cursor going to the copy.
    pub(crate) fn copy_row(&mut self) {
        let Some(ListedItem::Named { section, name }) = self.item_in_list() else {
            return;
        };
        self.go_back_from_subwindow();
        match self.session.document.copy_named(section, &name) {
            Ok(new) => {
                self.record_edit();
                self.tell(named(MSG_COPIED_TO, &[(fill::NAME, new.as_str().into())]));
                self.sidebar.cursor = Some(UiCursorPlace::Row(new));
            }
            Err(problem) => self.show_refusal(problem),
        }
    }

    /// Delete the item Delete acts on in a list.
    pub(crate) fn delete_row(&mut self) {
        if let Some(item) = self.deleted_item() {
            self.run_on_listed(&DELETE, item);
        }
    }

    /// Choose the group of the pattern under the cursor: no group first, then each group, then a new one.
    pub(crate) fn group_row(&mut self) {
        if let Some(item) = self.listed_item() {
            self.run_on_listed(&PUT_IN_GROUP, item);
        }
    }

    /// Ask the group shown's new name.
    pub(crate) fn rename_group(&mut self) {
        self.run_on_shown_group(&RENAME_GROUP);
    }

    /// Ask the name of a copy of the group shown and of its patterns.
    pub(crate) fn copy_group(&mut self) {
        self.run_on_shown_group(&COPY_GROUP);
    }

    /// Run an operation of the group of patterns the sidebar shows, where it shows one.
    fn run_on_shown_group(&mut self, operation: &'static Operation) {
        if let Some(group) = self.shown_pattern_group() {
            self.run_operation(operation, Request::new(Target::Group(Some(group))));
        }
    }

    /// Show a group of patterns in the Patterns mode's list, where the set has it, or the patterns in no group; the
    /// cursor on a pattern's row where one is named.
    pub(in crate::window) fn show_patterns_of(
        &mut self,
        group: Option<&str>,
        pattern: Option<String>,
    ) {
        let place = match group {
            Some(group) => pattern_group_place(&self.session.document, group),
            None => Some(UNGROUPED_PLACE),
        };
        if let Some(at) = place {
            self.sidebar.show_group(at);
        }
        if let Some(pattern) = pattern {
            self.sidebar.cursor = Some(UiCursorPlace::Row(pattern));
        }
    }

    /// Close the subwindow open, where one is.
    pub(in crate::window) fn go_back_from_subwindow(&mut self) {
        if self.has_subwindow() {
            self.go_back();
        }
    }

    /// One step of the set's history, which undo takes back whole.
    pub(in crate::window) fn record_edit(&mut self) {
        self.session.document.record_edit();
    }

    /// Say what an edit did in the status.
    pub(in crate::window) fn tell(&mut self, text: String) {
        self.notice = UiStatus::new(text);
    }
}
