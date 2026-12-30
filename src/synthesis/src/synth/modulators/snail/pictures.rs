// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of a Snail: the Y of each of its circuits over time, as the circuit itself steps it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::SavedObject as _;
use llamatron_core::editing::setting::SettingId;

use super::settings::SnailModulator;
use super::sound::movement;
use super::{text, LANES, SLOW, SLOWER, SLOWER_SPEED, SLOWEST_SPEED, SLOW_SPEED};
use crate::pictures::text::MSG_ONLY_CURVE;
use crate::pictures::{
    DrawFunction, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry, PictureInputs,
    PicturePlan, PictureRoom, PointsSource,
};
use crate::synth::modulators::ON;

/// How many trips from one side to the other a circuit is drawn over at its longest speed: a faster one makes more of
/// them in the same time.
const LEAST_TRIPS: f64 = 2.0;
const MOVEMENT_POINTS: usize = 900;

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[
    circuit(
        text::MSG_SLOW_PICTURE,
        const { &[SLOW.id(), SLOW_SPEED.id(), ON.id()] },
        DrawFunction::Curves(|inputs| movement_picture(inputs, 0)),
    ),
    circuit(
        text::MSG_SLOWER_PICTURE,
        const { &[SLOWER.id(), SLOWER_SPEED.id(), ON.id()] },
        DrawFunction::Curves(|inputs| movement_picture(inputs, 1)),
    ),
    circuit(
        text::MSG_SLOWEST_PICTURE,
        const { &[SLOWEST_SPEED.id(), ON.id()] },
        DrawFunction::Curves(|inputs| movement_picture(inputs, 2)),
    ),
]);

const fn circuit(
    heading: &'static str,
    moved_by: &'static [SettingId],
    draw: DrawFunction,
) -> PictureEntry {
    PictureEntry {
        heading,
        source: PointsSource::Measured,
        moved_by: MovedBy::Only(moved_by),
        room: PictureRoom::TileAndPanel,
        draw,
    }
}

/// A circuit's Y over time, a level line at nothing for a Snail that is off.
fn movement_picture(inputs: &PictureInputs<'_>, lane: usize) -> Picture {
    let modulator = SnailModulator::from_data(inputs.part);
    let (speed, unit_seconds) = LANES[lane];
    let (_, longest_trip) = speed.kind().limits();
    let seconds = LEAST_TRIPS * longest_trip as f64 * unit_seconds;
    let points = match modulator.get(&ON) {
        true => movement(&modulator.compiled(), lane, seconds, MOVEMENT_POINTS),
        false => vec![(0.0, 0.0), (seconds, 0.0)],
    };
    let curve = PictureCurve::line(MSG_ONLY_CURVE, points);
    Picture::new(PictureAxis::time(seconds), PictureAxis::wave(1.0), vec![curve])
}
