// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit's pictures: every voice's hit, each as high as its Level, and the chosen voice's hit alone.

use llamatron_core::editing::described::HasSettings;

use super::settings::Kit;
use super::{text, LEVEL, NAME, NOTE, PAN};
use crate::drums::pictures::{hit_of, HIT};
use crate::dsp::PERCENT;
use crate::pictures::measures::outline_curves;
use crate::pictures::{
    DrawFunction, MovedBy, Picture, PictureAxis, PictureEntry, PictureInputs, PicturePlan,
    PointsSource,
};
use crate::synth::oscillators::drum_voice::{CHOKE, OVERLAP};

/// How many columns each voice's hit is outlined in.
const VOICE_COLUMNS: usize = 40;

pub(super) const PLAN: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    heading: text::MSG_KIT_PICTURE,
    source: PointsSource::Measured,
    moved_by: MovedBy::Every,
    draw: DrawFunction::Curves(hits),
}]);

/// How the voice chosen in a kit's list is drawn, at full height, its Level being its number beside it.
pub const VOICE_PLAN: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    moved_by: MovedBy::EveryBut(&[
        CHOKE.id(),
        OVERLAP.id(),
        NAME.id(),
        LEVEL.id(),
        PAN.id(),
        NOTE.id(),
    ]),
    ..HIT
}]);

fn hits(inputs: &PictureInputs<'_>) -> Picture {
    let voices = Kit::of(inputs.part).voices().items;
    let (mut longest, mut curves) = (0, Vec::new());
    for voice in &voices {
        let level = voice.object.get(&LEVEL) as f64 / PERCENT;
        let hit = hit_of(&voice.object, inputs);
        let samples: Vec<f64> = hit.iter().map(|sample| level * f64::from(*sample)).collect();
        longest = longest.max(samples.len());
        curves.extend(
            outline_curves(&samples, inputs.rate, VOICE_COLUMNS)
                .into_iter()
                .map(|curve| curve.named(voice.name.clone())),
        );
    }
    let across = PictureAxis::time(longest as f64 / inputs.rate);
    Picture::new(across, PictureAxis::wave(1.0), curves)
}
