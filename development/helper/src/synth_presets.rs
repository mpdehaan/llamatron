// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of a synth compared by ear's measures: each played offline as a set exports it, all the same tune and
//! chord, a kit its groove; how loud each is, and which other preset it sounds most like, by its color and its shape.

use std::process::ExitCode;

use llamatron_math::constants::units::PAIR;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_synthesis::dsp::testing::decibels;
use llamatron_synthesis::dsp::testing::loudness::integrated_loudness;
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_synthesis::dsp::windowed_spectrum::SpectrumReader;
use llamatron_synthesis::synth::oscillators;
use llamatron_tests::exported_sound::exported_preset;

use crate::text::{
    MSG_NO_SUCH_SYNTH, MSG_PRESETS_COLUMNS, MSG_PRESETS_LOUDNESS, MSG_PRESET_ALONE, MSG_PRESET_ROW,
};
use crate::MISUSED;

/// The bands a sound's color is read in, third octaves from 25 Hz up, and how far under the whole sound a band is
/// not heard, in decibels.
const LOWEST_BAND_HERTZ: f64 = 25.0;
const BANDS: i32 = 28;
const BANDS_AN_OCTAVE: f64 = 3.0;
const FAINTEST_BAND: f64 = -50.0;
/// How many samples of each side are read at once for the color: their spectrum's lines are 5 or 6 Hz apart.
const READ_FRAMES: usize = 8192;
/// The steps a sound's shape is read in, in seconds, and how far under the loudest a step is not heard, in decibels.
const STEP_SECONDS: f64 = 0.02;
const FAINTEST_STEP: f64 = -40.0;

/// What a preset sounds like: how loud it is, in LUFS; its color, how far each third octave is under the whole; and
/// its shape, how far each step of time is under its loudest; both in decibels.
struct PresetSound {
    name: &'static str,
    loudness: f64,
    color: Vec<f64>,
    shape: Vec<f64>,
}

impl PresetSound {
    /// A sound as it is heard, from its samples, left and right in turn, at a rate.
    fn from_samples(name: &'static str, rate: f64, samples: &[f64]) -> PresetSound {
        let lines = line_powers(samples);
        let line_at = |band: i32| {
            let hertz = LOWEST_BAND_HERTZ * (f64::from(band) / BANDS_AN_OCTAVE).exp2();
            ((hertz * READ_FRAMES as f64 / rate) as usize).min(lines.len())
        };
        let bands = (0..BANDS).map(|band| lines[line_at(band)..line_at(band + 1)].iter().sum());
        let steps = samples.chunks((STEP_SECONDS * rate) as usize * PAIR);
        let steps = steps.map(|step| step.iter().map(|sample| sample * sample).sum());
        let steps: Vec<f64> = steps.collect();
        let loudest = steps.iter().copied().fold(0.0, f64::max);
        PresetSound {
            name,
            loudness: integrated_loudness(samples, rate),
            color: levels_under(lines.iter().sum(), bands, FAINTEST_BAND),
            shape: levels_under(loudest, steps.into_iter(), FAINTEST_STEP),
        }
    }

    /// How different another preset sounds, in decibels: of its color and of its shape.
    fn difference(&self, other: &PresetSound) -> (f64, f64) {
        (
            mean_difference(&self.color, &other.color, FAINTEST_BAND),
            mean_difference(&self.shape, &other.shape, FAINTEST_STEP),
        )
    }

    /// The other preset that sounds most like it, with how different it is of color and of shape; none where it is alone.
    fn most_like<'s>(&self, presets: &'s [PresetSound]) -> Option<(&'s PresetSound, (f64, f64))> {
        let others = presets.iter().filter(|other| other.name != self.name);
        let different = others.map(|other| (other, self.difference(other)));
        different.min_by(|(_, (color, shape)), (_, (other_color, other_shape))| {
            (color + shape).total_cmp(&(other_color + other_shape))
        })
    }
}

/// The power of each line of a sound's spectrum, from its samples, left and right in turn: the sum over the pieces it
/// is read in.
fn line_powers(samples: &[f64]) -> Vec<f64> {
    let reader = SpectrumReader::new(READ_FRAMES);
    let mut powers = vec![0.0; READ_FRAMES / 2];
    for piece in samples.as_chunks::<PAIR>().0.chunks(READ_FRAMES) {
        let sizes = reader.line_sizes(piece.iter().copied());
        for (power, size) in powers.iter_mut().zip(sizes) {
            *power += size * size;
        }
    }
    powers
}

/// How far each power is under another, in decibels, and no farther than the faintest heard.
fn levels_under(whole: f64, powers: impl Iterator<Item = f64>, faintest: f64) -> Vec<f64> {
    powers
        .map(|power| decibels((power / whole).sqrt()).max(faintest))
        .collect()
}

/// The mean difference of two rows of levels, over the places where either is heard.
fn mean_difference(one: &[f64], other: &[f64], faintest: f64) -> f64 {
    let heard = one
        .iter()
        .zip(other)
        .filter(|(one, other)| one.max(**other) > faintest);
    let (sum, count) = heard.fold((0.0, 0.0), |(sum, count), (one, other)| {
        (sum + (one - other).abs(), count + 1.0)
    });
    if count > 0.0 {
        sum / count
    } else {
        0.0
    }
}

/// Prints how loud each preset of the synth named is, and the other preset it sounds most like.
pub(crate) fn compare_synth_presets(arguments: &[String]) -> ExitCode {
    let [name] = arguments else {
        return ExitCode::from(MISUSED);
    };
    let Some(synth) = oscillators::REGISTRY
        .iter()
        .find(|synth| synth.name == name)
    else {
        let names: Vec<&str> = oscillators::REGISTRY
            .iter()
            .map(|synth| synth.name)
            .collect();
        let words = [
            (fill::NAME, name.as_str().into()),
            (fill::CHOICES, names.join(", ").into()),
        ];
        eprintln!("{}", named(MSG_NO_SUCH_SYNTH, &words));
        return ExitCode::FAILURE;
    };
    let presets = map_on_threads(synth.presets, |preset| {
        let (rate, samples) = exported_preset(synth, preset);
        PresetSound::from_samples(preset.name(), rate, &samples)
    });
    println!("{MSG_PRESETS_COLUMNS}");
    for preset in &presets {
        println!("{}", row(preset, &presets));
    }
    let levels = presets.iter().map(|preset| preset.loudness);
    let words = [
        (fill::COUNT, presets.len().into()),
        (
            fill::LOWEST,
            levels.clone().fold(f64::INFINITY, f64::min).into(),
        ),
        (
            fill::HIGHEST,
            levels.fold(f64::NEG_INFINITY, f64::max).into(),
        ),
    ];
    println!("{}", named(MSG_PRESETS_LOUDNESS, &words));
    ExitCode::SUCCESS
}

/// A preset's line: its loudness, and the other it sounds most like with how different that is.
fn row(preset: &PresetSound, presets: &[PresetSound]) -> String {
    let mut words = vec![
        (fill::NAME, preset.name.into()),
        (fill::VALUE, preset.loudness.into()),
    ];
    let Some((other, (color, shape))) = preset.most_like(presets) else {
        return named(MSG_PRESET_ALONE, &words);
    };
    words.extend([
        (fill::COLOR, color.into()),
        (fill::SHAPE, shape.into()),
        (fill::OTHER, other.name.into()),
    ]);
    named(MSG_PRESET_ROW, &words)
}

#[cfg(test)]
mod tests {
    use llamatron_synthesis::dsp::testing::{sine, RATE};

    use super::*;

    /// A second of a sine at a frequency and a level, for a share of the second, on both sides.
    fn tone(name: &'static str, hertz: f64, level: f64, share: f64) -> PresetSound {
        let sounding = (RATE * share) as usize;
        let samples: Vec<f64> = (0..RATE as usize)
            .flat_map(|place| {
                let sample = if place < sounding {
                    sine(hertz, level, place)
                } else {
                    0.0
                };
                [sample; PAIR]
            })
            .collect();
        PresetSound::from_samples(name, RATE, &samples)
    }

    #[test]
    fn a_preset_is_most_like_the_one_of_its_color_and_shape_however_loud_that_is() {
        let (low, high, whole, half) = (220.0, 1760.0, 1.0, 0.5);
        let (loud, quiet) = (0.5, 0.05);
        let presets = [
            tone("low tone", low, loud, whole),
            tone("quiet low tone", low, quiet, whole),
            tone("high tone", high, loud, whole),
            tone("short low tone", low, loud, half),
        ];
        let [first, quieter, higher, shorter] = &presets;
        let most_like = first.most_like(&presets).map(|(other, _)| other.name);
        assert_eq!(most_like, Some(quieter.name));
        let (color, shape) = first.difference(quieter);
        assert!(color < 1.0 && shape < 1.0, "{color} and {shape}");
        let (color, _) = first.difference(higher);
        let (_, shape) = first.difference(shorter);
        assert!(color > 1.0 && shape > 1.0, "{color} and {shape}");
        assert!(first.loudness > quieter.loudness);
    }
}
