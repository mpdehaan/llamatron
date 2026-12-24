// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of a Snail: the path that each of its circuits takes, its X across and its Y up, as the circuit itself
//! steps it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::SavedObject as _;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

use super::settings::SnailModulator;
use super::sound::{path, CIRCUIT_COUNT};
use super::{text, SLOWER_SPEED, SLOWEST_SPEED, SLOW_SPEED};
use crate::pictures::text::MSG_ONLY_CURVE;
use crate::pictures::{
    DrawFunction, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry, PictureInputs,
    PictureKind, PicturePlan, PictureText, PointsSource, TextValue,
};
use crate::synth::modulators::ON;

/// How many trips between two switches of side a path is drawn over, and how many points it has.
const DRAWN_TRIPS: f64 = 6.0;
const PATH_POINTS: usize = 900;

/// A circuit as it is drawn: the text that names it with its speed, and the setting of the speed.
struct DrawnCircuit {
    text: &'static str,
    speed: &'static Setting<WholeKind>,
}

const DRAWN: [DrawnCircuit; CIRCUIT_COUNT] = [
    DrawnCircuit { text: text::MSG_SLOW_PATH, speed: &SLOW_SPEED },
    DrawnCircuit { text: text::MSG_SLOWER_PATH, speed: &SLOWER_SPEED },
    DrawnCircuit { text: text::MSG_SLOWEST_PATH, speed: &SLOWEST_SPEED },
];

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    heading: text::MSG_PATH_PICTURE,
    source: PointsSource::Measured,
    moved_by: MovedBy::Every,
    draw: DrawFunction::Several(path_pictures),
}]);

/// The path of each circuit; for a Snail that is off, the place at nothing where each stays.
fn path_pictures(inputs: &PictureInputs<'_>) -> Vec<Picture> {
    let modulator = SnailModulator::from_data(inputs.part);
    let snail = modulator.compiled();
    let picture = |(lane, drawn): (usize, &DrawnCircuit)| {
        let DrawnCircuit { text, speed } = *drawn;
        let points = match modulator.get(&ON) {
            true => path(&snail, lane, DRAWN_TRIPS, PATH_POINTS),
            false => vec![(0.0, 0.0)],
        };
        let value = TextValue::Setting(speed.format(), modulator.get(speed));
        let curves = vec![PictureCurve::line(MSG_ONLY_CURVE, points)];
        Picture::new(PictureAxis::level(-1.0, 1.0), PictureAxis::wave(1.0), curves)
            .drawn_as(PictureKind::Path)
            .with_caption(PictureText { text, value })
    };
    DRAWN.iter().enumerate().map(picture).collect()
}
