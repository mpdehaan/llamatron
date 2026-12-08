// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a clip does when it ends.

use llamatron_names::file_format;
use llamatron_strings::labels;

use crate::objects::named_choice::NamedChoice;

/// What a clip does when it ends: follow its scene, play the next scene, or stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FollowAction {
    WithScene,
    Next,
    Off,
}

impl NamedChoice for FollowAction {
    fn every() -> &'static [FollowAction] {
        &[
            FollowAction::WithScene,
            FollowAction::Next,
            FollowAction::Off,
        ]
    }

    fn word(self) -> &'static str {
        match self {
            FollowAction::WithScene => file_format::FollowAction::WITH_SCENE,
            FollowAction::Next => file_format::FollowAction::NEXT,
            FollowAction::Off => file_format::FollowAction::OFF,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            FollowAction::WithScene => labels::MSG_WITH_SCENE_ACTION,
            FollowAction::Next => labels::MSG_NEXT_ACTION,
            FollowAction::Off => labels::MSG_OFF_ACTION,
        }
    }
}
