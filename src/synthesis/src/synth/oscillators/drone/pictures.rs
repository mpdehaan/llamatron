// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's own picture: where its band, the band's second peak and its low-pass are over a note's first seconds, from
//! the motion and the sum that the sound works out for each span of samples, with no sound made.

use llamatron_core::editing::edited::SavedObject;

use super::settings::DroneOscillators;
use super::sound::DroneSound;
use super::{
    text, ACCENT, DRIFT, ENV_AMOUNT, ENV_LEAN, ENV_TIME, EVOLVE, FREQ, PULSES, PULSE_AMOUNT,
    SPACING, SPEED, SWEEP, SWEEP_SHAPE, SWELL, TALK,
};
use crate::pictures::measures::wave_curve;
use crate::pictures::{
    DrawFunction, MovedBy, Picture, PictureAxis, PictureEntry, PictureInputs, PictureRoom,
    PointsSource, FREQUENCY,
};
use crate::synth::oscillators::key_run::{first_draw, INSTRUMENT_SEED};

/// How long the motion is followed, and how often it is worked out, in seconds: well inside the shortest pulse.
const DRAWN_SECONDS: f64 = 4.0;
const STEP_SECONDS: f64 = 0.002;

pub(super) const MOTION: PictureEntry = PictureEntry {
    heading: text::MSG_MOTION_PICTURE,
    source: PointsSource::Formula,
    moved_by: MovedBy::Only(&[
        FREQ.id(),
        SPACING.id(),
        ENV_TIME.id(),
        ENV_AMOUNT.id(),
        ENV_LEAN.id(),
        SPEED.id(),
        SWEEP.id(),
        SWEEP_SHAPE.id(),
        EVOLVE.id(),
        DRIFT.id(),
        PULSES.id(),
        PULSE_AMOUNT.id(),
        SWELL.id(),
        TALK.id(),
        ACCENT.id(),
    ]),
    room: PictureRoom::Tile,
    draw: DrawFunction::Curves(motion),
};

fn motion(inputs: &PictureInputs<'_>) -> Picture {
    let mut sound = DroneSound::compiled(&DroneOscillators::from_data(inputs.part), inputs.rate);
    sound.seed(INSTRUMENT_SEED);
    let steps = (DRAWN_SECONDS / STEP_SECONDS) as usize;
    let settings = sound.band_settings(first_draw(), STEP_SECONDS, steps);
    let steps_a_second = 1.0 / STEP_SECONDS;
    let mut curves = vec![
        curve(text::MSG_BAND_CURVE, settings.iter().map(|now| now.hertz), steps_a_second),
        curve(
            text::MSG_LOW_PASS_CURVE,
            settings.iter().map(|now| now.low_pass_hertz()),
            steps_a_second,
        ),
    ];
    if settings.iter().any(|now| now.spacing > 0.0) {
        let second = settings.iter().map(|now| now.second_hertz());
        curves.push(curve(text::MSG_SECOND_BAND_CURVE, second, steps_a_second));
    }
    Picture::new(PictureAxis::time(DRAWN_SECONDS), FREQUENCY, curves)
}

fn curve(
    label: &'static str,
    hertz: impl Iterator<Item = f64>,
    steps_a_second: f64,
) -> crate::pictures::PictureCurve {
    wave_curve(label, &hertz.collect::<Vec<f64>>(), steps_a_second)
}
