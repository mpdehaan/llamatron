// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor's keys, in groups of one class each: the editor's own, which both views share, and the rows
//! view's and the piano roll's. Each view lists its groups in the legend's order. Each key says where it is offered and
//! what it does, so that what the legend shows and what the page answers are one list. The rows view's per-row keys
//! come from the row the cursor is on.

use llamatron_model::objects::instrument_previews;
use llamatron_names::file_format::Row;
use llamatron_strings::errors;

use super::roll_edits::RollEditTarget;
use super::{PatternEditor, View};
use crate::keybindings::{PatternEditor as Keys, PatternRows as RowsKeys, PianoRoll as RollKeys};
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyTable, KeyTableGroup};
use crate::pages::listening::{
    listen_to_pattern, pattern_listen_key, stop_listening_to_pattern, ListenKey,
};
use crate::pages::pattern::rows_view::RowName;
use crate::pages::pattern::whole_pattern;

/// The rows view's keys, group by group in the legend's order; the row under the cursor adds its own after them.
pub(super) static ROWS: KeyTableGroup<PatternEditor> = KeyTableGroup(&[
    &BACK,
    &ROWS_MOVING,
    &VIEW_SWITCH,
    &ROWS_STEPS,
    &WHOLE_PATTERN,
]);

/// The piano roll's keys, group by group in the legend's order.
pub(super) static ROLL: KeyTableGroup<PatternEditor> = KeyTableGroup(&[
    &BACK,
    &ROLL_MOVING,
    &VIEW_SWITCH,
    &WHOLE_PATTERN,
    &ROLL_EDITS,
]);

/// The editor's ESC, first in both views.
static BACK: KeyTable<PatternEditor> = KeyTable {
    class: &Keys::CLASS,
    table: &[KeyEntry {
        binding: &Keys::BACK,
        when: always,
        action: |_, app, _| app.go_back(),
    }],
};

/// The key to the other view.
static VIEW_SWITCH: KeyTable<PatternEditor> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::TO_ROLL,
            when: |page, app| !page.on_roll(app) && page.is_melodic(app),
            action: |_, app, _| switch_view(app),
        },
        KeyEntry {
            binding: &Keys::TO_EDITOR,
            when: |page, app| page.on_roll(app),
            action: |_, app, _| switch_view(app),
        },
    ],
};

/// The keys of the whole pattern, and listening to it.
static WHOLE_PATTERN: KeyTable<PatternEditor> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::RESIZE,
            when: always,
            action: |page, app, _| page.ask_size(app),
        },
        KeyEntry {
            binding: &Keys::MUNGE,
            when: always,
            action: |page, app, _| page.ask_munge(app),
        },
        KeyEntry {
            binding: &Keys::RECONFIGURE,
            when: always,
            action: |page, app, _| page.ask_reconfigure(app),
        },
        KeyEntry {
            binding: &Keys::RENAME,
            when: always,
            action: |page, app, _| page.ask_rename(app),
        },
        KeyEntry {
            binding: &Keys::LISTEN,
            when: |page, app| pattern_listen_key(app, &page.name) == Some(ListenKey::Listen),
            action: |page, app, _| listen_to_pattern(app, &page.name),
        },
        KeyEntry {
            binding: &Keys::STOP_LISTENING,
            when: |page, app| pattern_listen_key(app, &page.name) == Some(ListenKey::Stop),
            action: |_, app, _| stop_listening_to_pattern(app),
        },
    ],
};

/// The rows view's arrows, ends and jump between sections.
static ROWS_MOVING: KeyTable<PatternEditor> = KeyTable {
    class: &RowsKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &RowsKeys::MOVE,
            when: always,
            action: |page, app, press| page.move_in_rows(app, press.key),
        },
        KeyEntry {
            binding: &RowsKeys::ENDS,
            when: always,
            action: |page, app, press| page.jump_to_end(app, press.item.step_of(press.key)),
        },
        KeyEntry {
            binding: &RowsKeys::SECTION,
            when: always,
            action: |page, app, press| page.jump_section(app, press.item.step_of(press.key)),
        },
    ],
};

/// The rows view's keys that insert and remove a step.
static ROWS_STEPS: KeyTable<PatternEditor> = KeyTable {
    class: &RowsKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &RowsKeys::INSERT_STEP,
            when: always,
            action: |page, app, _| page.insert_step_here(app),
        },
        KeyEntry {
            binding: &RowsKeys::REMOVE_STEP,
            when: PatternEditor::removes_step_here,
            action: |page, app, _| page.remove_step_here(app),
        },
    ],
};

/// The piano roll's arrows and ends.
static ROLL_MOVING: KeyTable<PatternEditor> = KeyTable {
    class: &RollKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &RollKeys::MOVE,
            when: always,
            action: |page, app, press| page.move_roll(app, press.key),
        },
        KeyEntry {
            binding: &RollKeys::ENDS,
            when: always,
            action: |page, app, press| page.jump_to_end(app, press.item.step_of(press.key)),
        },
    ],
};

/// The piano roll's keys that edit the notes at the cursor.
static ROLL_EDITS: KeyTable<PatternEditor> = KeyTable {
    class: &RollKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &RollKeys::PLACE,
            when: always,
            action: |page, app, _| page.at_roll_place(app, PatternEditor::place_or_take_out),
        },
        KeyEntry {
            binding: &RollKeys::CHORD,
            when: always,
            action: |page, app, _| page.at_roll_place(app, PatternEditor::chord_here),
        },
        KeyEntry {
            binding: &RollKeys::KEYSWITCH,
            when: always,
            action: |page, app, _| page.at_roll_place(app, PatternEditor::keyswitches_here),
        },
        KeyEntry {
            binding: &RollKeys::SHORTER,
            when: always,
            action: |page, app, _| page.at_roll_place(app, PatternEditor::shorten),
        },
        KeyEntry {
            binding: &RollKeys::LONGER,
            when: always,
            action: |page, app, _| page.at_roll_place(app, PatternEditor::lengthen),
        },
        KeyEntry {
            binding: &RollKeys::KNIFE,
            when: always,
            action: |page, app, _| page.at_roll_place(app, PatternEditor::split),
        },
        KeyEntry {
            binding: &RollKeys::ACCIDENTAL,
            when: always,
            action: |page, app, _| page.cycle_accidental_here(app),
        },
        KeyEntry {
            binding: &RollKeys::ERASE,
            when: always,
            action: |page, app, _| page.at_roll_place(app, PatternEditor::take_out),
        },
        KeyEntry {
            binding: &RollKeys::GRAB,
            when: always,
            action: |page, app, _| page.at_roll_place(app, PatternEditor::toggle_grab),
        },
        KeyEntry {
            binding: &RollKeys::ENTRY_SIZE,
            when: always,
            action: |page, app, _| page.pick_entry_size(app),
        },
    ],
};

impl View {
    /// The view's keys, group by group in the legend's order.
    pub(super) fn keys(self) -> &'static KeyTableGroup<PatternEditor> {
        match self {
            View::Rows => &ROWS,
            View::Roll => &ROLL,
        }
    }
}

/// The rows view and the piano roll, the one shown swapped for the other.
fn switch_view(app: &mut App) {
    app.session.on_roll = !app.session.on_roll;
}

/// Where each key is offered, and what the keys of the whole pattern do.
impl PatternEditor {
    /// Whether the pattern plays notes rather than drums, which the piano roll shows.
    fn is_melodic(&self, app: &App) -> bool {
        !self.rows(app).pattern.is_drum()
    }

    /// Where the pattern has a step to spare and the row under the cursor does not take letters, as a drum pattern's
    /// Degree row does.
    fn removes_step_here(&self, app: &App) -> bool {
        let rows = self.rows(app);
        let (_, cursor) = self.row_cursor(&rows);
        let takes_letters = rows.pattern.is_drum() && cursor == RowName::Row(Row::DEGREE);
        self.step_count(app) > 1 && !takes_letters
    }

    fn ask_size(&self, app: &mut App) {
        let place = self.whole_pattern_place(app);
        whole_pattern::ask_steps(app, &place);
    }

    fn ask_munge(&self, app: &mut App) {
        let place = self.whole_pattern_place(app);
        whole_pattern::munge(app, &place);
    }

    fn ask_reconfigure(&self, app: &mut App) {
        let place = self.whole_pattern_place(app);
        whole_pattern::reconfigure(app, &place);
    }

    /// A new name asked for; an instrument's preview pattern goes by its instrument's name, so it keeps it.
    fn ask_rename(&self, app: &mut App) {
        if instrument_previews::is_preview(&self.name) {
            app.refuse(errors::ERR_PREVIEW_KEEPS_ITS_NAME);
            return;
        }
        whole_pattern::rename(app, &self.name);
    }

    /// The arrows in the rows view, which end any number being typed.
    fn move_in_rows(&mut self, app: &App, key: &str) {
        self.rows.typed.clear();
        self.move_rows(app, key);
    }

    fn insert_step_here(&self, app: &mut App) {
        let step = self.cursor_step(app);
        self.change_pattern(app, |pattern| {
            pattern.insert_step(step).map_err(|problem| problem.message)
        });
    }

    fn remove_step_here(&self, app: &mut App) {
        let step = self.cursor_step(app);
        self.change_pattern(app, |pattern| {
            pattern.remove_step(step).map_err(|problem| problem.message)
        });
    }

    /// Cycle the accidental of the note at the roll's cursor, which follows the note to its new pitch.
    fn cycle_accidental_here(&mut self, app: &mut App) {
        let place = self.roll_place(app);
        self.cycle_accidental(app, &place);
    }

    /// Do what a key of the roll does at the cursor's place.
    fn at_roll_place(&self, app: &mut App, act: fn(&PatternEditor, &mut App, &RollEditTarget)) {
        let place = self.roll_place(app);
        act(self, app, &place);
    }
}
