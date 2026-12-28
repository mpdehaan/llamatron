// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of a Snail: the path that each of its circuits takes, its X across and its Y up, as the circuit itself
//! steps it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::SavedObject as _;

use super::settings::SnailModulator;
use super::sound::{path, CIRCUIT_COUNT};
use super::{text, SLOWER_SPEED, SLOWEST_SPEED, SLOW_SPEED};
use crate::pictures::text::MSG_ONLY_CURVE;
use crate::pictures::{
    DrawFunction, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry, PictureInputs,
    PictureKind, PicturePlan, PictureRoom, PointsSource,
};
use crate::synth::modulators::ON;

/// How many trips between two switches of side a path is drawn over, and how many points it has.
const DRAWN_TRIPS: f64 = 6.0;
const PATH_POINTS: usize = 900;

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    heading: text::MSG_PATH_PICTURE,
    source: PointsSource::Measured,
    moved_by: MovedBy::EveryBut(&[SLOW_SPEED.id(), SLOWER_SPEED.id(), SLOWEST_SPEED.id()]),
    room: PictureRoom::Tile,
    draw: DrawFunction::Several(path_pictures),
}]);

/// The path of each circuit; for a Snail that is off, the place at nothing where each stays.
fn path_pictures(inputs: &PictureInputs<'_>) -> Vec<Picture> {
    let modulator = SnailModulator::from_data(inputs.part);
    let snail = modulator.compiled();
    let picture = |lane: usize| {
        let points = match modulator.get(&ON) {
            true => path(&snail, lane, DRAWN_TRIPS, PATH_POINTS),
            false => vec![(0.0, 0.0)],
        };
        let curves = vec![PictureCurve::line(MSG_ONLY_CURVE, points)];
        Picture::new(PictureAxis::level(-1.0, 1.0), PictureAxis::wave(1.0), curves)
            .drawn_as(PictureKind::Path)
    };
    (0..CIRCUIT_COUNT).map(picture).collect()
}
