// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drive's picture: what its curve makes of each level, its loudness matched, from the function that the sound calls;
//! drawn as high as full scale, or twice that where the curve goes past it.

use super::{compiled_drive, text, AMOUNT, CURVE};
use crate::pictures::text::MSG_ONLY_CURVE;
use crate::pictures::{
    DrawFunction, MovedBy, Picture, PictureCurve, PictureEntry, PicturePlan, PictureRoom,
    PointsSource, CURVE_POINTS, LEVEL_IN, LEVEL_OUT, LEVEL_OUT_PAST_FULL,
};

pub(super) const PLAN: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    heading: text::MSG_CURVE_PICTURE,
    source: PointsSource::Formula,
    moved_by: MovedBy::Only(&[CURVE.id(), AMOUNT.id()]),
    room: PictureRoom::Tile,
    draw: DrawFunction::Curves(|inputs| {
        let drive = compiled_drive(inputs.part, inputs.rate);
        let level = |level: f64| drive.level_out(level);
        let curve = PictureCurve::along(MSG_ONLY_CURVE, &LEVEL_IN, CURVE_POINTS, level);
        let is_past_full = curve.points.iter().any(|(_, out)| out.abs() > LEVEL_OUT.high);
        let up = if is_past_full { LEVEL_OUT_PAST_FULL } else { LEVEL_OUT };
        Picture::new(LEVEL_IN, up, vec![curve])
    }),
}]);

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::word::ClosedSet;

    use super::super::DriveCurve;
    use super::*;
    use crate::constants::spec;
    use crate::dsp::testing::{around, span_of, RATE};
    use crate::pictures::PictureInputs;

    /// Each of Drive's curves, barely driven and driven hard, gives a steady level out as its picture draws it, read
    /// once the oversampling has settled and before Warm's filter has taken much of a steady level away; at a jump of
    /// Wrap's it is anywhere between the points around it.
    #[test]
    fn every_curve_gives_the_levels_it_is_drawn_with() {
        let (settling, nearest, amounts) = (100, 0.04, [0, 20, 100]);
        for curve in DriveCurve::WORDS {
            for amount in amounts {
                let data = Data::map_of(vec![
                    (spec::CURVE, Data::text(curve)),
                    (spec::AMOUNT, Data::whole(amount)),
                ]);
                let inputs = PictureInputs::testing(&data);
                let picture = PLAN.entries()[0].pictures(&inputs).remove(0).picture;
                let points = &picture.curves[0].points;
                for (place, (level, _)) in points.iter().enumerate() {
                    let mut drive = compiled_drive(&data, RATE);
                    let played = (0..settling).map(|_| drive.process(*level, 1.0)).last();
                    let played = played.expect("a sample");
                    let drawn = around(points, place, 1).iter().map(|(_, drawn)| *drawn);
                    let drawn = span_of(drawn, nearest);
                    assert!(
                        drawn.contains(&played),
                        "{curve} at {amount}: {level} is {played}, not {drawn:?}"
                    );
                }
            }
        }
    }
}
