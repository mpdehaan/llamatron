// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's actions: Insert step and Remove step act on the steps of the page shown, a setting's own editor's
//! row or a pattern's drawing, Remove step never on the fewest steps; Cell length makes an own editor's cells the next
//! length they may be, after the last the first, and Ready-made asks an own editor's choice of ready-made rows, such as
//! an Accompaniment's bars; Manipulate and Load over edit the whole pattern; Edit note opens the window of the note under
//! the cursor; Split and Sharp or flat act on the piano roll alone, and Hear voice on a kit.

use llamatron_model::commands::command::Command;
use llamatron_model::objects::pattern::manipulation_table::MANIPULATE;
use llamatron_model::objects::pattern::note_edits::SPLIT_NOTE;
use llamatron_model::objects::pattern::{INSERT_STEP, LOAD_OVER, REMOVE_STEP};
use llamatron_model::pages::own_editors::StepRowEdit;

use crate::actions::UiUserAction;

pub static ACTIONS: [UiUserAction; 10] = [
    UiUserAction::new(Command::InsertStep).doing(|window| {
        if !window.edit_own_steps(StepRowEdit::Insert) {
            window.run_on_step(&INSERT_STEP);
        }
    }),
    UiUserAction::new(Command::RemoveStep).doing(|window| {
        if !window.edit_own_steps(StepRowEdit::Remove) {
            window.run_on_step(&REMOVE_STEP);
        }
    }),
    UiUserAction::new(Command::CellLength).doing(|window| {
        window.edit_own_steps(|_| StepRowEdit::NextCellLength);
    }),
    UiUserAction::new(Command::ReadyMade).doing(|window| window.pick_ready_made()),
    UiUserAction::new(Command::Manipulate).doing(|window| window.run_on_pattern(&MANIPULATE)),
    UiUserAction::new(Command::LoadOver).doing(|window| window.run_on_pattern(&LOAD_OVER)),
    UiUserAction::new(Command::EditNote).doing(|window| window.edit_note()),
    UiUserAction::new(Command::Split).doing(|window| {
        window.act_on_roll(&SPLIT_NOTE);
    }),
    UiUserAction::new(Command::SharpOrFlat).doing(|window| window.step_sharp_or_flat()),
    UiUserAction::new(Command::HearVoice).doing(|window| window.hear_voice()),
];
