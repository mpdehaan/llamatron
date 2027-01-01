// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The picture of an LFO over a note: as many of its cycles as its shape is drawn over, or as its Fade in lasts, each
//! point from the functions that the sound calls for each sample.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::SavedObject;

use super::lfo::LfoModulator;
use super::{draw_held, faded_in, shaped, tempo_step, text, CompiledLfo, HELD_VALUES, ON};
use crate::pictures::text::MSG_ONLY_CURVE;
use crate::pictures::{
    DrawFunction, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry, PictureInputs,
    PointsSource, CURVE_POINTS,
};

/// The most cycles that an LFO's Fade in is drawn with: more would be closer together than the picture's points can
/// show.
const MOST_CYCLES: f64 = 24.0;
/// The number of the instrument whose random values are drawn: one whose first values, as many as a random shape is drawn
/// with, reach near both ends of the range.
const DRAWN_INSTRUMENT: u64 = 4;

/// The picture of an LFO's value over a note.
pub(crate) const fn cycles(moved_by: MovedBy) -> PictureEntry {
    PictureEntry {
        heading: text::MSG_CYCLES_PICTURE,
        source: PointsSource::Formula,
        moved_by,
        draw: DrawFunction::Curves(lfo_picture),
    }
}

/// An LFO over a note, a level line at nothing where its slot is off.
fn lfo_picture(inputs: &PictureInputs<'_>) -> Picture {
    let modulator = LfoModulator::from_data(inputs.part);
    let lfo = modulator.compiled();
    let cycles_a_second = lfo.cycles_a_second(inputs);
    let depth = if modulator.get(&ON) { 1.0 } else { 0.0 };
    let fewest_cycles = modulator.shape().drawn_cycles;
    let seconds = lfo.fade.clamp(fewest_cycles / cycles_a_second, MOST_CYCLES / cycles_a_second);
    let mut held = vec![0.0; HELD_VALUES];
    draw_held(&mut held, DRAWN_INSTRUMENT);
    let step = cycles_a_second / inputs.rate;
    let value = |age: f64| {
        depth * shaped(lfo.shape, age * cycles_a_second, step, &held) * faded_in(age, lfo.fade)
    };
    let across = PictureAxis::time(seconds);
    let curve = PictureCurve::along(MSG_ONLY_CURVE, &across, CURVE_POINTS, value);
    Picture::new(across, PictureAxis::wave(1.0), vec![curve])
}

impl CompiledLfo {
    /// How many cycles it runs in a second: its hertz free, or, synced, by its division of the beat at the tempo. One
    /// that follows the key is drawn at its Rate, as it has no speed of its own.
    fn cycles_a_second(&self, inputs: &PictureInputs<'_>) -> f64 {
        let one_second = 1.0;
        let synced = |quarters| tempo_step(inputs.tempo(), quarters, one_second);
        self.quarters.map_or(self.hertz, synced)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::constants::spec;
    use crate::dsp::testing::{around, span_of};
    use crate::synth::modulators::controls::ControlBank;
    use crate::synth::modulators::snail::WEIGHTED_COUNT;
    use crate::synth::modulators::{LfoBank, LFO_COUNT, SHAPES};
    use crate::synth::testing::part_of;

    /// Every shape is drawn as the bank that voices read plays it.
    #[test]
    fn every_shape_is_drawn_as_the_bank_plays_it() {
        let (nearest, chunk, reach) = (0.02, 64, 2);
        for shape in SHAPES {
            let part = part_of(spec::LFO, &[(spec::SHAPE, Data::text(shape.name))]);
            let inputs = PictureInputs::testing(&part);
            let picture = lfo_picture(&inputs);
            let samples = (picture.across.high * inputs.rate) as usize;
            let mut bank = LfoBank::compiled(std::slice::from_ref(&part), inputs.rate);
            bank.seed(DRAWN_INSTRUMENT);
            let still = [[0.0; WEIGHTED_COUNT]; LFO_COUNT];
            let controls = ControlBank::compiled(&[], inputs.rate);
            let mut played = Vec::new();
            while played.len() < samples {
                bank.advance(0..chunk, &controls, &still);
                played.extend_from_slice(&bank.now[0][..chunk]);
            }
            for (time, value) in &picture.curves[0].points {
                let place = (time * inputs.rate) as usize;
                let played = span_of(around(&played, place, reach).iter().copied(), nearest);
                assert!(
                    played.contains(value),
                    "{} at {time}: {value} not in {played:?}",
                    shape.name
                );
            }
        }
    }
}
