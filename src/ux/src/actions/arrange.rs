// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's button bar: Insert scene, Fracture and Scene view, each with the tracker's key, applying where the
//! tracker's Arrange takes that key and greyed elsewhere on the grid. A track is added by the `+` column and moved by
//! dragging, a pattern made in the sidebar's Patterns mode, so neither has a button. Scene view stays greyed until it
//! is built (after stage 4); the others change nothing until the window holds a set.

use llamatron_strings::text::window::{
    MSG_WINDOW_FRACTURE, MSG_WINDOW_INSERT_SCENE, MSG_WINDOW_SCENE_VIEW,
};

use crate::actions::{
    applies_if, ActionId, ActionPlace, ActionStanding, BarGroup, ButtonBar, UserAction,
};
use crate::description::page::PageDescription;
use crate::keys::chords::{KEY_F, KEY_I, KEY_W};
use crate::window::cursor_place::CursorPlace;
use crate::window::UxWindow;

const ON_ARRANGE_BAR: ActionPlace = ActionPlace::Bar(ButtonBar::Arrange, BarGroup::Continues);

pub static ACTIONS: [UserAction; 3] = [
    UserAction::new(ActionId::InsertScene, MSG_WINDOW_INSERT_SCENE, &[KEY_I], ON_ARRANGE_BAR).when(
        |window| {
            on_arrange(window, |place| {
                matches!(place, CursorPlace::SceneHeader(_) | CursorPlace::Clip { .. })
            })
        },
    ),
    UserAction::new(ActionId::Fracture, MSG_WINDOW_FRACTURE, &[KEY_F], ON_ARRANGE_BAR)
        .when(|window| on_arrange(window, |_| true)),
    UserAction::new(ActionId::SceneView, MSG_WINDOW_SCENE_VIEW, &[KEY_W], ON_ARRANGE_BAR)
        .when(|window| on_arrange(window, |_| false)),
];

/// An Arrange action's standing: applying where the cursor is on a place it acts on, greyed elsewhere on Arrange,
/// absent on any other page.
fn on_arrange(window: &UxWindow, acts_on: fn(&CursorPlace) -> bool) -> ActionStanding {
    let page = window.describe_page();
    if !matches!(page, PageDescription::Arrange(_)) {
        return ActionStanding::Absent;
    }
    applies_if(page.cursor_place().is_some_and(|place| acts_on(&place)))
}
