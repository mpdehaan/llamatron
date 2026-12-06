// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's key, chosen for the main idea's peak (WIZ-16.17, WIZ-28.13): the tune is written in degrees, and the
//! key, with the octave the tune sits in, is then chosen among the subgenre's keys so that the peak lands in the
//! singer's high window, a starting window of C5 to E5 in standard pitch names, to be corrected by listening. A key a
//! person chose is never moved: only the tune's octave is.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_model::values::tables::note::SEMITONES_ABOVE_C;
use llamatron_music_theory::numeral::DEGREES_IN_A_SCALE;
use llamatron_music_theory::tune::midi_of;
use llamatron_names::pairs::lookup;

use crate::shares::Share;
use crate::subgenre::Subgenre;

/// The singer's high window for the peak, as MIDI note numbers: C5 to E5 in standard pitch names.
const PEAK_LOWEST: i64 = 72;
const PEAK_HIGHEST: i64 = 76;
/// The octaves either way the tune may be moved to find the window.
const OCTAVES_TRIED: i64 = 3;

/// The song's key, and the octaves the tune is moved by so that its peak lands in the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub key: &'static str,
    pub octaves: i64,
}

impl Placement {
    /// The scale steps the tune is moved by.
    pub fn steps(self) -> i64 {
        self.octaves * DEGREES_IN_A_SCALE
    }
}

/// The key and octave for a peak: the person's key where chosen, else one of the subgenre's keys whose peak can land
/// in the window, drawn by its share; the octave nearest the window where no key's can.
pub fn place_peak(
    subgenre: &Subgenre,
    chosen: Option<&'static str>,
    peak: i64,
    generator: &mut MersenneTwister,
) -> Placement {
    if let Some(key) = chosen {
        return Placement {
            key,
            octaves: nearest_octaves(key, peak),
        };
    }
    let fitting: Vec<&Share<&'static str>> = subgenre
        .keys
        .entries()
        .iter()
        .filter(|share| octaves_into_window(share.value, peak).is_some())
        .collect();
    let key = if fitting.is_empty() {
        *subgenre.keys.draw(generator)
    } else {
        drawn(&fitting, generator)
    };
    Placement {
        key,
        octaves: nearest_octaves(key, peak),
    }
}

/// One key drawn from a list by its share.
fn drawn(fitting: &[&Share<&'static str>], generator: &mut MersenneTwister) -> &'static str {
    let weights: Vec<f64> = fitting.iter().map(|share| share.weight).collect();
    let place = generator
        .choices_places(weights.len(), Some(&weights), 1)
        .first()
        .copied()
        .unwrap_or(0);
    fitting[place].value
}

/// The octaves that move a peak into the window in a key, or None where no octave does.
fn octaves_into_window(key: &str, peak: i64) -> Option<i64> {
    let tonic = lookup(SEMITONES_ABOVE_C, &key).copied().unwrap_or(0);
    (-OCTAVES_TRIED..=OCTAVES_TRIED).find(|octaves| {
        (PEAK_LOWEST..=PEAK_HIGHEST).contains(&midi_of(peak + octaves * DEGREES_IN_A_SCALE, tonic))
    })
}

/// The octaves that bring a peak nearest the window in a key: into it where it fits, else closest to its middle.
fn nearest_octaves(key: &str, peak: i64) -> i64 {
    if let Some(octaves) = octaves_into_window(key, peak) {
        return octaves;
    }
    let tonic = lookup(SEMITONES_ABOVE_C, &key).copied().unwrap_or(0);
    let middle = (PEAK_LOWEST + PEAK_HIGHEST) / 2;
    (-OCTAVES_TRIED..=OCTAVES_TRIED)
        .min_by_key(|octaves| (midi_of(peak + octaves * DEGREES_IN_A_SCALE, tonic) - middle).abs())
        .unwrap_or(0)
}
