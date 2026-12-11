// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's button bar: Insert scene, Insert track, Blank pattern, Fracture and Scene view, each with the tracker's
//! key, applying where the tracker's Arrange takes that key and greyed elsewhere on the grid. Scene view stays greyed
//! until it is built (after stage 4); the others change nothing until the window holds a set.

use llamatron_strings::text::window::{
    MSG_WINDOW_BLANK_PATTERN, MSG_WINDOW_FRACTURE, MSG_WINDOW_INSERT_SCENE,
    MSG_WINDOW_INSERT_TRACK, MSG_WINDOW_SCENE_VIEW,
};

use crate::actions::{
    applies_if, ActionId, ActionPlace, ActionStanding, BarGroup, ButtonBar, UserAction,
};
use crate::description::arrange::ArrangeDescription;
use crate::description::page::PageDescription;
use crate::keys::chords::{KEY_B, KEY_F, KEY_I, KEY_W};
use crate::window::cursor_place::CursorPlace;
use crate::window::UxWindow;

const ON_ARRANGE_BAR: ActionPlace = ActionPlace::Bar(ButtonBar::Arrange, BarGroup::Continues);

pub static ACTIONS: [UserAction; 5] = [
    UserAction::new(ActionId::InsertScene, MSG_WINDOW_INSERT_SCENE, &[KEY_I], ON_ARRANGE_BAR).when(
        |window| {
            on_arrange(window, |_, place| {
                matches!(place, CursorPlace::SceneHeader(_) | CursorPlace::Clip { .. })
            })
        },
    ),
    UserAction::new(ActionId::InsertTrack, MSG_WINDOW_INSERT_TRACK, &[KEY_I], ON_ARRANGE_BAR)
        .when(|window| on_arrange(window, |_, place| matches!(place, CursorPlace::TrackHeader(_)))),
    UserAction::new(ActionId::BlankPattern, MSG_WINDOW_BLANK_PATTERN, &[KEY_B], ON_ARRANGE_BAR)
        .when(|window| on_arrange(window, is_empty_cell)),
    UserAction::new(ActionId::Fracture, MSG_WINDOW_FRACTURE, &[KEY_F], ON_ARRANGE_BAR)
        .when(|window| on_arrange(window, |_, _| true)),
    UserAction::new(ActionId::SceneView, MSG_WINDOW_SCENE_VIEW, &[KEY_W], ON_ARRANGE_BAR)
        .when(|window| on_arrange(window, |_, _| false)),
];

/// An Arrange action's standing: applying where the cursor is on a place it acts on, greyed elsewhere on Arrange,
/// absent on any other page.
fn on_arrange(
    window: &UxWindow,
    acts_on: fn(&ArrangeDescription, &CursorPlace) -> bool,
) -> ActionStanding {
    let page = window.describe_page();
    let PageDescription::Arrange(arrange) = &page else {
        return ActionStanding::Absent;
    };
    applies_if(page.cursor_place().is_some_and(|place| acts_on(arrange, &place)))
}

/// Whether a place is a cell of the grid with no clip in it.
fn is_empty_cell(arrange: &ArrangeDescription, place: &CursorPlace) -> bool {
    match place {
        CursorPlace::Clip { track, scene } => arrange.clip_at(track, scene).is_none(),
        _ => false,
    }
}
