// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the Amps' tests share: an Amp of a type at a Response and Drive, and the loudest a sine comes out of one.

use super::*;
use crate::dsp::smoother::SETTLED;
use crate::dsp::testing::{sine, EIGHTH_SECOND, QUARTER_SECOND};

/// An Amp of a type as a set holds it, its Response and Drive in whole percent.
pub(crate) fn amp(kind: &str, response: i64, drive: i64) -> CompiledAmp {
    compiled(&Data::Map(vec![
        (spec::TYPE.into(), kind.into()),
        (spec::RESPONSE.into(), Data::whole(response)),
        (spec::DRIVE.into(), Data::whole(drive)),
    ]))
}

pub(crate) const LINEAR: i64 = 0;

pub(crate) const FULL: i64 = 100;

/// The loudest a low sine of a level comes out of an amp opened by a level, once it has settled.
pub(crate) fn loudest(amp: &CompiledAmp, level: f64, opened: f64) -> f64 {
    let hertz = 200.0;
    let mut state = AmpState::default();
    let mut most: f64 = 0.0;
    for place in 0..QUARTER_SECOND {
        let opening = AmpLevel { level: opened, moved: 1.0, edit_left: SETTLED };
        let out = amp.process(&mut state, sine(hertz, level, place), opening);
        if place > EIGHTH_SECOND {
            most = most.max(out.abs());
        }
    }
    most
}
