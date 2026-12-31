// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Moves the notes of a figure by octaves so that they stay between Lowest note and Highest note.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_model::objects::generators::keys_band::{HIGHEST_NOTE, LOWEST_NOTE};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

pub(super) struct NoteLimits {
    lowest: i64,
    highest: i64,
}

impl NoteLimits {
    pub(super) fn from_settings(settings: &GeneratorSettings) -> NoteLimits {
        NoteLimits { lowest: settings.get(&LOWEST_NOTE), highest: settings.get(&HIGHEST_NOTE) }
    }

    pub(super) fn has_all(&self, pitches: &[i64]) -> bool {
        pitches.iter().all(|pitch| (self.lowest..=self.highest).contains(pitch))
    }

    /// A pitch moved by the fewest octaves that bring it between the limits, or None where no octave of it fits. The
    /// ends of the MIDI range are no limits: a note past them is left out later, not moved.
    pub(super) fn moved_inside(&self, pitch: i64) -> Option<i64> {
        let mut placed = pitch;
        if self.lowest > MIN_MIDI_NUMBER && placed < self.lowest {
            placed += octaves_over(self.lowest - placed);
        }
        if self.highest < MAX_MIDI_NUMBER && placed > self.highest {
            placed -= octaves_over(placed - self.highest);
        }
        (placed >= self.lowest || self.lowest == MIN_MIDI_NUMBER).then_some(placed)
    }
}

/// The half steps of the fewest octaves that are at least as long as a distance.
fn octaves_over(distance: i64) -> i64 {
    (distance + HALF_STEPS_PER_OCTAVE - 1) / HALF_STEPS_PER_OCTAVE * HALF_STEPS_PER_OCTAVE
}
