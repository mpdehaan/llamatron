// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How strongly a subgenre's chorus stands apart from its verse, as four strengths, each 0 to 3 (WIZ-59.56, after the
//! genre research's section on contrast): register, note density, sustained notes and instrumentation. The largest
//! carries the song at full strength and the others may be gentle; a pop punk song has a great deal of register and no
//! note density, a funk song all of it in instrumentation. And how often a subgenre's songs with a chorus have a
//! pre-chorus. Every strength is judgment, from the research's tables, to be tuned by ear.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_music_theory::tune::{eighths, TuneNote};
use llamatron_strings::labels;

/// How strong one measure of contrast is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Strength {
    None,
    Low,
    Medium,
    High,
}

/// The strengths, weakest first, each table's places in this order, each by the name a person sees.
impl ClosedSet for Strength {
    const ALL: &'static [Strength] =
        &[Strength::None, Strength::Low, Strength::Medium, Strength::High];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_STRENGTH_NONE,
        labels::MSG_WIZARD_STRENGTH_LOW,
        labels::MSG_WIZARD_STRENGTH_MEDIUM,
        labels::MSG_WIZARD_STRENGTH_HIGH,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl Strength {
    /// How far a hook's line falls short of a chorus's long notes of this strength: at none, a long note it holds
    /// before its last; at low, its last note short; at medium, no long note at all; at high, each note short of
    /// half its notes.
    pub(crate) fn long_notes_short_by(self, line: &[TuneNote]) -> usize {
        let long = line.iter().filter(|note| note.length >= LONG_NOTE).count();
        let last_is_long = line.last().is_some_and(|note| note.length >= LONG_NOTE);
        match self {
            Strength::None => long.saturating_sub(usize::from(last_is_long)),
            Strength::Low => usize::from(!last_is_long),
            Strength::Medium => usize::from(long == 0),
            Strength::High => line.len().div_ceil(MOSTLY).saturating_sub(long),
        }
    }
}

/// A subgenre's four strengths of contrast between verse and chorus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContrastStrengths {
    /// How far the chorus sits above the verse.
    pub(crate) register: Strength,
    /// How much busier the verse is than the chorus.
    pub(crate) note_density: Strength,
    /// How much of the chorus is long notes.
    pub(crate) sustained_notes: Strength,
    /// How much the band changes from verse to chorus.
    pub(crate) instrumentation: Strength,
}

/// How far under the chorus's highest note the verse's stays, in scale steps, by register: the same height, a step,
/// two steps (the middle a third higher), or a fifth.
const VERSE_UNDER_THE_CHORUS: [i64; 4] = [0, 1, 2, 4];
/// How many times the chorus's notes a bar the verse has, by note density, and the least the person chose for every
/// subgenre (WIZ-59.62).
const VERSE_BUSIER_BY: [f64; 4] = [1.0, 1.15, 1.3, 1.6];
const LEAST_BUSIER_BY: f64 = 1.3;
/// The song's Energy contrast by the instrumentation's strength: the steps a kind of section takes at its returns left
/// out, narrowed, as written, or widened.
const ENERGY_CONTRAST: [i64; 4] = [2, 3, 5, 8];
/// The shortest note that is long: a beat.
const LONG_NOTE: usize = eighths(2);
/// A line is mostly long notes when at least one note in this many is long: half.
const MOSTLY: usize = 2;

impl ContrastStrengths {
    /// The verse's ceiling under the chorus's highest note, in scale steps.
    pub fn verse_under_the_chorus(&self) -> i64 {
        VERSE_UNDER_THE_CHORUS[self.register.index()]
    }

    /// How many times the chorus's notes a bar the verse has at the least.
    pub(crate) fn verse_busier_by(&self) -> f64 {
        VERSE_BUSIER_BY[self.note_density.index()].max(LEAST_BUSIER_BY)
    }

    /// The song's Energy contrast, which moves the players between their states, unless a person chose one.
    pub(crate) fn energy_contrast(&self) -> i64 {
        ENERGY_CONTRAST[self.instrumentation.index()]
    }
}

/// How often a subgenre's songs with a chorus have a pre-chorus before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreChorusShare {
    Rare,
    Sometimes,
    Often,
    Usual,
}

/// The shares, rarest first, the chances' places in this order.
const SHARES: [PreChorusShare; 4] =
    [PreChorusShare::Rare, PreChorusShare::Sometimes, PreChorusShare::Often, PreChorusShare::Usual];
/// The chance of a pre-chorus, by share (judgment).
const PRE_CHORUS_CHANCES: [f64; 4] = [0.15, 0.35, 0.6, 0.85];

impl PreChorusShare {
    /// The chance that a song whose drawn form has no pre-chorus is given one.
    pub(crate) fn chance(self) -> f64 {
        let place = SHARES.iter().position(|share| *share == self).unwrap_or(0);
        PRE_CHORUS_CHANCES[place]
    }
}
