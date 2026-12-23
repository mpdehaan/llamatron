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
/// into, and those of an equalizer's, whose lift and cut are as large, in decibels.
pub(crate) const FILTERED: PictureAxis = PictureAxis::decibels(-48.0, 24.0);
pub(crate) const EQUALIZED: PictureAxis = PictureAxis::decibels(-24.0, 24.0);

/// The entry of a component's response, worked out by a formula.
pub(crate) const fn entry(
    moved_by: MovedBy,
    draw: fn(&PictureInputs<'_>) -> Picture,
) -> PictureEntry {
    PictureEntry {
        heading: text::MSG_RESPONSE,
        source: PointsSource::Formula,
        moved_by,
        draw: DrawFunction::Curves(draw),
    }
}

/// The curve of a response under a name.
pub(crate) fn curve(label: &'static str, response: impl Fn(f64) -> Response) -> PictureCurve {
    PictureCurve::along(label, &FREQUENCY, RESPONSE_POINTS, |hertz| decibels_of(response(hertz)))
}

/// The picture of one response between some levels.
pub(crate) fn picture(up: PictureAxis, response: impl Fn(f64) -> Response) -> Picture {
    Picture::new(FREQUENCY, up, vec![curve(text::MSG_ONLY_CURVE, response)])
}
