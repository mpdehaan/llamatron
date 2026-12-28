// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Wow & Flutter's picture: how far the tape's movement bends a note's pitch, from the sum of its turning parts that
//! the sound works out.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::edited::SavedObject;

use super::settings::WowFlutterEffect;
use super::{text, MACHINE, MIX, STEREO};
use crate::dsp::tape_transport::pitch_ratios;
use crate::pictures::measures::wave_curve;
use crate::pictures::text::MSG_ONLY_CURVE;
use crate::pictures::{
    AxisUnit, DrawFunction, MovedBy, Picture, PictureAxis, PictureEntry, PictureInputs,
    PicturePlan, PictureRoom, PointsSource,
};

/// How long the pitch is followed, in seconds, past two turns of the slowest machine's reel after its first, and how
/// often its bend is worked out, in hertz, far over the quickest movement.
const DRAWN_SECONDS: f64 = 4.0;
const WORKED_OUT_HERTZ: f64 = 6_000.0;
/// The least pitch either way that the axis shows, in cents, and how many cents an octave has.
const LEAST_DRAWN: f64 = 10.0;
const CENTS_AN_OCTAVE: f64 = 1_200.0;

pub(super) const PLAN: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    heading: text::MSG_PITCH_PICTURE,
    source: PointsSource::Formula,
    moved_by: MovedBy::EveryBut(&[STEREO.id(), MIX.id()]),
    room: PictureRoom::Tile,
    draw: DrawFunction::Curves(pitch),
}]);

fn pitch(inputs: &PictureInputs<'_>) -> Picture {
    let effect = WowFlutterEffect::from_data(inputs.part);
    let machine = effect.get(&MACHINE);
    let count = (DRAWN_SECONDS * WORKED_OUT_HERTZ) as usize;
    let ratios = pitch_ratios(machine.transport(), &effect.movement(), WORKED_OUT_HERTZ, count);
    let cents: Vec<f64> = ratios.iter().map(|ratio| CENTS_AN_OCTAVE * ratio.log2()).collect();
    let reach = cents.iter().map(|cents| cents.abs()).fold(LEAST_DRAWN, f64::max);
    let up = PictureAxis::even(text::MSG_PITCH_AXIS, AxisUnit::Cents, -reach, reach);
    let curve = wave_curve(MSG_ONLY_CURVE, &cents, WORKED_OUT_HERTZ);
    Picture::new(PictureAxis::time(DRAWN_SECONDS), up, vec![curve])
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_math::constants::units::PAIR;

    use super::super::constants;
    use super::super::sound::WowFlutter;
    use super::*;
    use crate::dsp::testing::sine;
    use crate::effects::settings_given_else_zero;

    /// A tone's pitch through every machine at full Wow and a little Flutter bends as far each way as its picture
    /// draws, read from the time between the tone's crossings.
    #[test]
    fn a_tone_bends_as_far_as_its_pitch_is_drawn() {
        let (tone_hertz, nearest, full_wow, settling_seconds) = (2_000.0, 0.15, 100, 0.1);
        let movements = [
            constants::WOW,
            constants::FLUTTER,
            constants::DRIFT,
            constants::UNEVEN,
            constants::SCRAPE,
            constants::CATCHES,
        ];
        for machine in
            [constants::STUDIO_REEL, constants::HOME_REEL, constants::CASSETTE, constants::PORTABLE]
        {
            let data = settings_given_else_zero(
                &movements,
                &[
                    (constants::MACHINE, Data::text(machine)),
                    (constants::WOW, Data::whole(full_wow)),
                ],
            );
            let inputs = PictureInputs::testing(&data);
            let picture = PLAN.entries()[0].pictures(&inputs).remove(0).picture;
            let farthest =
                |cents: &mut dyn Iterator<Item = f64>| cents.map(f64::abs).fold(0.0, f64::max);
            let drawn = farthest(&mut picture.curves[0].points.iter().map(|(_, cents)| *cents));
            let mut effect = WowFlutter::compiled(&WowFlutterEffect::from_data(&data), inputs.rate);
            let samples: Vec<f64> = (0..(DRAWN_SECONDS * inputs.rate) as usize)
                .map(|place| effect.process(sine(tone_hertz, 1.0, place)))
                .collect();
            let settled = (settling_seconds * inputs.rate) as usize;
            let rises = |(place, pair): (usize, &[f64])| {
                (pair[0] < 0.0 && pair[1] >= 0.0)
                    .then(|| place as f64 + pair[0] / (pair[0] - pair[1]))
            };
            let crossings: Vec<f64> =
                samples[settled..].windows(PAIR).enumerate().filter_map(rises).collect();
            let mut cents = crossings.windows(PAIR).map(|pair| {
                CENTS_AN_OCTAVE * (inputs.rate / (pair[1] - pair[0]) / tone_hertz).log2()
            });
            let played = farthest(&mut cents);
            assert!(
                (played / drawn - 1.0).abs() < nearest,
                "{machine}: {drawn:.1} cents drawn, {played:.1} played"
            );
        }
    }
}
