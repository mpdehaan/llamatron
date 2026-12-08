// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Helpers that the tracker's tests share.

pub(crate) mod scenarios;
pub(crate) mod screen_reader;
pub(crate) mod sets;
pub(crate) mod test_names;

use crate::keys::bindings::{Binding, Keys};
use crate::keys::shown::first_key;
use crate::keys::stepping::Step;
use crate::widgets::geometry::Area;
use crate::widgets::map::Map;

/// The larger of the two screens every page is held to fit, beside the smallest (`SMALL_WIDTH`, `SMALL_HEIGHT`).
pub(crate) const LARGE_WIDTH: usize = 160;
pub(crate) const LARGE_HEIGHT: usize = 50;

/// The key that steps a binding one way: its first back or forward key, or its first key where it does not step.
pub(crate) fn step_key(binding: &Binding, step: Step) -> &'static str {
    match (&binding.keys, step) {
        (Keys::Steps { back, .. }, Step::Back) => back[0],
        (Keys::Steps { forward, .. }, Step::Forward) => forward[0],
        _ => first_key(binding),
    }
}

/// Where a widget reported drawing the thing of an id; None where it drew none.
pub(crate) fn area_of(map: &Map, id: usize) -> Option<Area> {
    let spot = map.spots().iter().find(|spot| spot.id == id)?;
    Some(spot.area)
}
