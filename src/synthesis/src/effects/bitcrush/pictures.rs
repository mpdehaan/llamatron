// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Bitcrush's pictures: the code that each level is rounded to, from the function that the sound calls, and a sine
//! crushed, measured from the effect itself with its dither off.

use llamatron_core::editing::edited::SavedObject;

use super::settings::BitcrushEffect;
use super::sound::Bitcrush;
use super::{text, BITS, DITHER, MIX};
use crate::pictures::measures::Tone;
use crate::pictures::text::MSG_ONLY_CURVE;
use crate::pictures::{
    DrawFunction, MovedBy, Picture, PictureCurve, PictureEntry, PictureInputs, PicturePlan,
    PictureRoom, PointsSource, CURVE_POINTS, LEVEL_IN, LEVEL_OUT,
};

pub(super) const PLAN: PicturePlan = PicturePlan::Pictures(&[
    PictureEntry {
        heading: text::MSG_STEPS_PICTURE,
        source: PointsSource::Formula,
        moved_by: MovedBy::Only(&[BITS.id()]),
        room: PictureRoom::Tile,
        draw: DrawFunction::Curves(|inputs| {
            let crusher = undithered(inputs);
            let code = |level: f64| crusher.coded(level);
            let curve = PictureCurve::along(MSG_ONLY_CURVE, &LEVEL_IN, CURVE_POINTS, code);
            Picture::new(LEVEL_IN, LEVEL_OUT, vec![curve])
        }),
    },
    PictureEntry {
        heading: text::MSG_SINE_PICTURE,
        source: PointsSource::Measured,
        moved_by: MovedBy::EveryBut(&[DITHER.id(), MIX.id()]),
        room: PictureRoom::Tile,
        draw: DrawFunction::Curves(|inputs| {
            let mut crusher = undithered(inputs);
            Tone::SINE.through(inputs.rate, |sample| crusher.process(sample))
        }),
    },
]);

/// The effect without its dither, whose noise is another in each play.
fn undithered(inputs: &PictureInputs<'_>) -> Bitcrush {
    Bitcrush::compiled(&BitcrushEffect::from_data(inputs.part), inputs.rate).without_dither()
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::super::constants;
    use super::*;

    /// A steady level comes out of the crusher at the step that its picture draws, at one bit, at a few and at as many
    /// as it has.
    #[test]
    fn every_level_comes_out_at_the_step_it_is_drawn_at() {
        let (settling, nearest, depths) = (4_096, 1e-9, [1, 3, 16]);
        for bits in depths {
            let data = Data::map_of(vec![(constants::BITS, Data::whole(bits))]);
            let inputs = PictureInputs::testing(&data);
            let picture = PLAN.entries()[0].pictures(&inputs).remove(0).picture;
            for (level, drawn) in &picture.curves[0].points {
                let mut crusher = undithered(&inputs);
                let played = (0..settling).map(|_| crusher.process(*level)).last();
                let apart = (played.expect("a sample") - drawn).abs();
                assert!(apart < nearest, "{bits} bits: {level} is {apart} apart");
            }
        }
    }
}
