// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's actions, with the tracker's keys, each applying where the tracker's Arrange takes its key and greyed
//! elsewhere on the grid: Insert scene, Fracture and Scene view are buttons; Insert track (on a track's heading) and
//! Blank pattern (on an empty cell) are keys alone, a track being added by the `+` column and a pattern made in the
//! sidebar. Scene view stays greyed until it is built (after stage 4); none changes anything until the window holds a
//! set.

use llamatron_strings::text::window::ActionTitle;

use crate::actions::{applies_if, greyed_everywhere, UiActionId, UiActionStanding, UiUserAction};
use crate::description::page::UiPageDescription;
use crate::keys::chords::UiKeyChord;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::UiWindow;

pub static ACTIONS: [UiUserAction; 5] = [
    UiUserAction::new(UiActionId::InsertScene, ActionTitle::INSERT_SCENE, &[UiKeyChord::I])
        .when(on_scene_or_clip),
    UiUserAction::new(UiActionId::InsertTrack, ActionTitle::INSERT_TRACK, &[UiKeyChord::I])
        .when(on_track_heading),
    UiUserAction::new(UiActionId::BlankPattern, ActionTitle::BLANK_PATTERN, &[UiKeyChord::B])
        .when(on_empty_cell),
    UiUserAction::new(UiActionId::Fracture, ActionTitle::FRACTURE, &[UiKeyChord::F]),
    UiUserAction::new(UiActionId::SceneView, ActionTitle::SCENE_VIEW, &[UiKeyChord::W])
        .when(greyed_everywhere),
];

/// Applying where the cursor is on Arrange's place that is one of a kind, greyed elsewhere.
fn on_place(
    window: &UiWindow,
    is_kind: fn(&UiPageDescription, &UiCursorPlace) -> bool,
) -> UiActionStanding {
    let page = window.describe_page();
    applies_if(page.cursor_place().is_some_and(|place| is_kind(&page, &place)))
}

fn on_scene_or_clip(window: &UiWindow) -> UiActionStanding {
    on_place(window, |_, place| {
        matches!(place, UiCursorPlace::SceneHeader(_) | UiCursorPlace::Clip { .. })
    })
}

fn on_track_heading(window: &UiWindow) -> UiActionStanding {
    on_place(window, |_, place| matches!(place, UiCursorPlace::TrackHeader(_)))
}

/// Applying where the cursor is on a cell of the grid with no clip in it.
fn on_empty_cell(window: &UiWindow) -> UiActionStanding {
    on_place(window, |page, place| match (page, place) {
        (UiPageDescription::Arrange(arrange), UiCursorPlace::Clip { track, scene }) => {
            arrange.clip_at(track, scene).is_none()
        }
        _ => false,
    })
}
