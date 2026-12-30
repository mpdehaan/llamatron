// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID's pictures: its wave, or its noise, and the pitch that each frame of one pass of its arpeggio plays, from
//! the step that the sound reads.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::edited::SavedObject;

use super::noise::SHIFTS_A_CYCLE;
use super::settings::SidOscillators;
use super::sound::Arpeggio;
use super::{text, ARPEGGIO, ARPEGGIO_SPEED, FRAME_RATE, WAVE};
use crate::dsp::HALF;
use crate::pictures::text::MSG_ONLY_CURVE;
use crate::pictures::{
    DrawFunction, DrawnSound, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry,
    PictureInputs, PictureRoom, PointsSource, CURVE_POINTS,
};
use crate::synth::oscillators::pictures::{drawn_noise, pitch_axis, steady_note};
use crate::synth::oscillators::SidWave;

pub(super) const ARPEGGIO_STEPS: PictureEntry = PictureEntry {
    heading: text::MSG_ARPEGGIO_PICTURE,
    source: PointsSource::Formula,
    moved_by: MovedBy::Only(&[ARPEGGIO.id(), ARPEGGIO_SPEED.id(), FRAME_RATE.id()]),
    room: PictureRoom::Tile,
    draw: DrawFunction::Curves(arpeggio_steps),
};

pub(super) fn wave_drawn(inputs: &PictureInputs<'_>) -> DrawnSound {
    match WAVE.value_in(inputs.part) {
        SidWave::Noise => drawn_noise(inputs, SHIFTS_A_CYCLE),
        SidWave::Triangle | SidWave::Saw | SidWave::Pulse => steady_note(inputs),
    }
}

/// A mark for each frame, none where the step is blank, up to as many as a picture's points.
fn arpeggio_steps(inputs: &PictureInputs<'_>) -> Picture {
    let settings = SidOscillators::from_data(inputs.part);
    let arpeggio = Arpeggio::compiled(&settings);
    let frame_rate = settings.get(&FRAME_RATE) as f64;
    let frames = (arpeggio.pass_seconds() * frame_rate).round() as usize;
    let drawn = frames.min(CURVE_POINTS);
    let mark = |frame: usize| {
        // The middle of the frame, clear of where one step meets the next.
        let seconds = (frame as f64 + HALF) / frame_rate;
        Some((seconds, arpeggio.step(seconds)?))
    };
    let points: Vec<(f64, f64)> = (0..drawn).filter_map(mark).collect();
    let up = pitch_axis(points.iter().map(|(_, semitones)| *semitones));
    let across = PictureAxis::time(drawn as f64 / frame_rate);
    Picture::new(across, up, vec![PictureCurve::marks(MSG_ONLY_CURVE, points)])
}
