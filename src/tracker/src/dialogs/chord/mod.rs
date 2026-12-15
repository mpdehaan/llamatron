// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord dialog in the text UI: the session's dialog (`ChordPicker`) drawn in a box with its key legend, the page
//! under it following the choice where it follows.

pub(crate) mod drawing;
pub(crate) mod keys;

use llamatron_session::chord_dialog::{ChordChoice, ChordPicker};

use crate::keybindings::{ChordDialog as Keys, KeyClass};
use crate::keys::shown::KeyItem;
use crate::page_core::key_table::KeyPress;
use crate::page_core::page::{Dialog, HasKeyClass, Keyed};
use crate::prelude::*;
use crate::widgets::panels::dialog::{DialogFrame, Heading, TitleKind, FLYOUT_SHIFT};

pub(crate) type DescribeChoice = dyn Fn(&App, &ChordChoice) -> Vec<String>;
pub(crate) type DrawKeyboard = dyn Fn(&App, &ChordChoice) -> Option<Vec<Text>>;
pub(crate) type OnChordChoice = dyn Fn(&mut App, &ChordChoice);

/// The dialog, the sentences saying a choice, the keyboard holding it where one is drawn, what follows each change
/// where the page follows the choice, and what the choice made is written by.
pub(crate) struct ChordDialogOptions {
    pub(crate) picker: ChordPicker,
    pub(crate) describe: Box<DescribeChoice>,
    pub(crate) keyboard: Option<Box<DrawKeyboard>>,
    pub(crate) on_change: Option<Box<OnChordChoice>>,
    pub(crate) on_choose: Box<OnChordChoice>,
}

/// With `on_change`, the page under the dialog follows the choice, and all the changes are one undo step.
pub(crate) struct ChordDialog {
    options: ChordDialogOptions,
}

impl ChordDialog {
    pub(crate) fn new(options: ChordDialogOptions) -> ChordDialog {
        ChordDialog { options }
    }

    fn picker(&self) -> &ChordPicker {
        &self.options.picker
    }

    fn cancel(&self, app: &mut App) {
        app.go_back();
        let Some(on_change) = &self.options.on_change else {
            return;
        };
        if self.picker().has_shown_change() {
            app.session.document.continue_edit();
            on_change(app, self.picker().first());
        }
    }

    fn choose(&mut self, app: &mut App) {
        app.go_back();
        if self.picker().has_shown_change() {
            app.session.document.continue_edit();
        }
        let choice = self.picker().choice();
        (self.options.on_choose)(app, &choice);
    }

    /// The page under the dialog follows a change of the choice, where it follows.
    fn show_if_moved(&mut self, app: &mut App) {
        let Some(on_change) = &self.options.on_change else {
            return;
        };
        let continues = self.options.picker.has_shown_change();
        if let Some(now) = self.options.picker.shown_change() {
            if continues {
                app.session.document.continue_edit();
            }
            on_change(app, &now);
        }
    }
}

impl HasKeyClass for ChordDialog {
    fn name(&self) -> &'static str {
        "ChordDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for ChordDialog {
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        if self.picker().has_flyout() {
            return keys::FLYOUT.keys(self, app);
        }
        self.list_keys(self.picker().list())
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = self.key_table().action_for(item) {
            act(self, app, &KeyPress { item, key });
        }
    }
}

impl Dialog for ChordDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let lines = |inner: usize| {
            let mut held = self.lines(app, inner);
            held.push(Text::default());
            held.extend(self.legend_lines(inner));
            held
        };
        let dialog = DialogFrame {
            heading: Heading::Title { text: self.picker().title(), asks: TitleKind::Confirm },
            lines: &lines,
            keys: &[],
            preferred_width: self.preferred_width(),
        };
        dialog.with_flyout(width, &|inner| self.flyout_lines(app, inner))
    }

    fn shift(&self) -> usize {
        if self.picker().has_flyout() {
            FLYOUT_SHIFT
        } else {
            0
        }
    }
}
