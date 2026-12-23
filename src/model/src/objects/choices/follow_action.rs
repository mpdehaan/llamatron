// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a clip does when it ends.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::file::constants::file_format::FollowActionWords;

/// What a clip does when it ends: follow its scene, play the next scene, or stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FollowAction {
    WithScene,
    Next,
    Off,
}

impl ClosedSet for FollowAction {
    const ALL: &'static [FollowAction] =
        &[FollowAction::WithScene, FollowAction::Next, FollowAction::Off];
    const WORDS: &'static [&'static str] =
        &[FollowActionWords::WITH_SCENE, FollowActionWords::NEXT, FollowActionWords::OFF];
    const ORDER: PickerOrder = PickerOrder::ByNameAfter(FollowActionWords::OFF);
}

/// Each action's word and the name a page shows it by.
pub static FOLLOW_ACTION_NAMES: &[(&str, &str)] = &[
    (FollowActionWords::WITH_SCENE, labels::MSG_WITH_SCENE_ACTION),
    (FollowActionWords::NEXT, labels::MSG_NEXT_ACTION),
    (FollowActionWords::OFF, labels::MSG_OFF_ACTION),
];
