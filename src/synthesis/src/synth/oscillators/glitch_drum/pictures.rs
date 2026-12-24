// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch1's picture: its whole hit and the hit's harmonics, from a run of the oscillators alone at the pitch that a
//! percussion instrument plays it at.

use super::sound::PERCUSSION_PITCH;
use super::text;
use crate::pictures::measures::outline_picture;
use crate::pictures::{
    DrawFunction, DrawnSound, MovedBy, PictureEntry, PictureInputs, PicturePlan, PointsSource,
};
use crate::synth::oscillators::compiled;
use crate::synth::oscillators::key_run::KeyRun;
use crate::synth::oscillators::pictures::middle;

/// The longest that a hit is followed, in seconds: past the longest Decay and its rise.
const LONGEST_SECONDS: f64 = 10.0;

pub(super) const PLAN: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    heading: text::MSG_HIT_PICTURE,
    source: PointsSource::Measured,
    moved_by: MovedBy::Every,
    draw: DrawFunction::Sound(hit),
}]);

fn hit(inputs: &PictureInputs<'_>) -> DrawnSound {
    let part = compiled(inputs.part, inputs.rate);
    let mut run = KeyRun::new(part, &[PERCUSSION_PITCH], 0.0, inputs.rate);
    let mut samples = Vec::new();
    let most = (LONGEST_SECONDS * inputs.rate) as usize;
    while let Some(sample) = run.next_samples().next().filter(|sample| !sample.is_over) {
        samples.push(middle(sample));
        if samples.len() == most {
            break;
        }
    }
    let picture = outline_picture(&samples, inputs.rate);
    DrawnSound { picture, samples, rate: inputs.rate, is_steady: false }
}
