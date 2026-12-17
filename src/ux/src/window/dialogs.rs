// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog open over the page, the session's, as the window describes it and carries to the session the keys,
//! clicks and text that reach it: a picker, Help, the prompt's confirmation, a notice, and a pattern's step dialog.

use llamatron_core::editing::control::TextArea;
use llamatron_core::editing::tab_name::TabName;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::Target;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::objects::pattern::step_rows::WRITE_STEP;
use llamatron_model::pages::lists::songs_by_name;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::KeyRegion;
use llamatron_session::open_dialog::{
    AnswerButton, Confirmation, OpenDialog, OpenPicker, PickerSubject,
};
use llamatron_session::prompts::{PromptState, Reply};
use llamatron_strings::text::window::MSG_WINDOW_ADD_ROW;

use crate::description::page::UiPageDescription;
use crate::description::subwindow::{UiDropdownAnchor, UiSubwindowDescription};
use crate::looks::lists::group_picker;
use crate::subwindows::chord::chord_subwindow;
use crate::subwindows::confirmation::{notice_subwindow, stepped_answer, UiConfirmation};
use crate::subwindows::help::{help_tab_at, stepped_help_tab, UiHelpDialog};
use crate::subwindows::keyswitch::keyswitch_subwindow;
use crate::subwindows::step_dialog::click_step_dialog;
use crate::window::field_edit::typed_prompt;
use crate::window::input::{UiPointerPress, UiTextEntry};
use crate::window::page_moves::field_choices;
use crate::window::picker::{UiPicker, UiPickerFrame};
use crate::window::targets::UiTargetTable;
use crate::window::UiWindow;

impl UiWindow {
    /// Whether a dialog is open over the page.
    pub(crate) fn has_subwindow(&self) -> bool {
        self.session.dialog().is_some()
    }

    /// The subwindow over the page: the dialog open, described; closed where none is.
    pub(crate) fn subwindow(&self) -> UiSubwindowDescription {
        let described = match self.session.dialog() {
            None => None,
            Some(OpenDialog::Picker(open)) => self.picker(open).map(|picker| picker.subwindow()),
            Some(OpenDialog::Help(tab)) => {
                self.help_lists.as_ref().map(|help| help.subwindow(*tab))
            }
            Some(OpenDialog::Confirmation(confirmation)) => {
                let text = self.session.prompt().and_then(PromptState::text);
                self.confirmation(confirmation).map(|described| described.subwindow(text))
            }
            Some(OpenDialog::Notice(notice)) => Some(notice_subwindow(notice)),
            Some(OpenDialog::Chord(chord)) => Some(chord_subwindow(chord, &self.session.document)),
            Some(OpenDialog::Keyswitch(picker)) => Some(keyswitch_subwindow(picker)),
        };
        described.unwrap_or(UiSubwindowDescription::Closed)
    }

    /// The picker the session has open, described: its rows from what it chooses, its cursor the session's; none where
    /// what it chooses is gone.
    fn picker(&self, open: &OpenPicker) -> Option<UiPicker> {
        let picker = match open.subject() {
            PickerSubject::SidebarGroup => {
                group_picker(&self.session.document, self.session.navigation.sidebar())
            }
            PickerSubject::Songs => self.songs_picker(),
            PickerSubject::Field(name) => self.field_picker(name)?,
            PickerSubject::Prompt => self.prompt_picker()?,
        };
        Some(picker.at_cursor(open.cursor()))
    }

    /// The picker of the set's songs under the song's button, by name in the order of the alphabet whatever their
    /// letters' case, the current one current, and last the row that adds a song.
    fn songs_picker(&self) -> UiPicker {
        let songs = songs_by_name(self.session.document.setlist());
        let current = self.session.document.current_song_name();
        let current = songs.iter().position(|name| name == current);
        let rows = [songs, vec![MSG_WINDOW_ADD_ROW.to_string()]].concat();
        let anchor = UiDropdownAnchor::TopBarButton(Command::SongSettings);
        UiPicker::of_names(PickerSubject::Songs, UiPickerFrame::Dropdown(anchor), rows, current)
    }

    /// The picker of a choice field of the page shown, under the field; none where the page shows no such field.
    pub(in crate::window) fn field_picker(&self, name: &FieldId) -> Option<UiPicker> {
        let page = self.describe_page();
        let UiPageDescription::Details(details) = &*page else { return None };
        let anchor = UiTargetTable::of(page.places()).target(&Focus::Field(name.clone()))?;
        let choices = field_choices(details, name)?;
        Some(UiPicker::of_field(PickerSubject::Field(name.clone()), anchor, choices))
    }

    /// The prompt waiting asked by its field's choices, in a dialog over the glass titled as its prompt, in the tabs
    /// its choice stands in, marked where it is current.
    pub(in crate::window) fn prompt_picker(&self) -> Option<UiPicker> {
        let state = self.session.prompt()?;
        let row = self.session.prompted_row()?;
        let (title, _) = typed_prompt(&row, self.session.document.setlist());
        let picker = UiPicker::asking_field(&title, &FieldPicker::of(&row), state.marks_current());
        Some(picker.in_tabs(state.dialog().choice_tabs().to_vec()))
    }

    /// The prompt waiting asked in a confirmation: a question under its title with its lines; a field by a box titled
    /// as its prompt, in its area, taking at most the characters its row declares.
    fn confirmation(&self, confirmation: &Confirmation) -> Option<UiConfirmation> {
        let dialog = self.session.prompt()?.dialog();
        let cursor = confirmation.cursor();
        let Some(row) = self.session.prompted_row() else {
            return Some(UiConfirmation::new(&dialog.title, dialog.message.clone(), cursor));
        };
        let (title, _) = typed_prompt(&row, self.session.document.setlist());
        let described = UiConfirmation::new(&title, Vec::new(), cursor);
        Some(described.in_area(confirmation.area()).taking_at_most(row.longest))
    }

    /// Open a picker over the page, the only dialog, its cursor where the picker starts it.
    pub(crate) fn open_picker(&mut self, picker: UiPicker) {
        let open = OpenPicker::new(picker.subject, picker.cursor);
        self.session.open_dialog(OpenDialog::Picker(open));
    }

    /// Open the picker of the set's songs under the song's button.
    pub(crate) fn open_songs_picker(&mut self) {
        self.open_picker(self.songs_picker());
    }

    /// Ask the prompt waiting in a dialog over the page, the only one, its box in an area where it has one.
    pub(crate) fn confirm(&mut self, area: Option<TextArea>) {
        self.session.open_dialog(OpenDialog::Confirmation(Confirmation::new(area)));
    }

    /// Open Help on a tab, over the page whose keys it lists; with any dialog open, F1 or F3 pressed again, close it
    /// instead.
    pub(crate) fn open_or_close_help(&mut self, tab: TabName) {
        if self.has_subwindow() {
            self.go_back();
            return;
        }
        self.help_lists = Some(UiHelpDialog::of(self));
        self.session.open_dialog(OpenDialog::Help(tab));
    }

    /// Whether a dialog open takes an answer, YES or NO, OK or Cancel.
    pub(crate) fn has_answer(&self) -> bool {
        self.session.has_step_dialog()
            || matches!(self.session.dialog(), Some(OpenDialog::Confirmation(_)))
    }

    /// Whether a picker stands open as a dialog over the glass: the prompt's.
    pub(crate) fn has_picker_dialog(&self) -> bool {
        self.session.picker().is_some_and(|picker| *picker.subject() == PickerSubject::Prompt)
    }

    /// Close the dialog open, where one is.
    pub(in crate::window) fn go_back_from_subwindow(&mut self) {
        if self.has_subwindow() {
            self.go_back();
        }
    }

    /// Close the topmost thing, one layer at a time: a dialog, then the page on top, never Arrange; on the Chord
    /// dialog, its fly-out first.
    pub(crate) fn go_back(&mut self) {
        if self.session.dialog().is_some() {
            self.session.step_back_in_dialog();
        } else {
            self.session.navigation.close_page();
        }
    }

    /// ESC or Cancel: the topmost thing closed, as going back closes it; where it showed the prompt the session waits on,
    /// the prompt is refused, so that nothing waits on it.
    pub(crate) fn escape(&mut self) {
        if self.session.dialog().is_some() {
            self.session.refuse_dialog();
        } else {
            self.go_back();
        }
    }

    /// Answer the dialog open, which closes: a pattern's step dialog makes its edit; on a confirmation YES answers the
    /// prompt the session waits on, or stores the value typed in a field's box.
    pub(crate) fn answer(&mut self, answer: AnswerButton) {
        if self.session.has_step_dialog() {
            if let Some(write) = self.session.answer_step_dialog(answer) {
                self.run_on_cell(&WRITE_STEP, Target::Step(write));
            }
            return;
        }
        if !matches!(self.session.dialog(), Some(OpenDialog::Confirmation(_))) {
            return;
        }
        self.session.close_dialog();
        match answer {
            AnswerButton::No => self.session.close_prompt(),
            AnswerButton::Yes => self.answer_prompt(Reply::Yes),
        }
    }

    /// Choose the row under the open picker's cursor, as ENTER does.
    pub(crate) fn choose_under_picker_cursor(&mut self) {
        let row = self.session.picker().map(OpenPicker::cursor).unwrap_or_default();
        self.choose_in_picker(row);
    }

    /// Choose a picker's row, the picker closed: a group of the sidebar's list is shown; a song is loaded, Arrange shown
    /// on it, and the last row adds a song and turns to it; the prompt's answer is chosen; a field's value is chosen.
    pub(crate) fn choose_in_picker(&mut self, row: usize) {
        let Some(subject) = self.session.picker().map(|picker| picker.subject().clone()) else {
            return;
        };
        self.session.close_dialog();
        match subject {
            PickerSubject::SidebarGroup => {
                self.session.navigation.give_keys(KeyRegion::List);
                self.session.navigation.sidebar_mut().show_group(row);
            }
            PickerSubject::Field(name) => self.choose_for_field(&name, row),
            PickerSubject::Songs if row < songs_by_name(self.session.document.setlist()).len() => {
                self.load_song(row);
            }
            PickerSubject::Songs => self.add_song(),
            PickerSubject::Prompt => self.choose_in_prompt(row),
        }
    }

    /// A key in the dialog open: on a pattern's step dialog, its own; on a confirmation, Left and Right move its cursor
    /// and ENTER answers with the button under it; on Help, the keys that show another tab; on a picker, Up and Down
    /// move its cursor, the tab keys show another of its tabs, and ENTER chooses the row under it; nothing in a notice.
    pub(in crate::window) fn press_in_subwindow(&mut self, key: Key) {
        if self.session.has_step_dialog() {
            if let Some(answer) = self.session.press_in_step_dialog(key) {
                self.answer(answer);
            }
            return;
        }
        let Some(dialog) = self.session.dialog().cloned() else { return };
        match dialog {
            OpenDialog::Confirmation(confirmation) if key == Key::Enter => {
                self.answer(confirmation.cursor());
            }
            OpenDialog::Confirmation(_) => {
                if let Some(button) = stepped_answer(key) {
                    self.session.move_answer_cursor(button);
                }
            }
            OpenDialog::Help(shown) => {
                if let Some(tab) = stepped_help_tab(key, shown) {
                    self.session.show_help_tab(tab);
                }
            }
            OpenDialog::Picker(open) if key == Key::Enter => self.choose_in_picker(open.cursor()),
            OpenDialog::Picker(open) => {
                if let Some(row) = self.picker(&open).and_then(|picker| picker.moved_cursor(key)) {
                    self.session.move_picker_cursor(row);
                }
            }
            OpenDialog::Notice(_) | OpenDialog::Chord(_) | OpenDialog::Keyswitch(_) => {}
        }
    }

    /// A click with the main button on the picker open: on one of its tabs it shows that tab, on one of its rows it
    /// chooses that row, anywhere else it closes the picker and does nothing more.
    pub(in crate::window) fn click_in_picker(&mut self, open: &OpenPicker, press: &UiPointerPress) {
        let picker = self.picker(open);
        if let Some(row) = picker.as_ref().and_then(|picker| picker.tab_start_at(press.target)) {
            self.session.move_picker_cursor(row);
        } else if let Some(row) = picker.as_ref().and_then(|picker| picker.row_of(press.target)) {
            self.choose_in_picker(row);
        } else {
            self.go_back();
        }
    }

    /// A click with the main button while a dialog other than a picker is open: on what the dialog takes, its drawing
    /// or its tabs, it acts there; anywhere else it closes the dialog as ESC does, as a click on the glass round it does
    /// (2559).
    pub(in crate::window) fn click_in_dialog(&mut self, press: &UiPointerPress) {
        let is_taken = if self.session.has_step_dialog() {
            click_step_dialog(&mut self.session, press)
        } else if let Some(OpenDialog::Help(_)) = self.session.dialog() {
            let tab = help_tab_at(press.target);
            if let Some(tab) = tab {
                self.session.show_help_tab(tab);
            }
            tab.is_some()
        } else {
            false
        };
        if !is_taken {
            self.escape();
        }
    }

    /// Text typed or pasted into the box of the confirmation open, such as Save As's file name, cut to as many
    /// characters as the box takes; nothing where it was not the box's.
    pub(in crate::window) fn type_in_confirmation(&mut self, entry: UiTextEntry) {
        let Some(OpenDialog::Confirmation(confirmation)) = self.session.dialog() else {
            return;
        };
        let typed = self
            .confirmation(confirmation)
            .and_then(|described| described.typed(entry.target, entry.text));
        if let Some(text) = typed {
            self.session.type_in_box(text);
        }
    }
}
