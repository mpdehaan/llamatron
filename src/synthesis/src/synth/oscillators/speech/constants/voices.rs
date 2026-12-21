// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every Voice the Computer says its lines in, one row each (SYN-37.19, `../llamatron_designs/notes/synthesis/SPEECH.md` 6.7): the
//! character a voice has before the knobs move it, in the manner of eSpeak NG's voice variants (GPL-3.0-or-later),
//! whose numbers a row starts from where a variant exists.

use super::super::sounds::FORMANT_COUNT;

/// How many of the formants a Voice scales: F1 to F3, each sound's, and the fixed F4 and F5.
pub(in super::super) const SCALED_FORMANTS: usize = FORMANT_COUNT + 2;

/// A Voice's character: each of F1 to F5's frequency and width as a share of the sound's own; how much of the line's
/// spoken rise and fall of pitch it keeps; and whether stress shapes its syllables, or every syllable is alike in
/// length and loudness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct VoiceRow {
    pub(in super::super) frequencies: [f64; SCALED_FORMANTS],
    pub(in super::super) widths: [f64; SCALED_FORMANTS],
    pub(in super::super) intonation: f64,
    pub(in super::super) delivery: Delivery,
}

/// Whether stress shapes a voice's syllables, as speech's does, or every syllable is said alike in length and
/// loudness, as a talking machine says them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Delivery {
    Stressed,
    Even,
}

/// Today's Computer voice: every formant its sound's own, the spoken pitch whole, stress shaping the syllables.
pub(in super::super) const PLAIN: VoiceRow = VoiceRow {
    frequencies: [1.0; SCALED_FORMANTS],
    widths: [1.0; SCALED_FORMANTS],
    intonation: 1.0,
    delivery: Delivery::Stressed,
};

/// The talking machine: eSpeak NG's UniversalRobot variant's formants (`voices/!v/UniRobot`: F1 75%, F2 90%, F3 70%,
/// F4 150%, F5 100% of their frequencies; widths 135%, 140%, 95%, 80% and 80%), its pitch held flat and every syllable
/// alike (3562 A).
pub(in super::super) const ROBOT_1: VoiceRow = VoiceRow {
    frequencies: [0.75, 0.90, 0.70, 1.50, 1.00],
    widths: [1.35, 1.40, 0.95, 0.80, 0.80],
    intonation: 0.0,
    delivery: Delivery::Even,
};
