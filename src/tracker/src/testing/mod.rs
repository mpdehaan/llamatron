// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Helpers that the tracker's tests share.

pub(crate) mod scenarios;
use llamatron_screen_reader::reader::press;
use llamatron_session::drawing::geometry::WidgetArea;
use llamatron_session::drawing::map::Map;
pub(crate) use llamatron_session::testing::{sets, test_names};

use crate::keybindings::PromptDialog as PromptKeys;
use crate::keys::bindings::{Binding, Keys};
use crate::keys::shown::first_key;
use crate::keys::stepping::StepWay;
use crate::main::tracker::Tracker;

/// The larger of the two screens every page is held to fit, beside the smallest (`SMALL_WIDTH`, `SMALL_HEIGHT`).
pub(crate) const LARGE_WIDTH: usize = 160;
pub(crate) const LARGE_HEIGHT: usize = 50;

/// The key that steps a binding one way: its first back or forward key, or its first key where it does not step.
pub(crate) fn step_key(binding: &Binding, step: StepWay) -> &'static str {
    match (&binding.keys, step) {
        (Keys::Steps { back, .. }, StepWay::Back) => back[0],
        (Keys::Steps { forward, .. }, StepWay::Forward) => forward[0],
        _ => first_key(binding),
    }
}

/// Type a new name into the prompt that shows an old one: the old erased, the new typed, then DONE.
pub(crate) fn type_name(tracker: &mut Tracker, old: &str, new: &str) {
    for _ in old.chars() {
        press(tracker, &PromptKeys::ERASE);
    }
    for character in new.chars() {
        tracker.press(&character.to_string());
    }
    press(tracker, &PromptKeys::DONE);
}

/// Where a widget reported drawing the thing of an id; None where it drew none.
pub(crate) fn area_of(map: &Map, id: usize) -> Option<WidgetArea> {
    let spot = map.spots().iter().find(|spot| spot.id == id)?;
    Some(spot.area)
}
