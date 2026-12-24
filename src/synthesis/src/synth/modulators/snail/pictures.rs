// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The picture of a Snail: the path that its Slow circuit takes over two minutes, its X across and its Y up, as the
//! circuit itself steps it, with a ring where the path ends.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::SavedObject as _;

use super::settings::SnailModulator;
use super::sound::slow_path;
use super::{text, SLOW, SLOW_SPEED};
use crate::pictures::{
    DrawFunction, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry, PictureInputs,
    PicturePlan, PointsSource,
};
use crate::synth::modulators::ON;

/// How long the path drawn lasts, in seconds, and how many points it has.
const DRAWN_SECONDS: f64 = 120.0;
const PATH_POINTS: usize = 2400;
/// The points where the path's second and third pieces start.
const HALF_WAY: usize = PATH_POINTS / 2;
const THREE_QUARTERS: usize = PATH_POINTS * 3 / 4;

/// The other circuits are too slow to show their paths, so only Slow's settings and the switch move the picture.
pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    heading: text::MSG_PATH_PICTURE,
    source: PointsSource::Measured,
    moved_by: MovedBy::Only(const { &[SLOW.id(), SLOW_SPEED.id(), ON.id()] }),
    draw: DrawFunction::Curves(path_picture),
}]);

/// The path in three pieces, its first minute and then two halves of one, and the place where it ends; that place alone,
/// at nothing, for a Snail that is off.
fn path_picture(inputs: &PictureInputs<'_>) -> Picture {
    let modulator = SnailModulator::from_data(inputs.part);
    let across = PictureAxis::level(-1.0, 1.0);
    let up = PictureAxis::wave(1.0);
    if !modulator.get(&ON) {
        return Picture::new(across, up, vec![PictureCurve::ring(text::MSG_PATH_END, (0.0, 0.0))]);
    }
    let path = slow_path(&modulator.compiled(), DRAWN_SECONDS, PATH_POINTS);
    let end = path.last().copied().unwrap_or_default();
    let curves = vec![
        PictureCurve::path(text::MSG_PATH_START, path[..HALF_WAY].to_vec()),
        PictureCurve::path(text::MSG_PATH_MIDDLE, path[HALF_WAY - 1..THREE_QUARTERS].to_vec()),
        PictureCurve::path(text::MSG_PATH_LAST, path[THREE_QUARTERS - 1..].to_vec()),
        PictureCurve::ring(text::MSG_PATH_END, end),
    ];
    Picture::new(across, up, curves)
}
