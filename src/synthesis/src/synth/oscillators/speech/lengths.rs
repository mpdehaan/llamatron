// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How long each sound of a phrase lasts: Klatt's duration rules, as Festival's `src/modules/Duration/Klatt.cc`
//! holds them (University of Edinburgh, its permissive license), with Pace and Consonants
//! (`../llamatron_designs/notes/synthesis/SPEECH.md` 4.2 and 4.3).
//!
//! Each rule that applies gives a factor; the factors multiply, and a length is
//! `(inherent - minimum) * factor / pace + minimum / max(1, pace)`, the minimum halved for an unstressed vowel. A line
//! is one phrase: rules 2 (phrase-final), 3, 4, 5, 7, 8 (emphasis, on a word typed in capitals), 9 and the cluster
//! rule apply.

use super::line::{Emphasis, Phrase, SpokenSound};
use super::sounds::SoundKind;
use super::stress::Stress;

const PHRASE_FINAL: f32 = 1.4;
const NOT_PHRASE_FINAL: f32 = 0.6;
const NOT_WORD_FINAL: f32 = 0.85;
const POLYSYLLABIC: f32 = 0.8;
const UNSTRESSED_INSIDE: f32 = 0.5;
const UNSTRESSED_AT_EDGE: f32 = 0.7;
const EMPHASIZED: f32 = 1.4;
/// The postvocalic rule: a vowel before a voiced fricative, a voiced plosive, a nasal or a voiceless plosive, and
/// one ending its word.
const BEFORE_VOICED_FRICATIVE: f32 = 1.6;
const BEFORE_VOICED_PLOSIVE: f32 = 1.2;
const BEFORE_NASAL: f32 = 0.85;
const BEFORE_VOICELESS_PLOSIVE: f32 = 0.7;
const AT_WORD_END: f32 = 1.2;
/// Away from the phrase's end the postvocalic factor `f` counts as `SOFTENED_BASE + SOFTENED_SHARE * f`.
const SOFTENED_BASE: f32 = 0.7;
const SOFTENED_SHARE: f32 = 0.3;
/// The cluster rule: a vowel before a vowel and after one; a consonant between two and beside one.
const VOWEL_BEFORE_VOWEL: f32 = 1.2;
const VOWEL_AFTER_VOWEL: f32 = 0.7;
const CONSONANT_BETWEEN_CONSONANTS: f32 = 0.5;
const CONSONANT_BESIDE_CONSONANT: f32 = 0.7;

/// Pace and Consonants: how fast a line is said, 1 its plain speed, and the balance of its consonants to its vowels,
/// `PLAIN_CONSONANTS` the plain voice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeechTiming {
    pub pace: f32,
    pub consonants: f32,
}

/// Consonants' plain value, where Klatt's lengths and levels stand.
pub const PLAIN_CONSONANTS: f32 = 0.6;
/// Consonants at full turns their lengths up by this share, and their noise up by `LOUDEST_NOISE` dB.
const LONGEST_CONSONANTS: f32 = 0.3;
const LOUDEST_NOISE: f32 = 6.0;
/// Consonants at none halves their lengths.
const SHORTEST_CONSONANTS: f32 = 0.5;
/// dB in a factor of amplitude.
const DECIBELS_A_DECADE: f32 = 20.0;

impl SpeechTiming {
    /// How much longer Consonants makes a noisy consonant.
    pub fn consonant_stretch(&self) -> f32 {
        if self.consonants >= PLAIN_CONSONANTS {
            let above = (self.consonants - PLAIN_CONSONANTS) / (1.0 - PLAIN_CONSONANTS);
            1.0 + LONGEST_CONSONANTS * above
        } else {
            SHORTEST_CONSONANTS + (1.0 - SHORTEST_CONSONANTS) * self.consonants / PLAIN_CONSONANTS
        }
    }

    /// How many dB Consonants adds to a consonant's noise; None where it silences it.
    pub fn noise_gain(&self) -> Option<f32> {
        if self.consonants >= PLAIN_CONSONANTS {
            Some(LOUDEST_NOISE * (self.consonants - PLAIN_CONSONANTS) / (1.0 - PLAIN_CONSONANTS))
        } else if self.consonants > 0.0 {
            Some(DECIBELS_A_DECADE * (self.consonants / PLAIN_CONSONANTS).log10())
        } else {
            None
        }
    }

    /// A length from its part above its minimum, its factor and its minimum, at this pace, in milliseconds.
    pub fn paced(&self, above_minimum: f32, minimum: f32) -> f32 {
        above_minimum / self.pace + minimum / self.pace.max(1.0)
    }
}

/// Whether a sound is a consonant whose noise Consonants sets.
pub(super) fn is_noisy(kind: SoundKind) -> bool {
    matches!(
        kind,
        SoundKind::Fricative | SoundKind::Affricate | SoundKind::Plosive | SoundKind::Aspirate
    )
}

/// Each sound's length in milliseconds, in the phrase's order.
pub(super) fn lengths_of(phrase: &Phrase, timing: SpeechTiming) -> Vec<f32> {
    let sounds = phrase.sounds();
    (0..sounds.len()).map(|at| length_at(sounds, at, timing)).collect()
}

fn length_at(sounds: &[SpokenSound], at: usize, timing: SpeechTiming) -> f32 {
    let spoken = sounds[at];
    let row = spoken.sound.row();
    let lengths = row.lengths;
    let is_unstressed_vowel = row.kind == SoundKind::Vowel && spoken.stress == Stress::Unstressed;
    let minimum = if is_unstressed_vowel { lengths.minimum * 0.5 } else { lengths.minimum };
    let factor = match row.kind {
        SoundKind::Vowel => vowel_factor(sounds, at),
        SoundKind::Pause => 1.0,
        kind => {
            let stretch = if is_noisy(kind) { timing.consonant_stretch() } else { 1.0 };
            consonant_factor(sounds, at) * stretch
        }
    };
    timing.paced((lengths.inherent - minimum) * factor, minimum)
}

/// The place of the phrase's last vowel, where its final syllable starts.
fn last_vowel(sounds: &[SpokenSound]) -> Option<usize> {
    sounds.iter().rposition(|spoken| spoken.sound.is_vowel())
}

/// The places of the vowels of a word.
fn vowels_of_word(sounds: &[SpokenSound], word: usize) -> Vec<usize> {
    (0..sounds.len()).filter(|&at| sounds[at].word == word && sounds[at].sound.is_vowel()).collect()
}

fn vowel_factor(sounds: &[SpokenSound], at: usize) -> f32 {
    let spoken = sounds[at];
    let vowels = vowels_of_word(sounds, spoken.word);
    let is_phrase_final = last_vowel(sounds) == Some(at);
    let place_factor = if is_phrase_final { PHRASE_FINAL } else { NOT_PHRASE_FINAL };
    let word_final = if vowels.last() == Some(&at) { 1.0 } else { NOT_WORD_FINAL };
    let polysyllabic = if vowels.len() > 1 { POLYSYLLABIC } else { 1.0 };
    let unstressed = match spoken.stress {
        Stress::Stressed => 1.0,
        Stress::Unstressed if vowels.first() != Some(&at) && vowels.last() != Some(&at) => {
            UNSTRESSED_INSIDE
        }
        Stress::Unstressed => UNSTRESSED_AT_EDGE,
    };
    let emphasis = match spoken.emphasis {
        Emphasis::Emphasized => EMPHASIZED,
        Emphasis::Plain => 1.0,
    };
    let postvocalic = postvocalic_factor(sounds, at);
    let context =
        if is_phrase_final { postvocalic } else { SOFTENED_BASE + SOFTENED_SHARE * postvocalic };
    place_factor
        * word_final
        * polysyllabic
        * unstressed
        * emphasis
        * context
        * vowel_cluster(sounds, at)
}

/// The postvocalic rule's factor, by the sound after a vowel in its word.
fn postvocalic_factor(sounds: &[SpokenSound], at: usize) -> f32 {
    let Some(next) = sounds.get(at + 1).filter(|next| next.word == sounds[at].word) else {
        return AT_WORD_END;
    };
    let row = next.sound.row();
    match (row.kind, row.source.is_voiced()) {
        (SoundKind::Fricative, true) => BEFORE_VOICED_FRICATIVE,
        (SoundKind::Plosive, true) => BEFORE_VOICED_PLOSIVE,
        (SoundKind::Plosive, false) => BEFORE_VOICELESS_PLOSIVE,
        (SoundKind::Nasal, _) => BEFORE_NASAL,
        _ => 1.0,
    }
}

/// The cluster rule's factor for a vowel beside another vowel.
fn vowel_cluster(sounds: &[SpokenSound], at: usize) -> f32 {
    let is_vowel_at = |place: Option<usize>| {
        place.and_then(|place| sounds.get(place)).is_some_and(|spoken| spoken.sound.is_vowel())
    };
    let before = if is_vowel_at(at.checked_sub(1)) { VOWEL_AFTER_VOWEL } else { 1.0 };
    let after = if is_vowel_at(Some(at + 1)) { VOWEL_BEFORE_VOWEL } else { 1.0 };
    before * after
}

fn consonant_factor(sounds: &[SpokenSound], at: usize) -> f32 {
    let word = sounds[at].word;
    let is_consonant_at = |place: Option<usize>| {
        place.and_then(|place| sounds.get(place)).is_some_and(|spoken| {
            spoken.word == word
                && !spoken.sound.is_vowel()
                && spoken.sound.kind() != SoundKind::Pause
        })
    };
    let neighbours = usize::from(is_consonant_at(at.checked_sub(1)))
        + usize::from(is_consonant_at(Some(at + 1)));
    let cluster = match neighbours {
        0 => 1.0,
        1 => CONSONANT_BESIDE_CONSONANT,
        _ => CONSONANT_BETWEEN_CONSONANTS,
    };
    let is_in_final_syllable = last_vowel(sounds).is_some_and(|last| at > last);
    let final_factor = if is_in_final_syllable { PHRASE_FINAL } else { 1.0 };
    cluster * final_factor
}
