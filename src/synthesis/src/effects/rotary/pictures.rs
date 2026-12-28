// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Rotary's picture: how fast its two rotors turn as its speed changes from slow to fast and back, from the step
//! that the sound takes, and how fast its horn turns at the speed it is set to.

use llamatron_core::editing::edited::SavedObject;

use super::settings::RotaryEffect;
use super::sound::RotorTurns;
use super::{text, ACCELERATION, DRUM_SPEED, SPEED};
use crate::pictures::{
    AxisUnit, DrawFunction, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry,
    PictureInputs, PicturePlan, PictureRoom, PointsSource, CURVE_POINTS,
};

/// How long the rotors are followed, in seconds, half of it speeding up and half slowing down.
const DRAWN_SECONDS: f64 = 12.0;
/// The fastest turning drawn, in turns a second, over the horn's own fastest.
const FASTEST_DRAWN: f64 = 8.0;

pub(super) const PLAN: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    heading: text::MSG_TURNS_PICTURE,
    source: PointsSource::Formula,
    moved_by: MovedBy::Only(&[SPEED.id(), DRUM_SPEED.id(), ACCELERATION.id()]),
    room: PictureRoom::Tile,
    draw: DrawFunction::Curves(turns),
}]);

fn turns(inputs: &PictureInputs<'_>) -> Picture {
    let effect = RotaryEffect::from_data(inputs.part);
    let RotorTurns { horn, drum, horn_set } = RotorTurns::of(&effect, DRAWN_SECONDS, CURVE_POINTS);
    let across = PictureAxis::time(DRAWN_SECONDS);
    let along = |label: &'static str, turns: Vec<f64>| {
        PictureCurve::line(label, across.places(CURVE_POINTS).zip(turns).collect())
    };
    let up = PictureAxis::even(text::MSG_TURNS_AXIS, AxisUnit::TurnsASecond, 0.0, FASTEST_DRAWN);
    let curves = vec![
        along(text::MSG_HORN, horn),
        along(text::MSG_DRUM, drum),
        PictureCurve::line(
            text::MSG_HORN_SET,
            vec![(across.low, horn_set), (across.high, horn_set)],
        ),
    ];
    Picture::new(across, up, curves)
}
