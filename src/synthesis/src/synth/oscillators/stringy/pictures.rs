// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Stringy's own picture: how a note swells in over its Crescendo and dies away over its Sustain, from the step that
//! the sound takes.

use llamatron_core::editing::edited::SavedObject;

use super::settings::StringyOscillators;
use super::sound::Stringy;
use super::{text, CRESCENDO, SUSTAIN};
use crate::pictures::measures::wave_curve;
use crate::pictures::text::MSG_ONLY_CURVE;
use crate::pictures::{
    DrawFunction, MovedBy, Picture, PictureAxis, PictureEntry, PictureInputs, PictureRoom,
    PointsSource,
};

/// How long the drawn note's key is down, and the longest that its end is followed, in seconds.
pub(super) const KEY_DOWN_SECONDS: f64 = 1.0;
const LONGEST_END_SECONDS: f64 = 10.0;

pub(super) const SWELL: PictureEntry = PictureEntry {
    heading: text::MSG_SWELL_PICTURE,
    source: PointsSource::Formula,
    moved_by: MovedBy::Only(&[CRESCENDO.id(), SUSTAIN.id()]),
    room: PictureRoom::Tile,
    draw: DrawFunction::Curves(swell),
};

fn swell(inputs: &PictureInputs<'_>) -> Picture {
    let stringy = Stringy::compiled(&StringyOscillators::from_data(inputs.part), inputs.rate);
    let key_down = (KEY_DOWN_SECONDS * inputs.rate) as usize;
    let most = key_down + (LONGEST_END_SECONDS * inputs.rate) as usize;
    let levels = stringy.contour_over(key_down, most);
    let across = PictureAxis::time(levels.len() as f64 / inputs.rate);
    let curve = wave_curve(MSG_ONLY_CURVE, &levels, inputs.rate);
    Picture::new(across, PictureAxis::level(0.0, 1.0), vec![curve])
}
