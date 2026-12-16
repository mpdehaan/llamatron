// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's actions, with the tracker's keys, each applying where the tracker's Arrange takes its key and greyed
//! elsewhere on the grid: Insert scene, Fracture and Scene view are buttons; the others are keys alone. ENTER on an
//! empty cell adds a clip and opens its pattern where it is new, P adds one staying on Arrange, B adds one of a new
//! blank pattern; ENTER on a `+` adds a track or a scene; on a scene's or a track's header N renames; M and S mute
//! and solo the track of the column the cursor is in. Copy, Cut, Paste and Delete are the window's Edit items. Scene view stays greyed until it is built (after
//! stage 4).

use llamatron_model::commands::command::Command;
use llamatron_model::objects::song::clip_patterns::{ADD_CLIP, ADD_CLIP_HERE, BLANK_CLIP};

use crate::actions::UiUserAction;

pub static ACTIONS: [UiUserAction; 13] = [
    UiUserAction::new(Command::InsertScene).doing(|window, _| window.insert_scene()),
    UiUserAction::new(Command::InsertTrack).doing(|window, _| window.insert_track()),
    UiUserAction::new(Command::BlankPattern).doing(|window, _| window.run_on_arranged(&BLANK_CLIP)),
    UiUserAction::new(Command::Fracture).doing(|window, _| window.ask_fracture()),
    UiUserAction::new(Command::SceneView),
    UiUserAction::new(Command::AddClip).doing(|window, _| window.run_on_arranged(&ADD_CLIP)),
    UiUserAction::new(Command::AddPattern)
        .doing(|window, _| window.run_on_arranged(&ADD_CLIP_HERE)),
    UiUserAction::new(Command::AddTrack).doing(|window, _| window.insert_track()),
    UiUserAction::new(Command::AddScene).doing(|window, _| window.insert_scene()),
    UiUserAction::new(Command::Mute).doing(|window, _| window.switch_mute()),
    UiUserAction::new(Command::Solo).doing(|window, _| window.switch_solo()),
    UiUserAction::new(Command::RenameTrack).doing(|window, _| window.ask_rename()),
    UiUserAction::new(Command::RenameScene).doing(|window, _| window.ask_rename()),
];
