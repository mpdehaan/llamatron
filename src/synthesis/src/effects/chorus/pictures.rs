// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chorus' picture: how late each of the circuit's lines plays the sound as its sweeps move it, from the sum that
//! the sound works out each control step.

use llamatron_core::editing::edited::SavedObject;

use super::settings::ChorusEffect;
use super::sound::{Chorus, CONTROL_SAMPLES};
use super::{text, AGE, CIRCUIT, DEPTH, SPEED};
use crate::pictures::{
    AxisUnit, DrawFunction, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry,
    PictureInputs, PicturePlan, PictureRoom, PointsSource, CURVE_POINTS,
};

/// How long the lines are followed, in seconds: a slow sweep's whole cycle at the circuits' own speed.
const DRAWN_SECONDS: f64 = 2.0;
/// The longest delay drawn, in seconds, over the deepest sweep of either circuit.
const LONGEST_DRAWN: f64 = 0.012;

pub(super) const PLAN: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    heading: text::MSG_DELAYS_PICTURE,
    source: PointsSource::Formula,
    moved_by: MovedBy::Only(&[CIRCUIT.id(), SPEED.id(), DEPTH.id(), AGE.id()]),
    room: PictureRoom::Tile,
    draw: DrawFunction::Curves(delays),
}]);

fn delays(inputs: &PictureInputs<'_>) -> Picture {
    let mut chorus = Chorus::compiled(&ChorusEffect::from_data(inputs.part), inputs.rate);
    let steps = (DRAWN_SECONDS * inputs.rate) as usize / CONTROL_SAMPLES;
    let each_step: Vec<Vec<f64>> = (0..steps).map(|_| chorus.step_delays()).collect();
    let line = |(place, label): (usize, &&'static str)| {
        let point = |column: usize| {
            let step = column * (steps - 1) / (CURVE_POINTS - 1);
            let seconds = ((step + 1) * CONTROL_SAMPLES) as f64 / inputs.rate;
            Some((seconds, each_step[step].get(place)? / inputs.rate))
        };
        let points: Vec<(f64, f64)> = (0..CURVE_POINTS).filter_map(point).collect();
        PictureCurve::line(label, points)
    };
    let curves = text::MSG_LINES.iter().enumerate().map(line);
    let up = PictureAxis::even(text::MSG_DELAY_AXIS, AxisUnit::Seconds, 0.0, LONGEST_DRAWN);
    let played = curves.filter(|curve| !curve.points.is_empty()).collect();
    Picture::new(PictureAxis::time(DRAWN_SECONDS), up, played)
}
