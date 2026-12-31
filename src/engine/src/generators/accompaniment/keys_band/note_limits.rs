// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Moves the notes of a figure by octaves so that they stay between Lowest note and Highest note, and its thirds above
//! Lowest third.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_midi::{MAX_MIDI_NUMBER, MIDDLE_C, MIN_MIDI_NUMBER};
use llamatron_model::objects::choices::figure::LowNotes;
use llamatron_model::objects::generators::figures::voices::ChordTone;
use llamatron_model::objects::generators::keys_band::{
    HIGHEST_NOTE, LOWEST_NOTE, LOWEST_THIRD, LOW_NOTES,
};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

/// A keyboard that leaves its low notes to a bass plays nothing below this.
const LOWEST_OVER_A_BASS: i64 = MIDDLE_C - HALF_STEPS_PER_OCTAVE;

pub(super) struct NoteLimits {
    lowest: i64,
    highest: i64,
    lowest_third: i64,
    low_notes: LowNotes,
}

impl NoteLimits {
    pub(super) fn from_settings(settings: &GeneratorSettings) -> NoteLimits {
        NoteLimits {
            lowest: settings.get(&LOWEST_NOTE),
            highest: settings.get(&HIGHEST_NOTE),
            lowest_third: settings.get(&LOWEST_THIRD),
            low_notes: settings.get(&LOW_NOTES),
        }
    }

    pub(super) fn has_all(&self, pitches: &[i64]) -> bool {
        let has = |pitch: &i64| (self.lowest..=self.highest).contains(pitch);
        pitches.iter().all(|pitch| has(pitch) && !self.is_left_out(*pitch))
    }

    fn is_left_out(&self, pitch: i64) -> bool {
        self.low_notes == LowNotes::LeftOut && pitch < LOWEST_OVER_A_BASS
    }

    /// None for a low note that is left out, and for a note that fits in no octave.
    pub(super) fn placed(&self, pitch: i64, tone: ChordTone) -> Option<i64> {
        if self.is_left_out(pitch) {
            return None;
        }
        if tone == ChordTone::Third {
            return within(pitch, self.lowest.max(self.lowest_third), self.highest);
        }
        self.moved_inside(pitch)
    }

    pub(super) fn moved_inside(&self, pitch: i64) -> Option<i64> {
        within(pitch, self.lowest, self.highest)
    }
}

/// A pitch moved by the fewest octaves that bring it between two others. The ends of the MIDI range are no limits: a
/// note past them is left out later, not moved.
fn within(pitch: i64, lowest: i64, highest: i64) -> Option<i64> {
    let mut placed = pitch;
    if lowest > MIN_MIDI_NUMBER && placed < lowest {
        placed += octaves_over(lowest - placed);
    }
    if highest < MAX_MIDI_NUMBER && placed > highest {
        placed -= octaves_over(placed - highest);
    }
    (placed >= lowest || lowest == MIN_MIDI_NUMBER).then_some(placed)
}

/// The half steps of the fewest octaves that are at least as long as a distance.
fn octaves_over(distance: i64) -> i64 {
    (distance + HALF_STEPS_PER_OCTAVE - 1) / HALF_STEPS_PER_OCTAVE * HALF_STEPS_PER_OCTAVE
}
