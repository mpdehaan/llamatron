// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's key, chosen for the hook's peak (WIZ-16.17, WIZ-28.13): the tune is written in degrees, and the
//! key, with the octave the tune sits in, is then chosen among the subgenre's keys so that the peak lands in the
//! singer's high window, a starting window of C5 to E5 in standard pitch names, to be corrected by listening. The key is
//! a setting, so it is chosen for the hook drawn from the settings' seed, and is the same in each new song of a set. In
//! that key, or in one that a person chose, the song's own tune is moved by whole octaves only.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_model::values::tables::note::SEMITONES_ABOVE_C;
use llamatron_music_theory::numeral::DEGREES_IN_A_SCALE;
use llamatron_music_theory::tune::midi_of;
use llamatron_strings::utils::pairs::lookup;

use crate::shares::Weighted;
use crate::subgenre::Subgenre;

/// The singer's high window for the peak, as MIDI note numbers: C5 to E5 in standard pitch names.
const PEAK_LOWEST: i64 = 72;
const PEAK_HIGHEST: i64 = 76;
/// The octaves either way the tune may be moved to find the window.
const OCTAVES_TRIED: i64 = 3;

/// The song's key, and the octaves the tune is moved by so that its peak lands in the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KeyPlacement {
    pub(crate) key: &'static str,
    pub(crate) octaves: i64,
}

impl KeyPlacement {
    /// The scale steps the tune is moved by.
    pub(crate) fn steps(self) -> i64 {
        self.octaves * DEGREES_IN_A_SCALE
    }
}

/// What a key is chosen for: the subgenre's keys, the key a person chose if any, the peak the key is chosen for and the
/// peak of the song's own hook, each as a scale step, and the half steps of each degree of the scale the song is in.
pub(crate) struct KeyChoiceInputs<'s> {
    pub(crate) subgenre: &'s Subgenre,
    pub(crate) chosen: Option<&'static str>,
    pub(crate) peak_for_key: i64,
    pub(crate) peak: i64,
    pub(crate) shape: &'s [i64],
}

/// The song's key, and the octaves that bring its own hook's peak into the window, or nearest to it: the person's key
/// where chosen, else one of the subgenre's keys that puts the peak it is chosen for in the window, drawn by its share.
pub(crate) fn place_peak(
    search: &KeyChoiceInputs<'_>,
    generator: &mut MersenneTwister,
) -> KeyPlacement {
    let key = match search.chosen {
        Some(key) => key,
        None => fitting_key(search, generator),
    };
    KeyPlacement { key, octaves: search.nearest_octaves(key) }
}

/// One of the subgenre's keys whose peak can land in the window, drawn by its share, or any of them where none can.
fn fitting_key(search: &KeyChoiceInputs<'_>, generator: &mut MersenneTwister) -> &'static str {
    let fitting: Vec<&Weighted<&'static str>> = search
        .subgenre
        .keys
        .entries()
        .iter()
        .filter(|share| search.octaves_into_window(search.peak_for_key, share.value).is_some())
        .collect();
    if fitting.is_empty() {
        return search.subgenre.keys.draw(generator);
    }
    drawn(&fitting, generator)
}

/// One key drawn from a list by its share.
fn drawn(fitting: &[&Weighted<&'static str>], generator: &mut MersenneTwister) -> &'static str {
    let weights: Vec<f64> = fitting.iter().map(|share| share.weight).collect();
    let place =
        generator.choices_places(weights.len(), Some(&weights), 1).first().copied().unwrap_or(0);
    fitting[place].value
}

impl KeyChoiceInputs<'_> {
    /// The MIDI note a peak sounds in a key, moved by a number of octaves.
    fn peak_midi(&self, peak: i64, key: &str, octaves: i64) -> i64 {
        let tonic = lookup(SEMITONES_ABOVE_C, &key).copied().unwrap_or(0);
        midi_of(peak + octaves * DEGREES_IN_A_SCALE, tonic, self.shape)
    }

    /// The octaves that move a peak into the window in a key, or None where no octave does.
    fn octaves_into_window(&self, peak: i64, key: &str) -> Option<i64> {
        let is_in_window = |octaves: &i64| {
            (PEAK_LOWEST..=PEAK_HIGHEST).contains(&self.peak_midi(peak, key, *octaves))
        };
        (-OCTAVES_TRIED..=OCTAVES_TRIED).find(is_in_window)
    }

    /// The octaves that bring the song's own peak nearest the window in a key: into it where it fits, else closest to
    /// its middle.
    fn nearest_octaves(&self, key: &str) -> i64 {
        if let Some(octaves) = self.octaves_into_window(self.peak, key) {
            return octaves;
        }
        let middle = (PEAK_LOWEST + PEAK_HIGHEST) / 2;
        (-OCTAVES_TRIED..=OCTAVES_TRIED)
            .min_by_key(|octaves| (self.peak_midi(self.peak, key, *octaves) - middle).abs())
            .unwrap_or(0)
    }
}
