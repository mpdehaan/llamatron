// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog the session shows over the page, as the window describes it: a dialog of its own (Help, a notice, a window
//! of settings) or the prompt waiting, by its picker or as a confirmation; the place of it under the pointer; and a
//! press outside a window of settings.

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
use crate::subwindows::files::{folder_spot, folder_subwindow};
use crate::subwindows::help::UiHelpDialog;
use crate::subwindows::keyswitch::keyswitch_subwindow;
use crate::subwindows::keyswitch_map::keyswitch_map_subwindow;
use crate::subwindows::progress::progress_subwindow;
use crate::subwindows::settings_dialog::{cursor_target, settings_dialog_spot, settings_subwindow};
use crate::subwindows::songs::{songs_spot, songs_subwindow};
use crate::subwindows::step_dialog::step_dialog_spot;
use crate::window::input::{UiOutsidePress, UiPointerPress};
use crate::window::picker::{picker_row_at, UiPicker, UiPickerFrame};
use crate::window::UiWindow;

/// Whether a prompt asks whether to save the set before it is left.
fn is_asked_on_leaving(prompt: &PromptState) -> bool {
    prompt.dialog().file.as_ref().is_some_and(|file| file.discard.is_some())
}

impl UiWindow {
    /// Whether a dialog is shown over the page: one of the session's own, or the prompt waiting's.
    pub(crate) fn has_subwindow(&self) -> bool {
        self.subwindows() > 0
    }

    /// How many dialogs and dropdowns are open one over another over the page: one of the session's own, the prompt
    /// waiting's, and the dialog whose field that prompt's dropdown is of, or that the prompt was asked over.
    pub(crate) fn subwindows(&self) -> usize {
        let prompt = self.session.prompt();
        let dropdown = prompt.and_then(PromptState::dropdown);
        let open = [
            self.session.dialog().is_some(),
            prompt.is_some(),
            matches!(dropdown, Some(Dropdown::DialogField(_))),
            prompt.and_then(PromptState::asked_over).is_some(),
        ];
        open.into_iter().filter(|is_open| *is_open).count()
    }

    /// Whether the dialog shown takes an answer, YES or NO, OK or Cancel: one that fills in an object's settings, one
    /// that asks for a file, or the prompt's question or box.
    pub(crate) fn has_answer(&self) -> bool {
        match self.session.dialog() {
            Some(dialog) => matches!(dialog, OpenDialog::Settings(_) | OpenDialog::Files(_)),
            None => self.session.prompt().is_some() && self.session.picker().is_none(),
        }
    }

    /// The subwindow over the page: the dialog shown, described; closed where none is.
    pub(crate) fn subwindow(&self) -> UiSubwindowDescription {
        let described = match (self.session.dialog(), self.session.prompt()) {
            (Some(dialog), _) => self.dialog_subwindow(dialog),
            (None, Some(prompt)) => self.prompt_subwindow(prompt).map(|asked| {
                let under = prompt.asked_over().filter(|_| !is_asked_on_leaving(prompt));
                match under.and_then(|dialog| self.dialog_subwindow(dialog)) {
                    Some(dialog) => dialog.with_question(asked),
                    None => asked.with_alone(self.is_leaving_set(prompt)),
                }
            }),
            (None, None) => self.page_window(),
        };
        described.unwrap_or(UiSubwindowDescription::Closed)
    }

    /// One of the session's own dialogs described; none for Help before its keys are listed.
    fn dialog_subwindow(&self, dialog: &OpenDialog) -> Option<UiSubwindowDescription> {
        let document = &self.session.document;
        Some(match dialog {
            OpenDialog::Help(tab) => self.help_lists.as_ref()?.subwindow(*tab),
            OpenDialog::Notice(notice) => notice_subwindow(notice),
            OpenDialog::Chord(chord) => chord_subwindow(chord, document),
            OpenDialog::Keyswitch(picker) => keyswitch_subwindow(picker),
            OpenDialog::KeyswitchMap(map) => keyswitch_map_subwindow(map),
            OpenDialog::Songs(window) => songs_subwindow(window, document),
            OpenDialog::Settings(dialog) => settings_subwindow(dialog, document),
            OpenDialog::Progress(progress) => progress_subwindow(progress),
            OpenDialog::Files(dialog) => folder_subwindow(dialog),
        })
    }

    /// Whether a prompt is asked as a person leaves the set, by quitting, for a new one or for another: whether to save
    /// it, or what saving it asks first.
    fn is_leaving_set(&self, prompt: &PromptState) -> bool {
        is_asked_on_leaving(prompt) || self.session.after_saving().is_some()
    }

    /// The prompt waiting described: a question under its title with its lines; a field asked by its picker, in a
    /// dropdown under what it opened from, over the dialog or the window of settings that the field is in, or in a
    /// dialog titled as its prompt; any other field by a box titled as its prompt, taking at most the characters its
    /// row declares. None where a dropdown's field is not shown.
    fn prompt_subwindow(&self, prompt: &PromptState) -> Option<UiSubwindowDescription> {
        let dialog = prompt.dialog();
        let Some(row) = self.session.prompted_row() else {
            return Some(confirmation_subwindow(&dialog.title, &dialog.message, prompt, None));
        };
        let title = &dialog.title;
        if row.choices.is_none() {
            return Some(confirmation_subwindow(title, &[], prompt, Some(row.text_limit)));
        }
        let anchor = match prompt.dropdown() {
            None => None,
            Some(Dropdown::Field(name)) => {
                let target = self.page_targets().target(&Focus::Field(name.clone()))?;
                Some(UiDropdownAnchor::Target { target })
            }
            Some(Dropdown::DialogField(dialog)) => {
                let target = cursor_target(dialog, &self.session.document)?;
                Some(UiDropdownAnchor::Target { target })
            }
            Some(Dropdown::Cell(_)) => {
                Some(UiDropdownAnchor::DrawingCursor { target: self.describe_page().cursor()? })
            }
        };
        let frame = anchor.map_or_else(|| UiPickerFrame::dialog(title), UiPickerFrame::Dropdown);
        let picker = UiPicker::new(frame, &FieldPicker::of(&row), prompt);
        let list = picker.searched_by(self.session.picker_search()).subwindow();
        Some(match prompt.dropdown() {
            Some(Dropdown::DialogField(dialog)) => {
                settings_subwindow(dialog, &self.session.document).with_dropdown(list)
            }
            Some(Dropdown::Field(_) | Dropdown::Cell(_)) => match self.page_window() {
                Some(window) => window.with_dropdown(list),
                None => list,
            },
            None => list,
        })
    }

    /// ESC as the session takes it, closing the topmost thing; a box it leaves keeping what it holds answered so.
    pub(crate) fn go_back(&mut self) {
        if let Some(reply) = self.session.go_back() {
            self.answer_prompt(reply);
        }
    }

    /// Leave the dialog shown other than by its buttons or ESC, as the session takes it; a box left storing what it
    /// contains answered so.
    pub(crate) fn leave_dialog(&mut self) {
        if let Some(reply) = self.session.leave_dialog() {
            self.answer_prompt(reply);
        }
    }

    /// A press of the pointer outside the window of settings open closes it, before the press does its own work; not one on
    /// a button whose command leaves it open.
    pub(in crate::window) fn press_outside(&mut self, press: &UiOutsidePress) {
        let is_closing = press.button_action.is_none_or(Command::closes_settings_window);
        if self.session.has_settings_window() && is_closing {
            self.leave_dialog();
        }
    }

    /// Open Help on a tab, over the page whose keys it lists; with any dialog shown, F1 or F3 pressed again, leave it
    /// instead.
    pub(crate) fn open_or_close_help(&mut self, tab: TabName) {
        if self.has_subwindow() || self.session.has_settings_window() {
            return self.leave_dialog();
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
            Some(OpenDialog::Settings(dialog)) => {
                settings_dialog_spot(dialog, &self.session.document, press)
            }
            Some(OpenDialog::Files(_)) => folder_spot(press),
            Some(OpenDialog::Songs(_)) => songs_spot(press),
            Some(dialog) => step_dialog_spot(dialog, press),
            None => {
                let (choices, _) = self.session.picker()?;
                picker_row_at(press.target, choices.choices.len()).map(DialogSpot::Row)
            }
        }
    }
}
