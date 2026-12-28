// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a voice slides from one pitch to the next, the glide's shape and its time, and the picture of a slide.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::settings::Settings;

use super::settings::{GlideShape, GLIDE, GLIDES, GLIDE_SHAPE};
use super::SynthSound;
use crate::constants::spec::OSCILLATORS;
use crate::dsp::{MILLISECONDS_A_SECOND, SEMITONES_AN_OCTAVE};
use crate::pictures::text::MSG_ONLY_CURVE;
use crate::pictures::{
    AxisUnit, DrawFunction, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry,
    PictureInputs, PicturePlan, PictureRoom, PictureText, PointsSource, TextValue, CURVE_POINTS,
};
use crate::synth::oscillators;
use crate::synth::text::{MSG_GLIDE_PICTURE, MSG_GLIDE_TIME, MSG_PITCH_FROM_NOTE};

/// How long a slide is drawn over at least, in seconds, how long the first pitch sounds before it, and how many times
/// the glide's time is drawn after it, at the end of which every shape has arrived.
const LEAST_DRAWN: f64 = 0.4;
const DRAWN_BEFORE: f64 = 0.06;
const DRAWN_TIMES: f64 = 4.0;

/// The picture of a slide up an octave, drawn from the glide's settings alone.
pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    heading: MSG_GLIDE_PICTURE,
    source: PointsSource::Formula,
    moved_by: MovedBy::Only(const { &[GLIDES.id(), GLIDE.id(), GLIDE_SHAPE.id()] }),
    room: PictureRoom::Tile,
    draw: DrawFunction::Curves(slide_picture),
}]);

/// An instrument's glide, its time in samples.
#[derive(Clone, Copy)]
pub struct Glide {
    shape: GlideShape,
    samples: f64,
}

impl Glide {
    /// The glide a sound plays, taking no time where its oscillators' type slides by none (neither Glide nor Pitch
    /// glide), whatever time its data holds from another type.
    pub fn compiled(sound: &SynthSound, rate: f64) -> Glide {
        let is_offered = oscillators::has_glide_time_of(&sound.part(OSCILLATORS));
        let milliseconds = if is_offered { sound.get(&GLIDE) } else { 0 };
        Glide::new(sound.get(&GLIDE_SHAPE), milliseconds, rate)
    }

    fn new(shape: GlideShape, milliseconds: i64, rate: f64) -> Glide {
        Glide { shape, samples: milliseconds as f64 / MILLISECONDS_A_SECOND * rate }
    }

    pub fn takes_time(self) -> bool {
        self.samples > 0.0
    }

    /// How far, in semitones, a slide that began a distance from its note still is from it.
    #[inline]
    pub fn remaining(self, distance: f64, elapsed: f64) -> f64 {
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

/// The pitch of a note that slides up an octave to its own, from a little before the slide begins.
fn slide_picture(inputs: &PictureInputs<'_>) -> Picture {
    let milliseconds = GLIDE.value_in(inputs.part);
    let glide = Glide::new(GLIDE_SHAPE.value_in(inputs.part), milliseconds, inputs.rate);
    let seconds = milliseconds as f64 / MILLISECONDS_A_SECOND;
    let across = PictureAxis::time((DRAWN_BEFORE + DRAWN_TIMES * seconds).max(LEAST_DRAWN));
    let up = PictureAxis::even(MSG_PITCH_FROM_NOTE, AxisUnit::Semitones, -SEMITONES_AN_OCTAVE, 0.0);
    let pitch = |time: f64| match time < DRAWN_BEFORE {
        true => -SEMITONES_AN_OCTAVE,
        false => glide.remaining(-SEMITONES_AN_OCTAVE, (time - DRAWN_BEFORE) * inputs.rate),
    };
    let curves = vec![PictureCurve::along(MSG_ONLY_CURVE, &across, CURVE_POINTS, pitch)];
    let value = TextValue::Setting(GLIDE.format(), milliseconds);
    let caption = PictureText { text: MSG_GLIDE_TIME, value };
    Picture::new(across, up, curves).with_caption(caption)
}

impl SynthSound {
    /// The settings of its glide, as its picture is drawn from them, a type that always slides having it on; None for
    /// oscillators that never slide, and where the glide is off or takes no time.
    pub(super) fn glide_data(&self) -> Option<Data> {
        let is_offered = self.glides_offered() || self.has_pitch_glide();
        let is_on = self.get(&GLIDES) || self.has_pitch_glide();
        let milliseconds = self.get(&GLIDE);
        if !is_offered || !is_on || milliseconds == 0 {
            return None;
        }
        let mut glide = Settings::default();
        glide.put(&GLIDES, Some(is_on));
        glide.put(&GLIDE_SHAPE, Some(self.get(&GLIDE_SHAPE)));
        glide.set(&GLIDE, Some(milliseconds)).ok()?;
        Some(glide.to_data())
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::word::ClosedSet as _;

    use super::*;
    use crate::dsp::testing::RATE;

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
