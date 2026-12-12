// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's actions, with the tracker's keys, each applying where the tracker's Arrange takes its key and greyed
//! elsewhere on the grid: Insert scene, Fracture and Scene view are buttons; Insert track (on a track's heading) and
//! Blank pattern (on an empty cell) are keys alone, a track being added by the `+` column and a pattern made in the
//! sidebar. Scene view stays greyed until it is built (after stage 4); none changes anything until the window holds a
//! set. Song settings, the gear in the grid's corner with no key of its own (ENTER or a click on the corner), opens
//! the current song's page.

use llamatron_strings::text::window::ActionTitle;

use crate::actions::{applies_if, greyed_everywhere, ActionId, ActionStanding, UserAction};
use crate::description::page::PageDescription;
use crate::keys::chords::KeyChord;
use crate::window::cursor_place::CursorPlace;
use crate::window::UxWindow;

pub static ACTIONS: [UserAction; 6] = [
    UserAction::new(ActionId::InsertScene, ActionTitle::INSERT_SCENE, &[KeyChord::I])
        .when(on_scene_or_clip),
    UserAction::new(ActionId::InsertTrack, ActionTitle::INSERT_TRACK, &[KeyChord::I])
        .when(on_track_heading),
    UserAction::new(ActionId::BlankPattern, ActionTitle::BLANK_PATTERN, &[KeyChord::B])
        .when(on_empty_cell),
    UserAction::new(ActionId::Fracture, ActionTitle::FRACTURE, &[KeyChord::F]),
    UserAction::new(ActionId::SceneView, ActionTitle::SCENE_VIEW, &[KeyChord::W])
        .when(greyed_everywhere),
    UserAction::new(ActionId::SongSettings, ActionTitle::SONG_SETTINGS, &[]).doing(|window, _| {
        window.open_song_settings();
        Vec::new()
    }),
];

/// Applying where the cursor is on Arrange's place that is one of a kind, greyed elsewhere.
fn on_place(
    window: &UxWindow,
    is_kind: fn(&PageDescription, &CursorPlace) -> bool,
) -> ActionStanding {
    let page = window.describe_page();
    applies_if(page.cursor_place().is_some_and(|place| is_kind(&page, &place)))
}

fn on_scene_or_clip(window: &UxWindow) -> ActionStanding {
    on_place(window, |_, place| {
        matches!(place, CursorPlace::SceneHeader(_) | CursorPlace::Clip { .. })
    })
}

fn on_track_heading(window: &UxWindow) -> ActionStanding {
    on_place(window, |_, place| matches!(place, CursorPlace::TrackHeader(_)))
}

/// Applying where the cursor is on a cell of the grid with no clip in it.
fn on_empty_cell(window: &UxWindow) -> ActionStanding {
    on_place(window, |page, place| match (page, place) {
        (PageDescription::Arrange(arrange), CursorPlace::Clip { track, scene }) => {
            arrange.clip_at(track, scene).is_none()
        }
        _ => false,
    })
}
