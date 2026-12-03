// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The export dialog: the kinds of export, the MIDI kinds in a flyout.

use llamatron_names::export_kinds;
use llamatron_strings::labels;

use super::{ChoiceDialog, Pick};
use crate::keybindings::{ExportDialog as ExportKeys, KeyClass};
use crate::keys::shown::{in_order, KeyItem};
use crate::keys::stepping::{arrow_step, stepped_place};
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyPress, KeyTable};
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::drawing::{cursor_mark, fit, marked_row, Style};
use crate::screen::text::Text;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind, FLYOUT_SHIFT};

/// The kind of export each category writes, in the order the dialog offers them, None for MIDI, which opens a flyout
/// of its kinds. The PDF export is left out until llamatron makes PDFs.
const CATEGORIES: [Option<&str>; 3] = [Some(export_kinds::ABLETON), None, Some(export_kinds::WAV)];
/// MIDI's kinds of export in the order its flyout lists them.
const MIDI_KINDS: [&str; 4] = [
    export_kinds::STEMS,
    export_kinds::MIDI,
    export_kinds::CLIPTREE,
    export_kinds::GM,
];

/// What takes the kind of export chosen.
pub(super) type ThenExport = Box<dyn FnMut(&mut App, &'static str)>;

/// The export dialog: the kinds of export by category, Ableton Live set, MIDI and WAV. MIDI has
/// several kinds, so ENTER on it opens a flyout over the dialog listing them, where Up and Down move, ENTER exports the one
/// under the cursor and ESC closes the flyout.
pub struct ExportDialog {
    list: ChoiceDialog,
    flyout_open: bool,
    flyout_place: usize,
    then: ThenExport,
}

impl ExportDialog {
    /// The dialog for a song, the kind of export chosen handed to what is given.
    pub fn new(title: &str, then: ThenExport) -> ExportDialog {
        let categories = labels::MSG_EXPORT_CATEGORIES
            .iter()
            .take(CATEGORIES.len())
            .map(|label| Pick::name(label))
            .collect();
        ExportDialog {
            list: ChoiceDialog::answering(title, categories, 0),
            flyout_open: false,
            flyout_place: 0,
            then,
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
            Some(kind) => self.answer(app, kind),
        }
    }

    /// Close the dialog and hand over the kind chosen.
    fn answer(&mut self, app: &mut App, kind: &'static str) {
        app.go_back();
        (self.then)(app, kind);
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

impl Named for ExportDialog {
    fn name(&self) -> &'static str {
        "ExportDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &ExportKeys::CLASS
    }
}

impl Keyed for ExportDialog {
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        if self.flyout_open {
            return FLYOUT.keys(self, app);
        }
        self.list.keys(app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if self.flyout_open {
            if let Some(act) = FLYOUT.action_for(item) {
                act(self, app, &KeyPress { item, key });
            }
        } else if item.is(&ExportKeys::CHOOSE) {
            self.choose(app);
        } else {
            self.list.press(app, item, key);
        }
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

impl Dialog for ExportDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = in_order(self.class(), self.keys(app));
        let title = self.list.title.clone();
        let lines = |inner: usize| self.list.lines(inner);
        let dialog = DialogFrame::titled(&title, TitleKind::Confirm, &lines, &keys);
        dialog.with_flyout(width, &|inner| self.flyout_lines(inner))
    }

    fn shift(&self) -> usize {
        if self.flyout_open {
            FLYOUT_SHIFT
        } else {
            0
        }
    }
}

/// The keys while the MIDI flyout is open: ESC or Left to close it, the arrows along its kinds, ENTER to export one.
static FLYOUT: KeyTable<ExportDialog> = KeyTable {
    class: &ExportKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &ExportKeys::CLOSE_FLYOUT,
            when: always,
            action: |dialog, _, _| dialog.flyout_open = false,
        },
        KeyEntry {
            binding: &ExportKeys::MOVE,
            when: always,
            action: |dialog, _, press| dialog.move_in_flyout(press.key),
        },
        KeyEntry {
            binding: &ExportKeys::EXPORT,
            when: always,
            action: |dialog, app, _| dialog.answer(app, MIDI_KINDS[dialog.flyout_place]),
        },
    ],
};

impl ExportDialog {
    /// The kind beside the one the flyout's cursor is on.
    fn move_in_flyout(&mut self, key: &str) {
        self.flyout_place = stepped_place(self.flyout_place, MIDI_KINDS.len(), arrow_step(key));
    }
}
