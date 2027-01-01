// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The picture of the Cut Filter: how loud it passes each frequency, with what it takes away shaded and each of its cuts
//! marked with its frequency.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::SavedObject as _;

use super::{CutFilter, CutFilterEffect, HIGH_FREQ, HIGH_STEPS, LOW_FREQ, LOW_STEPS};
use crate::dsp::response::decibels_of;
use crate::pictures::text::{MSG_ONLY_CURVE, MSG_ONLY_VALUE};
use crate::pictures::{
    responses, CurveMarks, MovedBy, Picture, PictureAxis, PictureCurve, PictureInputs, PicturePlan,
    PicturePoint, PictureText, TextValue, FREQUENCY,
};

/// The frequencies drawn, in hertz: from two octaves under the lowest cut, and past the highest as far as leaves the
/// gentler slope in the middle of the picture's height at its edge and the steeper at its foot. Half the sample rate
/// that pictures are worked out at, 24 kHz, is the most that this can be.
const CUT_FREQUENCY: PictureAxis = PictureAxis { low: 5.0, high: 22_000.0, ..FREQUENCY };
const CUT_LEVEL: PictureAxis = PictureAxis::decibels(-24.0, 6.0);

pub(super) const PLAN: PicturePlan =
    PicturePlan::Pictures(&[responses::entry(MovedBy::Every, cuts)]);

fn cuts(inputs: &PictureInputs<'_>) -> Picture {
    let effect = CutFilterEffect::from_data(inputs.part);
    let filter = CutFilter::compiled(&effect, inputs.rate);
    let response = responses::curve(MSG_ONLY_CURVE, &CUT_FREQUENCY, |hertz| filter.response(hertz));
    let removed = PictureCurve { marks: CurveMarks::FilledToZero, ..response };
    let frequencies =
        [LOW_STEPS.hertz_of(effect.get(&LOW_FREQ)), HIGH_STEPS.hertz_of(effect.get(&HIGH_FREQ))];
    let point = |hertz: f64| PicturePoint {
        place: (hertz, decibels_of(filter.response(hertz))),
        text: PictureText { text: MSG_ONLY_VALUE, value: TextValue::Frequency(hertz as i64) },
    };
    let points = frequencies.into_iter().flatten().map(point).collect();
    Picture { points, ..Picture::new(CUT_FREQUENCY, CUT_LEVEL, vec![removed]) }
}
