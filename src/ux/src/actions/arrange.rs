// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's actions, with the tracker's keys, each applying where the tracker's Arrange takes its key and greyed
//! elsewhere on the grid: Insert scene, Fracture and Scene view are buttons; the others are keys alone. ENTER on an
//! empty cell adds a clip and opens its pattern where it is new, P adds one staying on Arrange, B adds one of a new
//! blank pattern; ENTER on a `+` adds a track or a scene; on a scene's or a track's header N renames; M and S mute
//! and solo the track of the column the cursor is in. Copy, Cut, Paste and Delete are the window's Edit items. Scene view stays greyed until it is built (after
//! stage 4).

use llamatron_strings::text::window::ActionTitle;

use crate::actions::{applies_if, greyed_everywhere, UiActionId, UiActionStanding, UiUserAction};
use crate::keys::chords::UiKeyChord;
use crate::window::arrange_edits::UiAfterPattern;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::UiWindow;

pub static ACTIONS: [UiUserAction; 13] = [
    UiUserAction::new(UiActionId::InsertScene, ActionTitle::INSERT_SCENE, &[UiKeyChord::I])
        .when(on_scene_or_clip)
        .doing(|window, _| {
            window.insert_scene();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::InsertTrack, ActionTitle::INSERT_TRACK, &[UiKeyChord::I])
        .when(on_track_heading)
        .doing(|window, _| {
            window.insert_track();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::BlankPattern, ActionTitle::BLANK_PATTERN, &[UiKeyChord::B])
        .when(on_empty_cell)
        .doing(|window, _| {
            window.add_blank_clip_under_cursor();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::Fracture, ActionTitle::FRACTURE, &[UiKeyChord::F]).doing(
        |window, _| {
            window.ask_fracture();
            Vec::new()
        },
    ),
    UiUserAction::new(UiActionId::SceneView, ActionTitle::SCENE_VIEW, &[UiKeyChord::W])
        .when(greyed_everywhere),
    UiUserAction::new(UiActionId::AddClip, ActionTitle::ADD_CLIP, &[UiKeyChord::ENTER])
        .when(|window| applies_if(window.is_on_clip() == Some(false)))
        .doing(|window, _| {
            window.ask_clip_pattern(UiAfterPattern::OpensPattern);
            Vec::new()
        }),
    UiUserAction::new(UiActionId::AddPattern, ActionTitle::ADD_PATTERN, &[UiKeyChord::P])
        .when(|window| applies_if(window.is_on_clip() == Some(false)))
        .doing(|window, _| {
            window.ask_clip_pattern(UiAfterPattern::StaysOnArrange);
            Vec::new()
        }),
    UiUserAction::new(UiActionId::AddTrack, ActionTitle::ADD_TRACK, &[UiKeyChord::ENTER])
        .when(|window| {
            applies_if(matches!(window.arrange_place(), Some(UiCursorPlace::AddTrack { .. })))
        })
        .doing(|window, _| {
            window.insert_track();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::AddScene, ActionTitle::ADD_SCENE, &[UiKeyChord::ENTER])
        .when(|window| applies_if(window.arrange_place() == Some(UiCursorPlace::AddScene)))
        .doing(|window, _| {
            window.insert_scene();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::Mute, ActionTitle::MUTE, &[UiKeyChord::M])
        .when(|window| applies_if(window.cursor_track().is_some()))
        .doing(|window, _| {
            window.switch_mute();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::Solo, ActionTitle::SOLO, &[UiKeyChord::S])
        .when(|window| applies_if(window.cursor_track().is_some()))
        .doing(|window, _| {
            window.switch_solo();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::RenameTrack, ActionTitle::RENAME_TRACK, &[UiKeyChord::N])
        .when(on_track_heading)
        .doing(|window, _| {
            window.ask_rename();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::RenameScene, ActionTitle::RENAME_SCENE, &[UiKeyChord::N])
        .when(on_scene_heading)
        .doing(|window, _| {
            window.ask_rename();
            Vec::new()
        }),
];

fn on_scene_or_clip(window: &UiWindow) -> UiActionStanding {
    applies_if(matches!(
        window.arrange_place(),
        Some(UiCursorPlace::SceneHeader(_) | UiCursorPlace::Clip { .. } | UiCursorPlace::AddScene)
    ))
}

fn on_track_heading(window: &UiWindow) -> UiActionStanding {
    applies_if(matches!(window.arrange_place(), Some(UiCursorPlace::TrackHeader(_))))
}

fn on_scene_heading(window: &UiWindow) -> UiActionStanding {
    applies_if(matches!(window.arrange_place(), Some(UiCursorPlace::SceneHeader(_))))
}

/// Applying where the cursor is on a cell of the grid with no clip in it.
fn on_empty_cell(window: &UiWindow) -> UiActionStanding {
    applies_if(window.is_on_clip() == Some(false))
}
