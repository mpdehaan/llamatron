// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a voice slides from one pitch to the next: the glide's shape and its time.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_synthesis::constants::spec::OSCILLATORS;
use llamatron_synthesis::dsp::{MILLISECONDS_A_SECOND, SEMITONES_AN_OCTAVE};
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::sound::settings::{GlideShape, GLIDE, GLIDE_SHAPE};
use llamatron_synthesis::synth::sound::SynthSound;

/// An instrument's glide, its time in samples.
#[derive(Clone, Copy)]
pub(crate) struct Glide {
    shape: GlideShape,
    samples: f64,
}

impl Glide {
    /// The glide a sound plays, taking no time where its oscillators' type slides by none (neither Glide nor Pitch
    /// glide), whatever time its data holds from another type.
    pub(crate) fn compiled(sound: &SynthSound, rate: f64) -> Self {
        let shape = sound.get(&GLIDE_SHAPE);
        let is_offered = oscillators::has_glide_time_of(&sound.part(OSCILLATORS));
        let milliseconds = if is_offered { sound.get(&GLIDE) } else { 0 };
        let seconds = milliseconds as f64 / MILLISECONDS_A_SECOND;
        Self { shape, samples: seconds * rate }
    }

    pub(crate) fn takes_time(self) -> bool {
        self.samples > 0.0
    }

    /// How far, in semitones, a slide that began a distance from its note still is from it.
    pub(crate) fn remaining(self, distance: f64, elapsed: f64) -> f64 {
        let share = elapsed.max(0.0) / self.samples;
        match self.shape {
            GlideShape::FixedLog => distance * (-share).exp(),
            GlideShape::FixedLinear => distance * (1.0 - share).max(0.0),
            GlideShape::Linear => {
                let left = (distance.abs() - SEMITONES_AN_OCTAVE * share).max(0.0);
                left.copysign(distance)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::word::ClosedSet as _;
    use llamatron_synthesis::dsp::testing::RATE;

    use super::*;

    const GLIDE_MILLISECONDS: i64 = 100;
    const A_FIFTH: f64 = 7.0;
    const HALF_THE_TIME: f64 = 0.5;
    const ALL_THE_TIME: f64 = 1.0;
    const HALF_AN_OCTAVE: f64 = SEMITONES_AN_OCTAVE / 2.0;

    /// How far from its note a slide of a shape is after a share of the glide's time.
    fn left_after(shape: GlideShape, distance: f64, share: f64) -> f64 {
        let sound = SynthSound::from_data(&Data::map_of(vec![
            (GLIDE.name(), Data::whole(GLIDE_MILLISECONDS)),
            (GLIDE_SHAPE.name(), Data::text(shape.word())),
        ]));
        let seconds = GLIDE_MILLISECONDS as f64 / MILLISECONDS_A_SECOND;
        Glide::compiled(&sound, RATE).remaining(distance, share * seconds * RATE)
    }

    #[test]
    fn a_fixed_linear_slide_takes_the_glide_time_whatever_the_distance() {
        let near = 1e-9;
        for distance in [A_FIFTH, -A_FIFTH, SEMITONES_AN_OCTAVE] {
            let halfway = left_after(GlideShape::FixedLinear, distance, HALF_THE_TIME);
            assert!((halfway - distance / 2.0).abs() < near, "{halfway}");
            assert_eq!(left_after(GlideShape::FixedLinear, distance, ALL_THE_TIME).abs(), 0.0);
        }
    }

    #[test]
    fn a_linear_slide_takes_the_glide_time_for_an_octave() {
        let near = 1e-9;
        let shape = GlideShape::Linear;
        for direction in [1.0, -1.0] {
            let octave = direction * SEMITONES_AN_OCTAVE;
            let halfway = left_after(shape, octave, HALF_THE_TIME);
            assert!((halfway - octave / 2.0).abs() < near, "{halfway}");
            let shorter = left_after(shape, direction * HALF_AN_OCTAVE, HALF_THE_TIME);
            assert!(shorter.abs() < near, "{shorter}");
        }
    }
}
