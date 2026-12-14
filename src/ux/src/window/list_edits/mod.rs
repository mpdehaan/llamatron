// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lists' edits, as the tracker's list pages make them, each through the session and one step of the set's
//! history: the sidebar's rows added, renamed, copied, deleted (refused with its uses where anything uses the item, and
//! asked first otherwise), moved and sorted; the Patterns mode's patterns put in a group, new or not, and its groups
//! renamed, copied and taken apart; and the songs of the songs' dropdown added, renamed, copied and deleted. A
//! question opens over the glass as the window's confirmation, YES doing the edit with the name in its box.

#[cfg(test)]
mod tests;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::listing::ListActionKind;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::naming::{copy_name, name_refusal, new_name, MAX_NAME_LENGTH};
use llamatron_model::objects::pattern::GROUP;
use llamatron_model::objects::track_type::TrackType;
use llamatron_session::document::list_edits::{generator_kinds, Deletion, ItemWords};
use llamatron_session::document::patterns::{BlankPattern, NEW_PATTERN_SCALE_LENGTH};
use llamatron_session::document::Document;
use llamatron_strings::text::errors::ERR_CANT_DELETE_TITLE;
use llamatron_strings::text::labels::MSG_NEW_GROUP_BUTTON;
use llamatron_strings::text::messages::{
    MSG_COPIED_TO, MSG_COPY_GROUP_TITLE, MSG_GROUP_COPIED, MSG_GROUP_TITLE, MSG_MOVING,
    MSG_MOVING_ROW, MSG_NEW_GENERATOR_KIND_TITLE, MSG_NEW_GROUP_PROMPT, MSG_NEW_PATTERN_PROMPT,
    MSG_NEW_SONG_PROMPT, MSG_RENAME_GROUP_PROMPT, MSG_UNGROUP_QUESTION, MSG_UNGROUP_TITLE,
};
use llamatron_strings::text::names::{
    MSG_NEW_GROOVE_WORD, MSG_NEW_GROUP_WORD, MSG_NEW_PATTERN_WORD, MSG_NEW_SCALE_WORD,
    MSG_NEW_SONG_WORD,
};
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{fill, named};

use crate::actions::UiActionScope;
use crate::description::sidebar::UiModeId;
use crate::description::status::UiStatus;
use crate::keys::chords::UiKeyChord;
use crate::keys::constants::UP;
use crate::looks::lists::{
    pattern_group_place, row_section, shown_mode, shown_pattern_group, songs_by_name,
    UNGROUPED_PLACE,
};
use crate::subwindows::confirmation::UiConfirmation;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::input::UiKeyRegion;
use crate::window::page_address::UiPageAddress;
use crate::window::picker::{UiPicker, UiPickerFrame, UiPickerSubject};
use crate::window::questions::UiQuestion;
use crate::window::UiWindow;

/// An edit of a list a dialog asks before, done when it is answered YES: an item deleted; an item renamed, a pattern
/// added to a group or to none, a group of patterns made for a pattern, a group renamed or copied, each by the name in
/// the dialog's box; or every pattern taken out of a group.
#[derive(Clone, Debug, PartialEq)]
pub enum UiListEdit {
    Delete { section: &'static str, name: String },
    Rename { section: &'static str, name: String },
    AddPattern { group: Option<String> },
    NewGroup { pattern: String },
    RenameGroup { group: String },
    CopyGroup { group: String },
    Ungroup { group: String },
}

impl UiListEdit {
    /// The title of the action the edit is.
    pub fn title(&self) -> &'static str {
        match self {
            UiListEdit::Delete { .. } => ActionTitle::DELETE,
            UiListEdit::Rename { .. } => ActionTitle::RENAME,
            UiListEdit::AddPattern { .. } => ActionTitle::ADD,
            UiListEdit::NewGroup { .. } => ActionTitle::GROUP,
            UiListEdit::RenameGroup { .. } => ActionTitle::RENAME_GROUP,
            UiListEdit::CopyGroup { .. } => ActionTitle::COPY_GROUP,
            UiListEdit::Ungroup { .. } => ActionTitle::UNGROUP,
        }
    }
}

/// An item a list's edit acts on: its section of the set and its name.
struct UiListedItem {
    section: &'static str,
    name: String,
}

/// A row picked up by Move, and whether it has moved yet, so that all its moves are one step of the history.
pub struct UiCarriedRow {
    has_moved: bool,
}

/// Why a name typed for a thing cannot be taken, none where it can.
fn refusal_of_name(name: &str, taken: &[String]) -> Option<String> {
    name_refusal(name, usize::try_from(MAX_NAME_LENGTH).unwrap_or_default(), taken)
}

impl UiWindow {
    /// The item a list's edit acts on: the song under the songs' dropdown's cursor while it is open; else, with no
    /// other subwindow open and the keys not above the sidebar's list, the item of its row under its cursor.
    fn listed_item(&self) -> Option<UiListedItem> {
        let document = &self.session.document;
        if let Some(picker) =
            self.picker.as_ref().filter(|picker| picker.subject == UiPickerSubject::Songs)
        {
            let name = songs_by_name(document).get(picker.cursor)?.clone();
            return Some(UiListedItem { section: SetSectionWords::SONGS, name });
        }
        if self.has_subwindow() || self.key_scope() == UiActionScope::Modes {
            return None;
        }
        let list = self.sidebar().list;
        let row =
            list.rows.iter().find(|row| Some(row.target) == list.cursor && !row.is_new_item)?;
        let name = row.name().to_string();
        let section = row_section(document, self.shown_mode(), &name)?;
        Some(UiListedItem { section, name })
    }

    /// Whether the list's edit of a kind is offered on the item under the cursor, as the set's list offers it there;
    /// none while a row is carried.
    pub(crate) fn offers(&self, kind: ListActionKind) -> bool {
        self.offers_on(self.listed_item(), kind)
    }

    /// Whether the list's edit of a kind is offered on an item, as the set's list offers it; none while a row is
    /// carried.
    fn offers_on(&self, item: Option<UiListedItem>, kind: ListActionKind) -> bool {
        let item = item.filter(|_| !self.is_carrying());
        let offered = item.map(|item| self.session.document.actions_on(item.section, &item.name));
        offered.is_some_and(|offered| offered.contains(&kind))
    }

    /// The item the keys are on in a list: the song under the songs' dropdown's cursor, or the sidebar's row while the
    /// keys are on its list; none on the glass or the top bar.
    fn item_in_list(&self) -> Option<UiListedItem> {
        let scope = self.key_scope();
        let in_list = matches!(scope, UiActionScope::Sidebar | UiActionScope::Window);
        self.listed_item().filter(|_| in_list)
    }

    /// The item the page shown stands for: the current song on the set's page's Song tab, or an item's a sidebar mode
    /// lists, by its name.
    fn page_item(&self) -> Option<UiListedItem> {
        let document = &self.session.document;
        match self.page_address() {
            UiPageAddress::SetFile if self.is_on_song_tab() => {
                let name = document.current_song_name().to_string();
                Some(UiListedItem { section: SetSectionWords::SONGS, name })
            }
            UiPageAddress::Item { mode, name } => {
                let section = row_section(document, *mode, name)?;
                Some(UiListedItem { section, name: name.clone() })
            }
            _ => None,
        }
    }

    /// The item Delete acts on: on the glass, the one the page stands for; on the sidebar's foot, where its Delete
    /// stands, the list's row's; else the one the keys are on in a list.
    fn deleted_item(&self) -> Option<UiListedItem> {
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
        let item = if self.is_carrying() { None } else { self.listed_item() };
        item.is_some_and(|item| item.section == SetSectionWords::PATTERNS)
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

    pub(crate) fn is_carrying(&self) -> bool {
        self.carried.is_some()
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
                let name =
                    self.session.document.new_name(SetSectionWords::PATTERNS, MSG_NEW_PATTERN_WORD);
                let edit = UiListEdit::AddPattern { group: self.shown_pattern_group() };
                self.ask(UiConfirmation::of_edit(
                    MSG_NEW_PATTERN_PROMPT,
                    Vec::new(),
                    Some(name),
                    edit,
                ));
            }
            UiModeId::Generators => {
                let labels =
                    generator_kinds().into_iter().map(|kind| kind.label.to_string()).collect();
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
        let name = self.session.document.new_name(SetSectionWords::SONGS, MSG_NEW_SONG_WORD);
        let asked =
            UiConfirmation::of_question(UiQuestion::NewSong, MSG_NEW_SONG_PROMPT, Vec::new());
        self.ask(asked.with_text(name));
    }

    /// Add a song of a typed name and turn to it; refused where the name is empty, too long or the set's already.
    pub(crate) fn add_named_song(&mut self, name: &str) {
        let taken = self.session.document.names_taken(SetSectionWords::SONGS);
        if let Some(refusal) = refusal_of_name(name, &taken) {
            return self.refuse(refusal);
        }
        match self.session.document.add_song(name) {
            Ok(()) => {
                self.record_edit();
                self.turn_to_song(name);
            }
            Err(problem) => self.refuse(problem),
        }
    }

    /// Add a generator of a kind, by its place among every kind, named from its label, and open its page.
    pub(crate) fn add_generator_of_kind(&mut self, at: usize) {
        let Some(kind) = generator_kinds().get(at).copied() else {
            return;
        };
        match self.session.document.add_listed_generator(&kind) {
            Ok(name) => self.show_added(&name),
            Err(problem) => self.refuse(problem),
        }
    }

    /// Add an item of a section named as new from a word, and open its page.
    fn add_named(
        &mut self,
        section: &str,
        word: &str,
        add: fn(&mut Document, &str) -> Result<(), String>,
    ) {
        let name = self.session.document.new_name(section, word);
        match add(&mut self.session.document, &name) {
            Ok(()) => self.show_added(&name),
            Err(problem) => self.refuse(problem),
        }
    }

    /// An item added to the sidebar's list: one step of the history, the cursor on its row and its page open.
    fn show_added(&mut self, name: &str) {
        self.record_edit();
        self.sidebar.cursor = Some(UiCursorPlace::Row(name.to_string()));
        let mode = self.shown_mode();
        self.open_with_keys(UiPageAddress::Item { mode, name: name.to_string() });
    }

    /// Ask the item's new name, its own in the box first.
    pub(crate) fn rename_row(&mut self) {
        let Some(item) = self.listed_item() else {
            return;
        };
        let title = named(
            &ItemWords::of(item.section).rename_prompt,
            &[(fill::NAME, item.name.as_str().into())],
        );
        let text = Some(item.name.clone());
        let edit = UiListEdit::Rename { section: item.section, name: item.name };
        self.ask(UiConfirmation::of_edit(&title, Vec::new(), text, edit));
    }

    /// Copy the item the keys are on in a list under a name made from its own, the cursor going to the copy.
    pub(crate) fn copy_row(&mut self) {
        let Some(item) = self.item_in_list() else {
            return;
        };
        self.go_back_from_subwindow();
        match self.session.document.copy_named(item.section, &item.name) {
            Ok(new) => {
                self.record_edit();
                self.tell(named(MSG_COPIED_TO, &[(fill::NAME, new.as_str().into())]));
                self.sidebar.cursor = Some(UiCursorPlace::Row(new));
            }
            Err(problem) => self.refuse(problem),
        }
    }

    /// Delete the item Delete acts on once asked; where the set refuses it, the status says why, and where things still
    /// use it, a dialog lists them.
    pub(crate) fn delete_row(&mut self) {
        let Some(item) = self.deleted_item() else {
            return;
        };
        match self.session.document.deletion(&ItemWords::of(item.section), &item.name) {
            Deletion::Refused(refusal) => self.refuse(refusal),
            Deletion::StillUsed(lines) => {
                self.go_back_from_subwindow();
                self.open_subwindow(UiConfirmation::refusal(ERR_CANT_DELETE_TITLE, &lines));
            }
            Deletion::Asked { question, lines } => {
                let edit = UiListEdit::Delete { section: item.section, name: item.name };
                self.ask(UiConfirmation::of_edit(&question, lines, None, edit));
            }
        }
    }

    /// Sort the section of the item under the cursor for good, by name.
    pub(crate) fn sort_list(&mut self) {
        let Some(item) = self.listed_item() else {
            return;
        };
        match self.session.document.sort_named(item.section) {
            Ok(()) => self.record_edit(),
            Err(problem) => self.refuse(problem),
        }
    }

    /// Pick up the row under the cursor, which the arrows then carry.
    pub(crate) fn pick_up_row(&mut self) {
        let Some(item) = self.listed_item() else {
            return;
        };
        self.carried = Some(UiCarriedRow { has_moved: false });
        self.tell_moving(&item.name);
    }

    /// Carry the row picked up past the row above it, by Up, or below it, by Down; every move after the first joins the
    /// first's step of the history.
    pub(crate) fn carry_row(&mut self, key: Option<&UiKeyChord>) {
        let Some(item) = self.listed_item() else {
            return;
        };
        let is_up = key.is_some_and(|key| key.name == UP);
        let has_moved = self.carried.as_ref().is_some_and(|carried| carried.has_moved);
        let neighbour = self.neighbour(&item.name, is_up);
        let document = &mut self.session.document;
        let is_moved = neighbour
            .is_some_and(|neighbour| document.move_past(item.section, &item.name, &neighbour));
        if is_moved {
            if has_moved {
                document.continue_edit();
            }
            self.record_edit();
            self.carried = Some(UiCarriedRow { has_moved: true });
        }
        self.tell_moving(&item.name);
    }

    /// The name of the sidebar's row above a row, or below it, where it has one.
    fn neighbour(&self, name: &str, is_up: bool) -> Option<String> {
        let rows = self.sidebar().list.rows;
        let names: Vec<&str> =
            rows.iter().filter(|row| !row.is_new_item).map(|row| row.name()).collect();
        let at = names.iter().position(|each| *each == name)?;
        let next = if is_up { at.checked_sub(1) } else { Some(at + 1) };
        next.and_then(|next| names.get(next)).map(|each| (*each).to_string())
    }

    /// Drop the row carried where it is.
    pub(crate) fn drop_row(&mut self) {
        self.carried = None;
    }

    /// Open the dialog choosing the group of the pattern under the cursor: each group, then a new one.
    pub(crate) fn group_row(&mut self) {
        let Some(item) = self.listed_item() else {
            return;
        };
        let groups = self.session.document.pattern_groups();
        let pattern = self.session.document.setlist().pattern(&item.name);
        let group = pattern.and_then(|pattern| pattern.own(&GROUP));
        let current = groups.iter().position(|each| Some(each) == group.as_ref());
        let rows = [groups, vec![MSG_NEW_GROUP_BUTTON.to_string()]].concat();
        let frame = UiPickerFrame::dialog(MSG_GROUP_TITLE);
        let subject = UiPickerSubject::PatternGroup(item.name);
        self.open_picker(UiPicker::of_names(subject, frame, rows, current));
    }

    /// Put a pattern in the group chosen by its place among the groups, or, past them, in a new group by the name asked.
    pub(crate) fn put_in_group(&mut self, pattern: String, at: usize) {
        let groups = self.session.document.pattern_groups();
        match groups.get(at) {
            Some(group) => self.group_pattern(&pattern, group),
            None => {
                let name = new_name(MSG_NEW_GROUP_WORD, &groups);
                let edit = UiListEdit::NewGroup { pattern };
                self.ask(UiConfirmation::of_edit(
                    MSG_NEW_GROUP_PROMPT,
                    Vec::new(),
                    Some(name),
                    edit,
                ));
            }
        }
    }

    /// Put a pattern in a group, the list showing the group with the cursor on the pattern.
    fn group_pattern(&mut self, pattern: &str, group: &str) {
        self.session.document.group_pattern(pattern, group);
        self.record_edit();
        self.show_pattern_group(group);
        self.sidebar.cursor = Some(UiCursorPlace::Row(pattern.to_string()));
    }

    /// Ask whether to take every pattern out of the group shown.
    pub(crate) fn ungroup_shown(&mut self) {
        let Some(group) = self.shown_pattern_group() else {
            return;
        };
        let title = named(MSG_UNGROUP_TITLE, &[(fill::NAME, group.as_str().into())]);
        let lines = vec![MSG_UNGROUP_QUESTION.to_string()];
        self.ask(UiConfirmation::of_edit(&title, lines, None, UiListEdit::Ungroup { group }));
    }

    /// Ask the group shown's new name, its own in the box first.
    pub(crate) fn rename_group(&mut self) {
        let Some(group) = self.shown_pattern_group() else {
            return;
        };
        let title = named(MSG_RENAME_GROUP_PROMPT, &[(fill::NAME, group.as_str().into())]);
        let text = Some(group.clone());
        self.ask(UiConfirmation::of_edit(
            &title,
            Vec::new(),
            text,
            UiListEdit::RenameGroup { group },
        ));
    }

    /// Ask the name of a copy of the group shown and of its patterns, a name made from its own in the box first.
    pub(crate) fn copy_group(&mut self) {
        let Some(group) = self.shown_pattern_group() else {
            return;
        };
        let title = named(MSG_COPY_GROUP_TITLE, &[(fill::NAME, group.as_str().into())]);
        let text = Some(copy_name(&group, &self.session.document.pattern_groups()));
        self.ask(UiConfirmation::of_edit(
            &title,
            Vec::new(),
            text,
            UiListEdit::CopyGroup { group },
        ));
    }

    /// Do a list's edit answered YES, with the name typed in its dialog's box; a name that cannot be taken is refused
    /// in the status, and nothing changes.
    pub(crate) fn make_list_edit(&mut self, edit: UiListEdit, text: Option<&str>) {
        let typed = text.unwrap_or_default().trim().to_string();
        let document = &self.session.document;
        let groups = document.pattern_groups();
        let others = |taken: Vec<String>, own: &str| {
            taken.into_iter().filter(|each| each != own).collect::<Vec<_>>()
        };
        let refusal = match &edit {
            UiListEdit::Rename { name, .. } | UiListEdit::RenameGroup { group: name }
                if typed == *name =>
            {
                return
            }
            // A rename's name is refused by the set's own rename.
            UiListEdit::Rename { .. } => None,
            UiListEdit::AddPattern { .. } => {
                refusal_of_name(&typed, &document.names_taken(SetSectionWords::PATTERNS))
            }
            UiListEdit::RenameGroup { group } => refusal_of_name(&typed, &others(groups, group)),
            UiListEdit::NewGroup { .. } | UiListEdit::CopyGroup { .. } => {
                refusal_of_name(&typed, &groups)
            }
            UiListEdit::Delete { .. } | UiListEdit::Ungroup { .. } => None,
        };
        if let Some(refusal) = refusal {
            return self.refuse(refusal);
        }
        let made = self.make_checked_edit(edit, &typed);
        if let Err(problem) = made {
            self.refuse(problem);
        }
    }

    /// Do a list's edit whose name, where it has one, has been checked.
    fn make_checked_edit(&mut self, edit: UiListEdit, typed: &str) -> Result<(), String> {
        let document = &mut self.session.document;
        match edit {
            UiListEdit::Delete { section, name } => {
                let page = self.page_item();
                self.session.document.delete_named(section, &name)?;
                self.record_edit();
                if page.is_some_and(|page| page.section == section && page.name == name) {
                    self.go_back();
                }
            }
            UiListEdit::Rename { section, name } => {
                document.rename_named(section, &name, typed)?;
                self.record_edit();
                self.sidebar.cursor = Some(UiCursorPlace::Row(typed.to_string()));
            }
            UiListEdit::AddPattern { group } => {
                let steps = document.new_pattern_steps();
                let scale_length = Some(NEW_PATTERN_SCALE_LENGTH);
                let blank = BlankPattern {
                    name: typed,
                    steps,
                    group: group.as_deref(),
                    kind: TrackType::Normal,
                    scale_length,
                };
                document.add_blank_pattern(&blank)?;
                self.show_added(typed);
            }
            UiListEdit::NewGroup { pattern } => self.group_pattern(&pattern, typed),
            UiListEdit::RenameGroup { group } => {
                document.rename_pattern_group(&group, typed);
                self.record_edit();
                self.show_pattern_group(typed);
            }
            UiListEdit::CopyGroup { group } => {
                document.copy_pattern_group(&group, typed)?;
                self.record_edit();
                self.tell(named(MSG_GROUP_COPIED, &[(fill::NAME, typed.into())]));
                self.show_pattern_group(typed);
            }
            UiListEdit::Ungroup { group } => {
                document.ungroup_patterns(&group);
                self.record_edit();
                self.sidebar.show_group(UNGROUPED_PLACE);
            }
        }
        Ok(())
    }

    /// Show a group of patterns in the Patterns mode's list, where the set has it.
    fn show_pattern_group(&mut self, group: &str) {
        if let Some(at) = pattern_group_place(&self.session.document, group) {
            self.sidebar.show_group(at);
        }
    }

    /// Ask before an edit, over whatever subwindow stands open, which closes.
    fn ask(&mut self, confirmation: UiConfirmation) {
        self.go_back_from_subwindow();
        self.confirm(confirmation);
    }

    /// Close the subwindow open, where one is.
    fn go_back_from_subwindow(&mut self) {
        if self.has_subwindow() {
            self.go_back();
        }
    }

    /// One step of the set's history, which undo takes back whole.
    pub(in crate::window) fn record_edit(&mut self) {
        self.session.document.record_edit();
    }

    /// Say in the status that a row is being carried.
    fn tell_moving(&mut self, name: &str) {
        let row = named(MSG_MOVING_ROW, &[(fill::NAME, name.into())]);
        self.tell(named(MSG_MOVING, &[(fill::WHAT, row.as_str().into())]));
    }

    /// Say what an edit did in the status.
    pub(in crate::window) fn tell(&mut self, text: String) {
        self.notice = UiStatus::new(text);
    }

    /// Say why an edit was refused in the status, lit.
    pub(in crate::window) fn refuse(&mut self, text: String) {
        self.notice = UiStatus::from_refusal(text);
    }
}
