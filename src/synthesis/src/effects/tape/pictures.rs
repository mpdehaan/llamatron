// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Tape's pictures: how loud it passes each frequency of a quiet sound, from its own filters' responses, and a sine
//! at full level through its magnetism and its filters, measured from them, with no wear, noise or movement.

use llamatron_core::editing::edited::SavedObject;

use super::settings::TapeEffect;
use super::side::TapeSide;
use super::{text, BUMP, DRIVE, SPEED};
use crate::pictures::measures::Tone;
use crate::pictures::responses::{self, EQUALIZED};
use crate::pictures::{
    DrawFunction, MovedBy, PictureEntry, PictureInputs, PicturePlan, PointsSource,
};

pub(super) const PLAN: PicturePlan = PicturePlan::Pictures(&[
    responses::entry(MovedBy::Only(const { &[SPEED.id(), BUMP.id()] }), |inputs| {
        let side = side(inputs);
        responses::picture(EQUALIZED, |hertz| side.quiet_response(hertz))
    }),
    PictureEntry {
        heading: text::MSG_SINE_PICTURE,
        source: PointsSource::Measured,
        moved_by: MovedBy::Only(const { &[DRIVE.id(), SPEED.id(), BUMP.id()] }),
        draw: DrawFunction::Curves(|inputs| {
            let mut side = side(inputs);
            Tone::SINE.through_matched(inputs.rate, |sample| side.recorded(sample))
        }),
    },
]);

fn side(inputs: &PictureInputs<'_>) -> TapeSide {
    TapeSide::compiled(&TapeEffect::from_data(inputs.part), inputs.rate)
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::super::constants;
    use super::*;
    use crate::dsp::response::decibels_of;
    use crate::pictures::measures::ClickResponse;

    /// The tape passes each frequency of a quiet click as its picture draws it, at every speed, with no bump and the
    /// most.
    #[test]
    fn every_speed_passes_a_quiet_click_as_it_is_drawn() {
        let (heard, nearest, quietest) = (32_768, 0.5, -20.0);
        let (bumps, middle_hertz) = ([0, 100], 1_000.0);
        for speed in [constants::IPS_7, constants::IPS_15, constants::IPS_30] {
            for bump in bumps {
                let data = Data::map_of(vec![
                    (constants::SPEED, Data::text(speed)),
                    (constants::BUMP, Data::whole(bump)),
                    (constants::DRIVE, Data::whole(0)),
                ]);
                let inputs = PictureInputs::testing(&data);
                let picture = PLAN.entries()[0].pictures(&inputs).remove(0).picture;
                let mut side = side(&inputs);
                let click =
                    ClickResponse::measured(heard, inputs.rate, |sample| side.recorded(sample));
                let middle = decibels_of(click.at(middle_hertz))
                    - decibels_of(side.quiet_response(middle_hertz));
                for (hertz, drawn) in &picture.curves[0].points {
                    let played = decibels_of(click.at(*hertz)) - middle;
                    let apart = (played - drawn).abs();
                    assert!(
                        apart < nearest || played < quietest,
                        "{speed} at {bump}: {hertz:.0} Hz drawn {drawn:.2}, played {played:.2}"
                    );
                }
            }
        }
    }
}
