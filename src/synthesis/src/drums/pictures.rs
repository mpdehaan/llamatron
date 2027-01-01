// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of the drums that each recipe plays: a hit's whole outline and its harmonics, from the one call that
//! renders the hit for the sound.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::edited::SavedObject;

use super::{render_hit, text, DrumNote, HitSamples};
use crate::dsp::{PlaySeed, MAX_VELOCITY, MIDDLE_C};
use crate::pictures::measures::outline_picture;
use crate::pictures::{
    DrawFunction, DrawnSound, MovedBy, PictureEntry, PictureInputs, PicturePlan, PointsSource,
    SoundCourse,
};
use crate::synth::oscillators::drum::DrumOscillators;
use crate::synth::oscillators::drum_voice::{recipe_of, CHOKE, KNOBS, OVERLAP};

/// A drum voice's hit, moved by its machine, its model and its knobs: its Choke and its Overlap are about other hits.
pub(crate) const HIT: PictureEntry = PictureEntry {
    heading: text::MSG_HIT_PICTURE,
    source: PointsSource::Measured,
    moved_by: MovedBy::EveryBut(&[CHOKE.id(), OVERLAP.id()]),
    draw: DrawFunction::Sound(hit),
};

/// A drum voice's hit by its outline alone.
pub(crate) const HIT_OUTLINE: PictureEntry =
    PictureEntry { draw: DrawFunction::Curves(|inputs| hit(inputs).picture), ..HIT };

/// How each recipe is drawn: by the hit that it renders.
pub(crate) const PLAN: PicturePlan = PicturePlan::Pictures(&[HIT]);

fn hit(inputs: &PictureInputs<'_>) -> DrawnSound {
    let hit = hit_of(&DrumOscillators::from_data(inputs.part), inputs);
    let samples: Vec<f64> = hit.iter().map(|sample| f64::from(*sample)).collect();
    let picture = outline_picture(&samples, inputs.rate);
    DrawnSound { picture, samples, rate: inputs.rate, course: SoundCourse::DiesAway }
}

/// The hit of a drum voice at its own pitch and at full velocity, its noise the same in every drawing.
fn hit_of(voice: &impl HasSettings, inputs: &PictureInputs<'_>) -> HitSamples {
    let knobs: Vec<f64> = voice.get(&KNOBS).into_iter().map(|knob| knob as f64).collect();
    render_hit(&DrumNote {
        machine: recipe_of(voice),
        knobs: &knobs,
        pitch: MIDDLE_C,
        velocity: MAX_VELOCITY,
        rate: inputs.rate,
        seed: PlaySeed::default(),
    })
}
