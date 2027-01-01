// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog the session shows over the page, as the window describes it: a dialog of its own (Help, a notice, a window
//! of settings) or the prompt waiting, by its picker or as a confirmation; the place of it under the pointer; and a
//! press outside a window of settings.

use llamatron_core::editing::tab_name::TabName;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::open_dialog::{DialogSpot, OpenDialog};
use llamatron_session::prompts::{Dropdown, PromptState};

use crate::description::subwindow::{UiDropdownAnchor, UiSubwindowDescription};
use crate::subwindows::confirmation::{confirmation_subwindow, notice_subwindow};
use crate::subwindows::dialog_tab_at;
use crate::subwindows::files::{folder_spot, folder_subwindow};
use crate::subwindows::help::UiHelpDialog;
use crate::subwindows::keyswitch_map::{keyswitch_map_spot, keyswitch_map_subwindow};
use crate::subwindows::patterns::{patterns_spot, patterns_subwindow};
use crate::subwindows::progress::progress_subwindow;
use crate::subwindows::settings_dialog::{cursor_target, settings_dialog_spot, settings_subwindow};
use crate::subwindows::songs::{songs_spot, songs_subwindow};
use crate::window::input::{UiOutsidePress, UiPointerPress};
use crate::window::picker::{picker_row_at, UiPicker, UiPickerFrame};
use crate::window::UiWindow;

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

    pub(crate) fn subwindow(&self) -> UiSubwindowDescription {
        let described = match (self.session.dialog(), self.session.prompt()) {
            (Some(dialog), _) => self.dialog_subwindow(dialog),
            (None, Some(prompt)) => {
                self.prompt_subwindow(prompt).map(|asked| self.shown_over(prompt, asked))
            }
            (None, None) => self.page_window(),
        };
        described.unwrap_or(UiSubwindowDescription::Closed)
    }

    /// A prompt's subwindow over the dialog or the window of settings that it was asked from; a dropdown already is in
    /// the one its field is in. What is asked before the program quits is over nothing.
    fn shown_over(
        &self,
        prompt: &PromptState,
        asked: UiSubwindowDescription,
    ) -> UiSubwindowDescription {
        if prompt.dropdown().is_some() {
            return asked;
        }
        if prompt.is_quit_question() {
            return asked.alone_on_glass();
        }
        let under = match prompt.asked_over() {
            Some(dialog) => self.dialog_subwindow(dialog),
            None => self.page_window(),
        };
        match under {
            Some(under) => under.with_question(asked),
            None => asked,
        }
    }

    /// One of the session's own dialogs described; none for Help before its keys are listed.
    fn dialog_subwindow(&self, dialog: &OpenDialog) -> Option<UiSubwindowDescription> {
        let document = &self.session.document;
        Some(match dialog {
            OpenDialog::Help(tab) => self.help_lists.as_ref()?.subwindow(*tab),
            OpenDialog::Notice(notice) => notice_subwindow(notice),
            OpenDialog::KeyswitchMap(map) => keyswitch_map_subwindow(map),
            OpenDialog::Songs(window) => songs_subwindow(window, document),
            OpenDialog::Patterns(window) => {
                let listened = self.session.listened_pattern().map(|heard| heard.pattern.as_str());
                patterns_subwindow(window, document, listened, self.patterns_buttons())
            }
            OpenDialog::Settings(dialog) => settings_subwindow(dialog, document),
            OpenDialog::Progress(progress) => progress_subwindow(progress),
            OpenDialog::Files(dialog) => folder_subwindow(dialog),
        })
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

    pub(crate) fn press_in_dialog(&mut self, key: Key) {
        if let Some(reply) = self.session.press_in_dialog(key) {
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
        let dispatcher = self.dispatcher();
        let is_closing =
            press.button_action.is_none_or(|action| dispatcher.closes_settings_window(action));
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
    /// place of the Keyswitch Map; none elsewhere.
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
            Some(OpenDialog::Patterns(_)) => patterns_spot(press).map(DialogSpot::Patterns),
            Some(OpenDialog::KeyswitchMap(map)) => keyswitch_map_spot(map, press),
            Some(OpenDialog::Help(_) | OpenDialog::Notice(_) | OpenDialog::Progress(_)) => None,
            None => {
                let (choices, _) = self.session.picker()?;
                picker_row_at(press.target, choices.choices.len()).map(DialogSpot::Row)
            }
        }
    }
}
