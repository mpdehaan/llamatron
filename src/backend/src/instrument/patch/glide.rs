// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a voice slides from one pitch to the next: the glide's shape and its time.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_synthesis::constants::file_format::GlideShape;
use llamatron_synthesis::dsp::{MILLISECONDS_A_SECOND, SEMITONES_AN_OCTAVE};
use llamatron_synthesis::synth::sound::settings::{GLIDE, GLIDE_SHAPE};
use llamatron_synthesis::synth::sound::SynthSound;

#[derive(Clone, Copy, PartialEq)]
enum GlideCurve {
    /// A capacitor charging: fast at first, then settling.
    FixedLog,
    /// A straight line that takes the glide's time whatever the distance.
    FixedLinear,
    /// A straight line that takes the glide's time to cross an octave.
    Linear,
}

/// An instrument's glide, its time in samples.
#[derive(Clone, Copy)]
pub(crate) struct Glide {
    shape: GlideCurve,
    samples: f64,
}

impl Glide {
    pub(crate) fn compiled(sound: &SynthSound, rate: f64) -> Self {
        let shape = match sound.get(&GLIDE_SHAPE) {
            GlideShape::FIXED_LINEAR => GlideCurve::FixedLinear,
            GlideShape::LINEAR => GlideCurve::Linear,
            _ => GlideCurve::FixedLog,
        };
        let seconds = sound.get(&GLIDE) as f64 / MILLISECONDS_A_SECOND;
        Self { shape, samples: seconds * rate }
    }

    pub(crate) fn takes_time(self) -> bool {
        self.samples > 0.0
    }

    /// How far, in semitones, a slide that began a distance from its note still is from it.
    pub(crate) fn remaining(self, distance: f64, elapsed: f64) -> f64 {
        let share = elapsed.max(0.0) / self.samples;
        match self.shape {
            GlideCurve::FixedLog => distance * (-share).exp(),
            GlideCurve::FixedLinear => distance * (1.0 - share).max(0.0),
            GlideCurve::Linear => {
                let left = (distance.abs() - SEMITONES_AN_OCTAVE * share).max(0.0);
                left.copysign(distance)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_synthesis::dsp::testing::RATE;

    use super::*;

    const GLIDE_MILLISECONDS: i64 = 100;
    const A_FIFTH: f64 = 7.0;
    const HALF_THE_TIME: f64 = 0.5;
    const ALL_THE_TIME: f64 = 1.0;
    const HALF_AN_OCTAVE: f64 = SEMITONES_AN_OCTAVE / 2.0;

    /// How far from its note a slide of a shape is after a share of the glide's time.
    fn left_after(shape: &str, distance: f64, share: f64) -> f64 {
        let sound = SynthSound::from_data(&Data::map_of(vec![
            (GLIDE.name(), Data::whole(GLIDE_MILLISECONDS)),
            (GLIDE_SHAPE.name(), Data::text(shape)),
        ]));
        let seconds = GLIDE_MILLISECONDS as f64 / MILLISECONDS_A_SECOND;
        Glide::compiled(&sound, RATE).remaining(distance, share * seconds * RATE)
    }

    #[test]
    fn a_fixed_linear_slide_takes_the_glide_time_whatever_the_distance() {
        let near = 1e-9;
        for distance in [A_FIFTH, -A_FIFTH, SEMITONES_AN_OCTAVE] {
            let halfway = left_after(GlideShape::FIXED_LINEAR, distance, HALF_THE_TIME);
            assert!((halfway - distance / 2.0).abs() < near, "{halfway}");
            assert_eq!(left_after(GlideShape::FIXED_LINEAR, distance, ALL_THE_TIME).abs(), 0.0);
        }
    }

    #[test]
    fn a_linear_slide_takes_the_glide_time_for_an_octave() {
        let near = 1e-9;
        let shape = GlideShape::LINEAR;
        for direction in [1.0, -1.0] {
            let octave = direction * SEMITONES_AN_OCTAVE;
            let halfway = left_after(shape, octave, HALF_THE_TIME);
            assert!((halfway - octave / 2.0).abs() < near, "{halfway}");
            let shorter = left_after(shape, direction * HALF_AN_OCTAVE, HALF_THE_TIME);
            assert!(shorter.abs() < near, "{shorter}");
        }
    }
}
