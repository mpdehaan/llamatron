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
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::naming::{copy_name, name_refusal, new_name, MAX_NAME_LENGTH};
use llamatron_model::objects::pattern::GROUP;
use llamatron_model::objects::track_type::TrackType;
use llamatron_session::document::list_edits::{generator_kinds, rename_prompt, Deletion};
use llamatron_session::document::patterns::{BlankPattern, NEW_PATTERN_SCALE_LENGTH};
use llamatron_session::document::Document;
use llamatron_strings::text::errors::ERR_CANT_DELETE_TITLE;
use llamatron_strings::text::labels::MSG_NEW_GROUP_BUTTON;
use llamatron_strings::text::messages::{
    MSG_COPIED_TO, MSG_COPY_GROUP_TITLE, MSG_GROUP_COPIED, MSG_GROUP_TITLE,
    MSG_NEW_GENERATOR_KIND_TITLE, MSG_NEW_GROUP_PROMPT, MSG_NEW_PATTERN_PROMPT,
    MSG_NEW_SONG_PROMPT, MSG_RENAME_GROUP_PROMPT,
};
use llamatron_strings::text::names::{
    MSG_NEW_GROOVE_WORD, MSG_NEW_GROUP_WORD, MSG_NEW_PATTERN_WORD, MSG_NEW_SCALE_WORD,
    MSG_NEW_SONG_WORD,
};
use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_NO_GROUP};
use llamatron_strings::{fill, named};

use crate::actions::UiActionScope;
use crate::description::sidebar::UiModeId;
use crate::description::status::UiStatus;
use crate::looks::lists::{
    pattern_group_place, row_section, shown_mode, shown_pattern_group, songs_by_name,
    UNGROUPED_PLACE,
};
use crate::subwindows::confirmation::UiConfirmation;
use crate::window::arrange_edits::header_of;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::field_edit::refusal_text;
use crate::window::input::UiKeyRegion;
use crate::window::page_address::UiPageAddress;
use crate::window::picker::{UiPicker, UiPickerFrame, UiPickerSubject};
use crate::window::questions::UiQuestion;
use crate::window::UiWindow;

/// An edit of a list a dialog asks before, done when it is answered YES: a pattern added to a group or to none, a
/// group of patterns made for a pattern, a group renamed or copied, each by the name in the dialog's box.
#[derive(Clone, Debug, PartialEq)]
pub enum UiListEdit {
    AddPattern { group: Option<String> },
    NewGroup { pattern: String },
    RenameGroup { group: String },
    CopyGroup { group: String },
}

impl UiListEdit {
    /// The title of the action the edit is.
    pub fn title(&self) -> &'static str {
        match self {
            UiListEdit::AddPattern { .. } => ActionTitle::ADD,
            UiListEdit::NewGroup { .. } => ActionTitle::GROUP,
            UiListEdit::RenameGroup { .. } => ActionTitle::RENAME_GROUP,
            UiListEdit::CopyGroup { .. } => ActionTitle::COPY_GROUP,
        }
    }
}

/// Why a name typed for a thing cannot be taken, none where it can.
fn refusal_of_name(name: &str, taken: &[String]) -> Option<String> {
    name_refusal(name, usize::try_from(MAX_NAME_LENGTH).unwrap_or_default(), taken)
}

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
                let name = self
                    .session
                    .document
                    .setlist()
                    .new_name(SetSectionWords::PATTERNS, MSG_NEW_PATTERN_WORD);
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
        let name =
            self.session.document.setlist().new_name(SetSectionWords::SONGS, MSG_NEW_SONG_WORD);
        let asked =
            UiConfirmation::of_question(UiQuestion::NewSong, MSG_NEW_SONG_PROMPT, Vec::new());
        self.ask(asked.with_text(name));
    }

    /// Add a song of a typed name and turn to it; refused where the name is empty, too long or the set's already.
    pub(crate) fn add_named_song(&mut self, name: &str) {
        let taken = self.session.document.setlist().names_taken(SetSectionWords::SONGS);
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
        let name = self.session.document.setlist().new_name(section, word);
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

    /// Ask the new name of the item under the list's cursor.
    pub(crate) fn rename_row(&mut self) {
        if let Some(item) = self.listed_item() {
            self.ask_new_name(item);
        }
    }

    /// Ask an item's new name, its own in the box first, the title naming it as a person sees it.
    pub(crate) fn ask_new_name(&mut self, item: ListedItem) {
        let scope = self.session.document.scope();
        let (Some(shown), Some(own)) = (item.shown_name(scope), item.own_name(scope)) else {
            return;
        };
        let title = rename_prompt(&item, &shown);
        let asked = UiConfirmation::of_question(UiQuestion::Rename(item), &title, Vec::new());
        self.ask(asked.with_text(own));
    }

    /// Rename an item by the name typed, the cursor on it: a list's row, or a track's or a scene's header; refused in
    /// the status where its name is; nothing for the name it has.
    pub(crate) fn rename_item(&mut self, item: &ListedItem, new: &str) {
        match self.session.document.rename(item, new) {
            Ok(false) => {}
            Ok(true) => match header_of(item) {
                Some(header) => self.finish_edit(Some(header)),
                None => {
                    self.record_edit();
                    self.sidebar.cursor = Some(UiCursorPlace::Row(new.to_string()));
                }
            },
            Err(refusal) => self.refuse(refusal_text(&refusal)),
        }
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
            Err(problem) => self.refuse(problem),
        }
    }

    /// Ask before deleting the item Delete acts on in a list.
    pub(crate) fn delete_row(&mut self) {
        if let Some(item) = self.deleted_item() {
            self.ask_delete(item);
        }
    }

    /// Ask before deleting an item; where the set refuses it, the status says why, and where it cannot go for reasons
    /// it lists, such as the things still using it or a scene's being the song's last, a dialog lists them.
    pub(crate) fn ask_delete(&mut self, item: ListedItem) {
        let is_playing = self.session.transport.is_playing();
        match self.session.document.deletion(&item, is_playing) {
            Deletion::Refused(refusal) => self.refuse(refusal),
            Deletion::Explained(lines) => {
                self.go_back_from_subwindow();
                self.open_subwindow(UiConfirmation::refusal(ERR_CANT_DELETE_TITLE, &lines));
            }
            Deletion::Asked { question, lines } => {
                self.ask(UiConfirmation::of_question(UiQuestion::Delete(item), &question, lines));
            }
        }
    }

    /// Delete an item answered YES: a list's row, its page closing where it is shown; or a track or a scene, the cursor
    /// on the header now at its place.
    pub(crate) fn delete_item(&mut self, item: &ListedItem) {
        let tracks = self.tracks_shown();
        let page = self.page_item();
        let at = match item {
            ListedItem::Track(track) => tracks.iter().position(|id| id == track),
            ListedItem::Scene(scene) => self.scene_index(*scene),
            ListedItem::Named { .. } => None,
        };
        if let Err(refusal) = self.session.document.delete(item) {
            return self.refuse(refusal_text(&refusal));
        }
        let at = at.unwrap_or_default();
        match item {
            ListedItem::Track(_) => self.finish_edit(Some(self.track_header_near(at))),
            ListedItem::Scene(_) => self.finish_edit(Some(self.scene_header_near(at))),
            ListedItem::Named { .. } => {
                self.record_edit();
                if page.as_ref() == Some(item) {
                    self.go_back();
                }
            }
        }
    }

    /// Open the dialog choosing the group of the pattern under the cursor: no group first, then each group, then a new
    /// one.
    pub(crate) fn group_row(&mut self) {
        let Some(ListedItem::Named { name, .. }) = self.listed_item() else {
            return;
        };
        let groups = self.session.document.pattern_groups();
        let pattern = self.session.document.setlist().pattern(&name);
        let group = pattern.and_then(|pattern| pattern.own(&GROUP));
        let current =
            groups.iter().position(|each| Some(each) == group.as_ref()).map_or(0, |at| at + 1);
        let rows =
            [vec![MSG_WINDOW_NO_GROUP.to_string()], groups, vec![MSG_NEW_GROUP_BUTTON.to_string()]]
                .concat();
        let frame = UiPickerFrame::dialog(MSG_GROUP_TITLE);
        let subject = UiPickerSubject::PatternGroup(name);
        self.open_picker(UiPicker::of_names(subject, frame, rows, Some(current)));
    }

    /// Take a pattern out of its group, as the dialog's first row does, or put it in the group chosen by its place among
    /// the groups after it, or, past them, in a new group by the name asked.
    pub(crate) fn put_in_group(&mut self, pattern: String, row: usize) {
        let Some(at) = row.checked_sub(1) else {
            return self.ungroup_pattern(&pattern);
        };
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

    /// Take a pattern out of its group, the list showing the patterns in no group with the cursor on it.
    fn ungroup_pattern(&mut self, pattern: &str) {
        self.session.document.ungroup_pattern(pattern);
        self.record_edit();
        self.sidebar.show_group(UNGROUPED_PLACE);
        self.sidebar.cursor = Some(UiCursorPlace::Row(pattern.to_string()));
    }

    /// Put a pattern in a group, the list showing the group with the cursor on the pattern.
    fn group_pattern(&mut self, pattern: &str, group: &str) {
        self.session.document.group_pattern(pattern, group);
        self.record_edit();
        self.show_pattern_group(group);
        self.sidebar.cursor = Some(UiCursorPlace::Row(pattern.to_string()));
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
            UiListEdit::RenameGroup { group } if typed == *group => return,
            UiListEdit::AddPattern { .. } => {
                refusal_of_name(&typed, &document.setlist().names_taken(SetSectionWords::PATTERNS))
            }
            UiListEdit::RenameGroup { group } => refusal_of_name(&typed, &others(groups, group)),
            UiListEdit::NewGroup { .. } | UiListEdit::CopyGroup { .. } => {
                refusal_of_name(&typed, &groups)
            }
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

    /// Say what an edit did in the status.
    pub(in crate::window) fn tell(&mut self, text: String) {
        self.notice = UiStatus::new(text);
    }

    /// Say why an edit was refused in the status, lit.
    pub(in crate::window) fn refuse(&mut self, text: String) {
        self.notice = UiStatus::from_refusal(text);
    }
}
