// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of every Amp: how far each level of Env 1 opens it, from the function that the voice calls, and a sine
//! at full level as it goes in and as it comes out of the open Amp, measured from the Amp itself.

use super::{compiled, text, AmpLevel, AmpState};
use crate::dsp::smoother::SETTLED;
use crate::pictures::measures::Tone;
use crate::pictures::text::{MSG_LEVEL, MSG_ONLY_CURVE};
use crate::pictures::{
    AxisUnit, DrawFunction, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry,
    PictureInputs, PictureRoom, PointsSource, CURVE_POINTS,
};

/// The level of Env 1, which the opening is drawn against.
const ENV1_LEVEL: PictureAxis =
    PictureAxis::even(text::MSG_ENV1_LEVEL, AxisUnit::FullScale, 0.0, 1.0);
const OPENING: PictureAxis = PictureAxis::even(MSG_LEVEL, AxisUnit::FullScale, 0.0, 1.0);

/// The picture of how far each level of Env 1 opens the Amp, none where Env 1 does not reach it.
pub(crate) const fn opening(moved_by: MovedBy) -> PictureEntry {
    PictureEntry {
        heading: text::MSG_OPENING_PICTURE,
        source: PointsSource::Formula,
        moved_by,
        room: PictureRoom::Tile,
        draw: DrawFunction::Curves(opening_picture),
    }
}

fn opening_picture(inputs: &PictureInputs<'_>) -> Picture {
    let amp = compiled(inputs.part);
    let gain = |level: f64| amp.gain(AmpLevel { level, ..AmpLevel::OPEN });
    let curve = || PictureCurve::along(MSG_ONLY_CURVE, &ENV1_LEVEL, CURVE_POINTS, gain);
    let is_reached = inputs.highest_envelope_level() > 0.0;
    Picture::new(ENV1_LEVEL, OPENING, is_reached.then(curve).into_iter().collect())
}

/// The picture of a sine at full level through the open Amp.
pub(crate) const fn sine(moved_by: MovedBy) -> PictureEntry {
    PictureEntry {
        heading: text::MSG_SINE_PICTURE,
        source: PointsSource::Measured,
        moved_by,
        room: PictureRoom::Tile,
        draw: DrawFunction::Curves(|inputs| {
            let amp = compiled(inputs.part);
            let mut state = AmpState::default();
            Tone::SINE
                .through(inputs.rate, |sample| amp.process(&mut state, sample, AmpLevel::OPEN))
        }),
    }
}

impl AmpLevel {
    /// An Amp wide open, no edit moving it.
    const OPEN: AmpLevel = AmpLevel { level: 1.0, moved: 1.0, edit_left: SETTLED };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::Registered;
    use crate::synth::amp::REGISTRY;
    use crate::synth::testing::part_of;

    /// Every Amp opens in its picture as a quiet, slow sound through the Amp itself comes out at each level of Env 1.
    #[test]
    fn every_amp_opens_as_a_quiet_sound_through_it_does() {
        let (quiet, settling, nearest) = (1e-4, 512, 0.01);
        for entry in REGISTRY {
            let part = part_of(entry.name(), &[]);
            let picture =
                opening(MovedBy::Every).pictures(&PictureInputs::testing(&part)).remove(0).picture;
            let amp = compiled(&part);
            let played = |level: f64| {
                let mut state = AmpState::default();
                let opening = AmpLevel { level, ..AmpLevel::OPEN };
                let last = (0..settling).map(|_| amp.process(&mut state, quiet, opening)).last();
                last.expect("a sample") / quiet
            };
            let open = played(1.0);
            for (level, gain) in &picture.curves[0].points {
                let distance = (played(*level) / open - gain).abs();
                assert!(distance < nearest, "{} at {level}: {distance}", entry.name());
            }
        }
    }
}
