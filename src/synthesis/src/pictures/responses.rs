// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The picture of how loud a filter or an equalizer passes each frequency.

use super::{
    text, DrawFunction, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry, PictureInputs,
    PointsSource, FREQUENCY, RESPONSE_POINTS,
};
use crate::dsp::response::{decibels_of, Response};

/// The levels a filter's response is drawn between, which a steep slope falls through and a sharp resonance rises
/// into, and those of an equalizer's, whose lift and cut are as large, in decibels: near ones where its curve is
/// between them, and else far ones.
pub(crate) const FILTERED: PictureAxis = PictureAxis::decibels(-48.0, 24.0);
const EQUALIZED_NEAR: PictureAxis = PictureAxis::decibels(-12.0, 12.0);
const EQUALIZED_FAR: PictureAxis = PictureAxis::decibels(-24.0, 24.0);

/// The entry of a component's response, worked out by a formula.
pub(crate) const fn entry(
    moved_by: MovedBy,
    draw: fn(&PictureInputs<'_>) -> Picture,
) -> PictureEntry {
    entry_drawn_by(moved_by, DrawFunction::Curves(draw))
}

pub(crate) const fn entry_drawn_by(moved_by: MovedBy, draw: DrawFunction) -> PictureEntry {
    PictureEntry { heading: text::MSG_RESPONSE, source: PointsSource::Formula, moved_by, draw }
}

/// The curve of a response under a name, over the frequencies of an axis.
pub(crate) fn curve(
    label: &'static str,
    across: &PictureAxis,
    response: impl Fn(f64) -> Response,
) -> PictureCurve {
    PictureCurve::along(label, across, RESPONSE_POINTS, |hertz| decibels_of(response(hertz)))
}

/// The picture of one response between some levels.
pub(crate) fn picture(up: PictureAxis, response: impl Fn(f64) -> Response) -> Picture {
    Picture::new(FREQUENCY, up, vec![curve(text::MSG_ONLY_CURVE, &FREQUENCY, response)])
}

/// The picture of an equalizer's response.
pub(crate) fn equalizer_picture(response: impl Fn(f64) -> Response) -> Picture {
    let far = picture(EQUALIZED_FAR, response);
    let mut points = far.curves.iter().flat_map(|curve| &curve.points);
    match points.all(|(_, decibels)| EQUALIZED_NEAR.contains(*decibels)) {
        true => Picture { up: EQUALIZED_NEAR, ..far },
        false => far,
    }
}
