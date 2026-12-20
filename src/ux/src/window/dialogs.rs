// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog the session shows over the page, as the window describes it: a dialog of its own (Help, a notice, a
//! pattern's step dialog) or the prompt waiting, by its picker or as a confirmation; and the place of it under the
//! pointer.

use llamatron_core::editing::tab_name::TabName;
use llamatron_model::commands::command::Command;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::open_dialog::{DialogSpot, OpenDialog};
use llamatron_session::prompts::{Dropdown, PromptState};

use crate::description::subwindow::{UiDropdownAnchor, UiSubwindowDescription};
use crate::subwindows::chord::chord_subwindow;
use crate::subwindows::confirmation::{confirmation_subwindow, notice_subwindow};
use crate::subwindows::dialog_tab_at;
use crate::subwindows::help::UiHelpDialog;
use crate::subwindows::keyswitch::keyswitch_subwindow;
use crate::subwindows::keyswitch_map::keyswitch_map_subwindow;
use crate::subwindows::settings_dialog::{settings_dialog_spot, settings_subwindow};
use crate::subwindows::step_dialog::step_dialog_spot;
use crate::window::input::UiPointerPress;
use crate::window::picker::{picker_row_at, UiPicker, UiPickerFrame};
use crate::window::targets::UiTargetTable;
use crate::window::UiWindow;

impl UiWindow {
    /// Whether a dialog is shown over the page: one of the session's own, or the prompt waiting's.
    pub(crate) fn has_subwindow(&self) -> bool {
        self.session.dialog().is_some() || self.session.prompt().is_some()
    }

    /// Whether the dialog shown takes an answer, YES or NO, OK or Cancel: a pattern's step dialog, or the prompt's
    /// question or box.
    pub(crate) fn has_answer(&self) -> bool {
        match self.session.dialog() {
            Some(dialog) => matches!(
                dialog,
                OpenDialog::Chord(_)
                    | OpenDialog::Keyswitch(_)
                    | OpenDialog::KeyswitchMap(_)
                    | OpenDialog::Settings(_)
            ),
            None => self.session.prompt().is_some() && self.session.picker().is_none(),
        }
    }

    /// Whether a dialog of an object's settings is shown, which takes its fields' keys before the program's commands.
    pub(crate) fn has_settings_dialog(&self) -> bool {
        matches!(self.session.dialog(), Some(OpenDialog::Settings(_)))
    }

    /// Whether a picker stands open as a dialog over the glass: the prompt's, not in a dropdown.
    pub(crate) fn has_picker_dialog(&self) -> bool {
        let prompt = self.session.prompt();
        self.session.picker().is_some() && prompt.is_some_and(|prompt| prompt.dropdown().is_none())
    }

    /// The subwindow over the page: the dialog shown, described; closed where none is.
    pub(crate) fn subwindow(&self) -> UiSubwindowDescription {
        let described = match (self.session.dialog(), self.session.prompt()) {
            (Some(OpenDialog::Help(tab)), _) => {
                self.help_lists.as_ref().map(|help| help.subwindow(*tab))
            }
            (Some(OpenDialog::Notice(notice)), _) => Some(notice_subwindow(notice)),
            (Some(OpenDialog::Chord(chord)), _) => {
                Some(chord_subwindow(chord, &self.session.document))
            }
            (Some(OpenDialog::Keyswitch(picker)), _) => Some(keyswitch_subwindow(picker)),
            (Some(OpenDialog::KeyswitchMap(map)), _) => {
                Some(keyswitch_map_subwindow(map, &self.session.document))
            }
            (Some(OpenDialog::Settings(dialog)), _) => {
                Some(settings_subwindow(dialog, &self.session.document))
            }
            (None, Some(prompt)) => self.prompt_subwindow(prompt),
            (None, None) => None,
        };
        described.unwrap_or(UiSubwindowDescription::Closed)
    }

    /// The prompt waiting described: a question under its title with its lines; a field asked by its picker, in a
    /// dropdown under what it opened from or in a dialog titled as its prompt; any other field by a box titled as its
    /// prompt, taking at most the characters its row declares. None where a dropdown's field is not shown.
    fn prompt_subwindow(&self, prompt: &PromptState) -> Option<UiSubwindowDescription> {
        let dialog = prompt.dialog();
        let Some(row) = self.session.prompted_row() else {
            return Some(confirmation_subwindow(&dialog.title, &dialog.message, prompt, None));
        };
        let title = &dialog.title;
        if row.choices.is_none() {
            return Some(confirmation_subwindow(title, &[], prompt, row.longest));
        }
        let anchor = match prompt.dropdown() {
            None => None,
            Some(Dropdown::Songs) => Some(UiDropdownAnchor::TopBarButton(Command::SongSettings)),
            Some(Dropdown::Field(name)) => {
                let table = UiTargetTable::of(self.describe_page().places());
                Some(UiDropdownAnchor::Target(table.target(&Focus::Field(name.clone()))?))
            }
            Some(Dropdown::Cell(_)) => {
                Some(UiDropdownAnchor::DrawingCursor(self.describe_page().cursor()?))
            }
        };
        let frame = anchor.map_or_else(|| UiPickerFrame::dialog(title), UiPickerFrame::Dropdown);
        Some(UiPicker::new(frame, &FieldPicker::of(&row), prompt).subwindow())
    }

    /// ESC as the session takes it, closing the topmost thing; a box it leaves keeping what it holds answered so.
    pub(crate) fn go_back(&mut self) {
        if let Some(reply) = self.session.go_back() {
            self.answer_prompt(reply);
        }
    }

    /// Open Help on a tab, over the page whose keys it lists; with any dialog shown, F1 or F3 pressed again, close it
    /// instead.
    pub(crate) fn open_or_close_help(&mut self, tab: TabName) {
        if self.has_subwindow() {
            return self.go_back();
        }
        self.help_lists = Some(UiHelpDialog::of(self));
        self.session.open_dialog(OpenDialog::Help(tab));
    }

    /// The place of the dialog shown under the pointer: a tab of its row of tabs, a row of the prompt's picker, or a
    /// place of a pattern's step dialog's drawing; none elsewhere.
    pub(in crate::window) fn dialog_spot(&self, press: &UiPointerPress) -> Option<DialogSpot> {
        if let Some(at) = dialog_tab_at(press.target) {
            return Some(DialogSpot::Tab(at));
        }
        match self.session.dialog() {
            Some(OpenDialog::Settings(dialog)) => settings_dialog_spot(dialog, press),
            Some(dialog) => step_dialog_spot(dialog, &self.session.document, press),
            None => {
                let (choices, _) = self.session.picker()?;
                picker_row_at(press.target, choices.choices.len()).map(DialogSpot::Row)
            }
        }
    }
}
