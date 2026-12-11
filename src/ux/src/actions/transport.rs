// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The top bar's buttons, the same on every page: Preview pattern, then Play, which is Listen where the page has
//! something of its own to listen to, then Stop and Silence everything. Play and Listen are lit while something plays,
//! when Space or L stops it.

use llamatron_strings::text::window::{
    MSG_WINDOW_LISTEN, MSG_WINDOW_PLAY, MSG_WINDOW_PREVIEW_PATTERN, MSG_WINDOW_SILENCE,
    MSG_WINDOW_STOP,
};

use crate::actions::instrument::is_on_instrument_side;
use crate::actions::{
    applies_if, ActionId, ActionPlace, ActionStanding, BarGroup, ButtonBar, UserAction,
};
use crate::keys::chords::{KEY_CTRL_T, KEY_L, KEY_P, KEY_SPACE};
use crate::window::engine_request::EngineRequest;
use crate::window::UxWindow;

const ON_TOP_BAR: ActionPlace = ActionPlace::Bar(ButtonBar::Top, BarGroup::Continues);

pub static ACTIONS: [UserAction; 5] = [
    UserAction::new(ActionId::PreviewPattern, MSG_WINDOW_PREVIEW_PATTERN, &[KEY_P], ON_TOP_BAR)
        .when(|window| applies_if(is_on_instrument_side(window))),
    UserAction::new(ActionId::Play, MSG_WINDOW_PLAY, &[KEY_SPACE], ON_TOP_BAR)
        .when(|window| play_standing(window, ActionId::Play))
        .doing(play),
    UserAction::new(ActionId::Listen, MSG_WINDOW_LISTEN, &[KEY_L], ON_TOP_BAR)
        .when(|window| play_standing(window, ActionId::Listen))
        .doing(play),
    UserAction::new(ActionId::Stop, MSG_WINDOW_STOP, &[KEY_SPACE, KEY_L], ON_TOP_BAR)
        .when(|window| applies_if(window.is_playing()))
        .doing(stop),
    UserAction::new(ActionId::Silence, MSG_WINDOW_SILENCE, &[KEY_CTRL_T], ON_TOP_BAR).doing(stop),
];

/// The standing of Play or of Listen: on a page that has something of its own to listen to, Listen stands in Play's
/// place; lit while something plays.
fn play_standing(window: &UxWindow, action: ActionId) -> ActionStanding {
    let listens = window.page_address().is_listened_to();
    if listens != (action == ActionId::Listen) {
        ActionStanding::Absent
    } else if window.is_playing() {
        ActionStanding::Lit
    } else {
        ActionStanding::Applies
    }
}

fn play(window: &mut UxWindow) -> Vec<EngineRequest> {
    window.play();
    Vec::new()
}

fn stop(window: &mut UxWindow) -> Vec<EngineRequest> {
    window.stop();
    Vec::new()
}
