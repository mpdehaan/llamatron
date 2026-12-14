// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor's keys, except those of the rows view's rows.

use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::instrument_previews;
use llamatron_session::pattern_page::rows::RowName;
use llamatron_session::pattern_page::PatternShown;
use llamatron_strings::errors;

use super::roll_edits::RollEditTarget;
use super::PatternEditor;
use crate::keybindings::{
    KitGrid as KitKeys, PatternEditor as Keys, PatternRows as RowsKeys, PianoRoll as RollKeys,
};
use crate::keys::stepping::StepWay;
use crate::page_core::key_table::{always, KeyEntry, KeyTable, KeyTableGroup};
use crate::pages::listening::{
    listen_to_pattern, pattern_listen_key, stop_listening_to_pattern, ListenKey,
};
use crate::pages::pattern::whole_pattern;
use crate::prelude::*;

pub(super) static ROWS: KeyTableGroup<PatternEditor> =
    KeyTableGroup(&[&BACK, &ROWS_MOVING, &VIEW_SWITCH, &ROWS_STEPS, &WHOLE_PATTERN]);

pub(super) static ROLL: KeyTableGroup<PatternEditor> =
    KeyTableGroup(&[&BACK, &ROLL_MOVING, &VIEW_SWITCH, &WHOLE_PATTERN, &ROLL_EDITS]);

pub(super) static KIT: KeyTableGroup<PatternEditor> =
    KeyTableGroup(&[&BACK, &KIT_MOVING, &KIT_EDITS, &WHOLE_PATTERN]);

static BACK: KeyTable<PatternEditor> = KeyTable {
    class: &Keys::CLASS,
    table: &[KeyEntry { binding: &Keys::BACK, when: always, action: |_, app, _| app.go_back() }],
};

static VIEW_SWITCH: KeyTable<PatternEditor> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::TO_ROLL,
            when: |page, app| !page.on_roll(app) && page.is_melodic(app),
            action: |page, app, _| page.show_next_view(app),
        },
        KeyEntry {
            binding: &Keys::TO_EDITOR,
            when: |page, app| page.on_roll(app),
            action: |page, app, _| page.show_next_view(app),
        },
    ],
};

static WHOLE_PATTERN: KeyTable<PatternEditor> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::RESIZE,
            when: |page, app| page.page(app).shown() != PatternShown::KitGrid,
            action: |page, app, _| page.ask_size(app),
        },
        KeyEntry {
            binding: &Keys::MUNGE,
            when: PatternEditor::is_melodic,
            action: |page, app, _| page.ask_munge(app),
        },
        KeyEntry {
            binding: &Keys::RECONFIGURE,
            when: always,
            action: |page, app, _| page.ask_reconfigure(app),
        },
        KeyEntry {
            binding: &Keys::LOAD_OVER,
            when: |page, app| page.page(app).shown() != PatternShown::KitGrid,
            action: |page, app, _| page.ask_load_over(app),
        },
        KeyEntry {
            binding: &Keys::RENAME,
            when: always,
            action: |page, app, _| page.ask_rename(app),
        },
        KeyEntry {
            binding: &Keys::LISTEN,
            when: |page, app| pattern_listen_key(app, &page.name) == ListenKey::Listen,
            action: |page, app, _| listen_to_pattern(app, &page.listened()),
        },
        KeyEntry {
            binding: &Keys::STOP_LISTENING,
            when: |page, app| pattern_listen_key(app, &page.name) == ListenKey::Stop,
            action: |_, app, _| stop_listening_to_pattern(app),
        },
    ],
};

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

static ROWS_STEPS: KeyTable<PatternEditor> = KeyTable {
    class: &RowsKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &RowsKeys::INSERT_STEP,
            when: always,
            action: |page, app, _| page.insert_step_at_cursor(app),
        },
        KeyEntry {
            binding: &RowsKeys::REMOVE_STEP,
            when: PatternEditor::can_remove_step,
            action: |page, app, _| page.remove_step_at_cursor(app),
        },
    ],
};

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

static ROLL_EDITS: KeyTable<PatternEditor> = KeyTable {
    class: &RollKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &RollKeys::PLACE,
            when: always,
            action: |page, app, _| page.edit_roll(app, PatternEditor::toggle_note_at_cursor),
        },
        KeyEntry {
            binding: &RollKeys::CHORD,
            when: always,
            action: |page, app, _| page.edit_roll(app, PatternEditor::pick_chord_at_cursor),
        },
        KeyEntry {
            binding: &RollKeys::KEYSWITCH,
            when: always,
            action: |page, app, _| page.edit_roll(app, PatternEditor::pick_keyswitches_at_cursor),
        },
        KeyEntry {
            binding: &RollKeys::SHORTER,
            when: always,
            action: |page, app, _| page.edit_roll(app, PatternEditor::shorten),
        },
        KeyEntry {
            binding: &RollKeys::LONGER,
            when: always,
            action: |page, app, _| page.edit_roll(app, PatternEditor::lengthen),
        },
        KeyEntry {
            binding: &RollKeys::KNIFE,
            when: always,
            action: |page, app, _| page.edit_roll(app, PatternEditor::split),
        },
        KeyEntry {
            binding: &RollKeys::ACCIDENTAL,
            when: always,
            action: |page, app, _| page.cycle_accidental_at_cursor(app),
        },
        KeyEntry {
            binding: &RollKeys::ERASE,
            when: always,
            action: |page, app, _| page.edit_roll(app, PatternEditor::remove_note),
        },
        KeyEntry {
            binding: &RollKeys::GRAB,
            when: always,
            action: |page, app, _| page.edit_roll(app, PatternEditor::toggle_grab),
        },
        KeyEntry {
            binding: &RollKeys::ENTRY_SIZE,
            when: always,
            action: |page, app, _| page.pick_entry_size(app),
        },
    ],
};

static KIT_MOVING: KeyTable<PatternEditor> = KeyTable {
    class: &KitKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &KitKeys::MOVE,
            when: always,
            action: |page, app, press| page.move_in_kit(app, press.key),
        },
        KeyEntry {
            binding: &KitKeys::ENDS,
            when: always,
            action: |page, app, press| page.jump_to_end(app, press.item.step_of(press.key)),
        },
        KeyEntry {
            binding: &KitKeys::TO_LANES,
            when: PatternEditor::on_voices,
            action: |page, app, _| page.show_next_view(app),
        },
        KeyEntry {
            binding: &KitKeys::TO_VOICES,
            when: PatternEditor::on_lanes,
            action: |page, app, _| page.show_next_view(app),
        },
    ],
};

static KIT_EDITS: KeyTable<PatternEditor> = KeyTable {
    class: &KitKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &KitKeys::HIT,
            when: PatternEditor::on_voices,
            action: |page, app, _| page.toggle_hit(app),
        },
        KeyEntry {
            binding: &KitKeys::ERASE,
            when: PatternEditor::on_hit,
            action: |page, app, _| page.erase_hit(app),
        },
        KeyEntry {
            binding: &KitKeys::LESS,
            when: PatternEditor::on_hit_number,
            action: |page, app, _| page.step_hit(app, StepWay::Back),
        },
        KeyEntry {
            binding: &KitKeys::MORE,
            when: PatternEditor::on_hit_number,
            action: |page, app, _| page.step_hit(app, StepWay::Forward),
        },
        KeyEntry {
            binding: &KitKeys::TYPE,
            when: PatternEditor::on_lane_number,
            action: |page, app, _| page.ask_lane_number(app),
        },
        KeyEntry {
            binding: &KitKeys::TOGGLE,
            when: PatternEditor::on_lane_toggle,
            action: |page, app, _| page.toggle_hit_accent(app),
        },
        KeyEntry {
            binding: &KitKeys::CLEAR,
            when: PatternEditor::on_chance,
            action: |page, app, _| page.clear_hit_chance(app),
        },
        KeyEntry {
            binding: &KitKeys::HEAR_VOICE,
            when: always,
            action: |page, app, _| page.hear_voice(app),
        },
        KeyEntry {
            binding: &KitKeys::RESIZE,
            when: always,
            action: |page, app, _| page.ask_size(app),
        },
        KeyEntry {
            binding: &KitKeys::LOAD_OVER,
            when: always,
            action: |page, app, _| page.ask_load_over(app),
        },
        KeyEntry {
            binding: &KitKeys::INSTRUMENT,
            when: PatternEditor::has_kit_track,
            action: |page, app, _| page.open_kit_instrument(app),
        },
    ],
};

/// The keys of the view a pattern's page shows.
pub(super) fn view_keys(shown: PatternShown) -> &'static KeyTableGroup<PatternEditor> {
    match shown {
        PatternShown::Steps => &ROWS,
        PatternShown::PianoRoll => &ROLL,
        PatternShown::KitGrid => &KIT,
    }
}

impl PatternEditor {
    fn is_melodic(&self, app: &App) -> bool {
        !self.page(app).pattern().is_drum()
    }

    fn can_remove_step(&self, app: &App) -> bool {
        let rows = self.page(app).rows();
        let (_, cursor) = self.view.row_cursor(&rows);
        let takes_letters =
            rows.pattern().is_drum() && cursor == RowName::Row(PatternRowWords::DEGREE);
        self.page(app).step_count() > 1 && !takes_letters
    }

    fn ask_size(&self, app: &mut App) {
        if let Some(target) = self.whole_pattern_target(app) {
            whole_pattern::ask_steps(app, &target);
        }
    }

    fn ask_munge(&self, app: &mut App) {
        if let Some(target) = self.whole_pattern_target(app) {
            whole_pattern::munge(app, &target);
        }
    }

    fn ask_reconfigure(&self, app: &mut App) {
        if let Some(target) = self.whole_pattern_target(app) {
            whole_pattern::reconfigure(app, &target);
        }
    }

    fn ask_load_over(&self, app: &mut App) {
        if let Some(target) = self.whole_pattern_target(app) {
            whole_pattern::load_over(app, &target);
        }
    }

    fn ask_rename(&self, app: &mut App) {
        if instrument_previews::is_preview(&self.name) {
            app.refuse(errors::ERR_PREVIEW_KEEPS_ITS_NAME);
            return;
        }
        whole_pattern::rename(app, &self.name);
    }

    fn move_in_rows(&mut self, app: &App, key: &str) {
        self.typed.clear();
        self.move_rows(app, key);
    }

    fn insert_step_at_cursor(&self, app: &mut App) {
        let step = self.page(app).cursor_step();
        self.change_pattern(app, |pattern| {
            pattern.insert_step(step).map_err(|problem| problem.error.into_message())
        });
    }

    fn remove_step_at_cursor(&self, app: &mut App) {
        let step = self.page(app).cursor_step();
        self.change_pattern(app, |pattern| {
            pattern.remove_step(step).map_err(|problem| problem.error.into_message())
        });
    }

    fn cycle_accidental_at_cursor(&mut self, app: &mut App) {
        let target = self.roll_target(app);
        self.cycle_accidental(app, &target);
    }

    fn edit_roll(&self, app: &mut App, act: fn(&PatternEditor, &mut App, &RollEditTarget)) {
        let target = self.roll_target(app);
        act(self, app, &target);
    }
}
