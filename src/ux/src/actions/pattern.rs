// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's actions: Insert step and
//! Remove step act on the steps of the page shown, a setting's own editor's row or a pattern's Grid tab, Remove step
//! never on the fewest steps, and on a drum's notes by its button alone, its key writing a note there; Cell length
//! makes an own editor's cells the next length they may be, after the last the first, and Ready-made asks an own
//! editor's choice of ready-made rows, such as an Accompaniment's bars; Size, Manipulate and Load over edit the
//! whole pattern; the others are not built yet. Chord, Keyswitch, Grab, Split, Sharp or flat and Entry size act on the
//! piano roll alone: Entry size asks the entry size, Chord opens the Chord dialog on the note under the cursor (putting
//! one there first where there is none) and Keyswitch the Keyswitch dialog.

use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::Operation;
use llamatron_model::objects::pattern::manipulation_table::MANIPULATE;
use llamatron_model::objects::pattern::note_edits::{GRAB_NOTE, SPLIT_NOTE};
use llamatron_model::objects::pattern::{INSERT_STEP, LOAD_OVER, REMOVE_STEP, SIZE};
use llamatron_model::pages::own_editors::StepRowEdit;

use crate::actions::UiUserAction;
use crate::window::UiWindow;

pub static ACTIONS: [UiUserAction; 16] = [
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
    UiUserAction::new(Command::PickProgression).doing(|window| window.pick_ready_made()),
    UiUserAction::new(Command::Size).doing(|window| window.run_on_pattern(&SIZE)),
    UiUserAction::new(Command::Manipulate).doing(|window| window.run_on_pattern(&MANIPULATE)),
    UiUserAction::new(Command::LoadOver).doing(|window| window.run_on_pattern(&LOAD_OVER)),
    UiUserAction::new(Command::Chord).doing(|window| window.pick_chord_on_roll()),
    UiUserAction::new(Command::Keyswitch).doing(|window| window.pick_keyswitches_on_roll()),
    UiUserAction::new(Command::Grab).doing(|window| on_roll(window, &GRAB_NOTE)),
    UiUserAction::new(Command::Split).doing(|window| on_roll(window, &SPLIT_NOTE)),
    UiUserAction::new(Command::SharpOrFlat).doing(|window| window.step_sharp_or_flat()),
    UiUserAction::new(Command::EntrySize).doing(|window| window.ask_entry_size()),
    UiUserAction::new(Command::HearVoice).doing(|window| window.hear_voice()),
    UiUserAction::new(Command::OpenInstrument).doing(|window| window.open_kit_instrument()),
];

/// An edit of the piano roll where its cursor is.
fn on_roll(window: &mut UiWindow, operation: &'static Operation) {
    window.act_on_roll(operation);
}
