// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Program EQ's picture: how loud it passes each frequency, measured from the effect itself with a click too quiet
//! to color it.

use llamatron_core::editing::edited::SavedObject;

use super::settings::ProgramEqEffect;
use super::sound::ProgramEq;
use super::MIX;
use crate::pictures::measures::ClickResponse;
use crate::pictures::responses::{self, EQUALIZED};
use crate::pictures::{MovedBy, PictureEntry, PicturePlan, PointsSource};

/// How long the click is listened to, in samples: past the end of the deepest bass boost's ring.
const HEARD: usize = 8_192;

pub(super) const PLAN: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    source: PointsSource::Measured,
    ..responses::entry(MovedBy::EveryBut(const { &[MIX.id()] }), |inputs| {
        let effect = ProgramEqEffect::from_data(inputs.part);
        let mut eq = ProgramEq::compiled(&effect, inputs.rate);
        let heard = ClickResponse::measured(HEARD, inputs.rate, |sample| eq.process(sample));
        responses::picture(EQUALIZED, |hertz| heard.at(hertz))
    })
}]);
