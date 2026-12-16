// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's actions: Next tab shows the page's next tab, after its last its first; Insert step and
//! Remove step act on the steps of the page shown, a setting's own editor's row or a pattern's Grid tab, Remove step
//! never on the fewest steps nor on a drum's notes, whose letters take its key; Cell length makes an own editor's cells
//! the next length they may be, after the last the first, and Ready-made asks an own editor's choice of ready-made rows,
//! such as an Accompaniment's bars; Size, Munge and Load over edit the whole pattern; the others
//! are not built yet. Chord,
//! Keyswitch, Grab, Split, Sharp or flat, Entry size and Adjust act on the piano roll alone
//! (Sharp or flat and Adjust the user, 2026-12-12): Adjust's `[` shortens the note under the cursor and `]` lengthens
//! it by a step, Entry size asks the entry size, Chord opens the Chord dialog on the note under the cursor (putting one
//! there first where there is none) and Keyswitch the Keyswitch dialog.

use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::Operation;
use llamatron_model::objects::pattern::munge_table::MUNGE;
use llamatron_model::objects::pattern::note_edits::{
    GRAB_NOTE, LENGTHEN_NOTE, SHORTEN_NOTE, SPLIT_NOTE,
};
use llamatron_model::objects::pattern::{INSERT_STEP, LOAD_OVER, REMOVE_STEP, SIZE};
use llamatron_model::pages::own_editors::StepRowEdit;
use llamatron_session::input::key::Key;

use crate::actions::UiUserAction;
use crate::window::UiWindow;

pub static ACTIONS: [UiUserAction; 18] = [
    UiUserAction::new(Command::NextTab).doing(|window, _| {
        window.show_next_tab();
    }),
    UiUserAction::new(Command::InsertStep).doing(|window, _| {
        if !window.edit_own_steps(StepRowEdit::Insert) {
            window.run_on_step(&INSERT_STEP);
        }
    }),
    UiUserAction::new(Command::RemoveStep).doing(|window, _| {
        if !window.edit_own_steps(StepRowEdit::Remove) {
            window.run_on_step(&REMOVE_STEP);
        }
    }),
    UiUserAction::new(Command::CellLength).doing(|window, _| {
        window.edit_own_steps(|_| StepRowEdit::NextCellLength);
    }),
    UiUserAction::new(Command::ReadyMade).doing(|window, _| window.pick_ready_made()),
    UiUserAction::new(Command::PickProgression).doing(|window, _| window.pick_ready_made()),
    UiUserAction::new(Command::Size).doing(|window, _| window.run_on_pattern(&SIZE)),
    UiUserAction::new(Command::Munge).doing(|window, _| window.run_on_pattern(&MUNGE)),
    UiUserAction::new(Command::LoadOver).doing(|window, _| window.run_on_pattern(&LOAD_OVER)),
    UiUserAction::new(Command::Chord).doing(|window, _| window.pick_chord_on_roll()),
    UiUserAction::new(Command::Keyswitch).doing(|window, _| window.pick_keyswitches_on_roll()),
    UiUserAction::new(Command::Grab).doing(|window, _| on_roll(window, &GRAB_NOTE)),
    UiUserAction::new(Command::Split).doing(|window, _| on_roll(window, &SPLIT_NOTE)),
    UiUserAction::new(Command::SharpOrFlat).doing(|window, _| window.step_sharp_or_flat()),
    UiUserAction::new(Command::EntrySize).doing(|window, _| window.ask_entry_size()),
    UiUserAction::new(Command::Adjust).doing(|window, key| match key {
        Some(Key::Character('[')) => on_roll(window, &SHORTEN_NOTE),
        Some(Key::Character(']')) => on_roll(window, &LENGTHEN_NOTE),
        _ => {}
    }),
    UiUserAction::new(Command::HearVoice).doing(|window, _| window.hear_voice()),
    UiUserAction::new(Command::OpenInstrument).doing(|window, _| window.open_kit_instrument()),
];

/// An edit of the piano roll where its cursor is.
fn on_roll(window: &mut UiWindow, operation: &'static Operation) {
    window.act_on_roll(operation);
}
