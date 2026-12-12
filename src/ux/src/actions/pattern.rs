// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's actions, with the tracker's keys: Steps or piano roll shows the page's other view; the others
//! are not built yet.

use llamatron_strings::text::window::ActionTitle;

use crate::actions::{ActionId, UserAction};
use crate::keys::chords::KeyChord;

pub static ACTIONS: [UserAction; 13] = [
    UserAction::new(ActionId::StepsOrPianoRoll, ActionTitle::STEPS_OR_PIANO_ROLL, &[KeyChord::TAB])
        .doing(|window, _| {
            window.show_next_view();
            Vec::new()
        }),
    UserAction::new(ActionId::InsertStep, ActionTitle::INSERT_STEP, &[KeyChord::I]),
    UserAction::new(ActionId::RemoveStep, ActionTitle::REMOVE_STEP, &[KeyChord::D]),
    UserAction::new(ActionId::Size, ActionTitle::SIZE, &[KeyChord::S]),
    UserAction::new(ActionId::Munge, ActionTitle::MUNGE, &[KeyChord::M]),
    UserAction::new(ActionId::Reconfigure, ActionTitle::RECONFIGURE, &[KeyChord::R]),
    UserAction::new(ActionId::LoadOver, ActionTitle::LOAD_OVER, &[KeyChord::O]),
    UserAction::new(ActionId::Chord, ActionTitle::CHORD, &[KeyChord::H]),
    UserAction::new(ActionId::Keyswitch, ActionTitle::KEYSWITCH, &[KeyChord::K]),
    UserAction::new(ActionId::Grab, ActionTitle::GRAB, &[KeyChord::G]),
    UserAction::new(ActionId::Split, ActionTitle::SPLIT, &[KeyChord::X]),
    UserAction::new(ActionId::SharpOrFlat, ActionTitle::SHARP_OR_FLAT, &[KeyChord::PERIOD]),
    UserAction::new(ActionId::EntrySize, ActionTitle::ENTRY_SIZE, &[KeyChord::E]),
];
