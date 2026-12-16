// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's Instrument side's actions, with the tracker's keys: Reset part puts back the part of the sound under the
//! cursor, after asking, where the cursor is on one; Keyswitch map is not built yet.

use llamatron_model::commands::command::Command;

use crate::actions::UiUserAction;

pub static ACTIONS: [UiUserAction; 2] = [
    UiUserAction::new(Command::KeyswitchMap),
    UiUserAction::new(Command::ResetPart).doing(|window, _| window.ask_reset_part()),
];
