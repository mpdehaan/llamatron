// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The export dialog: the kinds of export, the MIDI kinds in a flyout.

use llamatron_names::words;
use llamatron_strings::labels;

use super::{Answer, ChoiceDialog, Then};
use crate::keybindings::{ExportDialog as ExportKeys, KeyClass};
use crate::ui::app::App;
use crate::ui::drawing::{cursor_mark, fit, marked_row, Style};
use crate::ui::keys::KeyItem;
use crate::ui::page::Page;
use crate::ui::stepping::{arrow_step, stepped_place};
use crate::ui::text::Text;
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::dialog::Dialog;
use crate::widgets::panels::dialog::FLYOUT_SHIFT;

/// What the export dialog answers, by its place among these: each kind of export.
pub const EXPORT_CHOICES: [&str; 6] = [
    words::ABLETON,
    words::STEMS,
    words::MIDI,
    words::CLIPTREE,
    words::GM,
    words::WAV,
];
/// Each category in the order the dialog offers them, by its place among EXPORT_CHOICES, None for MIDI, which opens a
/// flyout of its kinds. The PDF export is left out until llamatron makes PDFs.
const CATEGORIES: [Option<usize>; 3] = [Some(0), None, Some(5)];
/// MIDI's kinds in the order its flyout lists them, by their places among EXPORT_CHOICES.
const MIDI_KINDS: [usize; 4] = [1, 2, 3, 4];

/// The export dialog: the kinds of export by category, Ableton Live set, MIDI and WAV. MIDI has
/// several kinds, so ENTER on it opens a flyout over the dialog listing them, where Up and Down move, ENTER exports the one
/// under the cursor and ESC closes the flyout.
pub struct ExportDialog {
    list: ChoiceDialog,
    flyout_open: bool,
    flyout_place: usize,
    then: Then,
}

impl ExportDialog {
    /// The dialog for a song, its answer, a place among EXPORT_CHOICES, handed to what is given.
    pub fn new(title: &str, then: Then) -> ExportDialog {
        let options = labels::MSG_EXPORT_CATEGORIES
            .iter()
            .take(CATEGORIES.len())
            .map(|label| label.to_string())
            .collect();
        ExportDialog {
            list: ChoiceDialog::new(title, options, 0),
            flyout_open: false,
            flyout_place: 0,
            then,
        }
    }

    fn bind(binding: &'static crate::keybindings::Binding) -> KeyItem {
        KeyItem::of(&ExportKeys::CLASS, binding)
    }

    /// A key while the MIDI kinds' flyout is open: Up and Down among them, ENTER exporting one, ESC closing it.
    fn press_in_flyout(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&ExportKeys::CLOSE_FLYOUT) {
            self.flyout_open = false;
        } else if item.is(&ExportKeys::MOVE) {
            self.flyout_place = stepped_place(self.flyout_place, MIDI_KINDS.len(), arrow_step(key));
        } else if item.is(&ExportKeys::EXPORT) {
            let choice = MIDI_KINDS[self.flyout_place];
            self.answer(app, choice);
        }
    }

    /// ENTER on a kind: the MIDI category opens its flyout, every other kind is exported.
    fn choose(&mut self, app: &mut App) {
        if !self.list.list.can_choose() {
            return;
        }
        let place = self.list.list.current;
        match CATEGORIES[place] {
            None => {
                self.flyout_open = true;
                self.flyout_place = 0;
            }
            Some(choice) => self.answer(app, choice),
        }
    }

    /// Close the dialog and hand over the kind chosen.
    fn answer(&mut self, app: &mut App, choice: usize) {
        app.go_back();
        (self.then)(app, &Answer::Chosen(choice));
    }

    /// MIDI's flyout while it is open: its heading, dim, and its kinds, the cursor's marked.
    fn flyout_lines(&self, width: usize) -> Option<Vec<Text>> {
        if !self.flyout_open {
            return None;
        }
        let mut lines = vec![Text::styled(
            &fit(
                &format!("{}{}", cursor_mark(false), labels::MSG_MIDI_EXPORT_HEADING),
                width,
            ),
            Style::DIM,
        )];
        for (place, text) in labels::MSG_MIDI_EXPORT_CHOICES.iter().enumerate() {
            let here = place == self.flyout_place;
            lines.push(marked_row(here, text, width, Style::PLAIN));
        }
        Some(lines)
    }
}

impl Page for ExportDialog {
    fn name(&self) -> &'static str {
        "ExportDialog"
    }

    fn is_dialog(&self) -> bool {
        true
    }

    fn class(&self) -> &'static KeyClass {
        &ExportKeys::CLASS
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        if self.flyout_open {
            return vec![
                Self::bind(&ExportKeys::CLOSE_FLYOUT),
                Self::bind(&ExportKeys::MOVE).wanting_key(),
                Self::bind(&ExportKeys::EXPORT),
            ];
        }
        self.list.keys(app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if self.flyout_open {
            self.press_in_flyout(app, item, key);
        } else if item.is(&ExportKeys::CHOOSE) {
            self.choose(app);
        } else {
            self.list.press(app, item, key);
        }
    }

    fn dialog_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = crate::ui::keys::in_order(self.class(), self.keys(app));
        let title = self.list.title.clone();
        let lines = |inner: usize| self.list.lines(inner);
        let dialog = Dialog::titled(&title, Asks::ToConfirm, &lines, &keys);
        dialog.with_flyout(width, &|inner| self.flyout_lines(inner))
    }

    fn dialog_shift(&self) -> usize {
        if self.flyout_open {
            FLYOUT_SHIFT
        } else {
            0
        }
    }

    fn body(&self, _app: &App, _width: usize, _height: usize) -> Vec<Text> {
        Vec::new()
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        Vec::new()
    }

    fn takes_text(&self) -> bool {
        !self.flyout_open && self.list.takes_text()
    }

    fn type_text(&mut self, app: &mut App, character: char) {
        if !self.flyout_open {
            self.list.type_text(app, character);
        }
    }
}
