// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's foot's actions, each belonging to some of its modes (1121 A, 1159 A and the feedback on S6): Add,
//! with the tracker's key for adding, wherever a mode's list can be added to (Scales, Patterns, Grooves, Generators);
//! and the Patterns mode's Group, with the tracker's key, on a pattern's row, which also takes a pattern out of its
//! group. The lists stand sorted by name always, so no list has a Sort.

use llamatron_model::commands::command::Command;

use crate::actions::UiUserAction;

pub static ACTIONS: [UiUserAction; 2] = [
    UiUserAction::new(Command::Add).doing(|window, _| window.add_to_list()),
    UiUserAction::new(Command::Group).doing(|window, _| window.group_row()),
];
