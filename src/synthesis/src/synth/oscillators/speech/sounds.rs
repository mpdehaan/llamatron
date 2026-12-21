// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The speech sounds: what a sound's declaration holds, the sound as a row of the one table of them
//! (`constants::sounds`), and the reading of a run of their names.
//!
//! The table's sources (`../llamatron_designs/notes/synthesis/SPEECH.md` sections 3 and 4.2): the names are the NRL rules' own
//! alphabet; the
//! targets are D. H. Klatt's Tables II and III ("Software for a cascade/parallel formant synthesizer", JASA 67(3), 1980),
//! before a front vowel; the inherent and minimum lengths are Klatt's as Festival's `lib/klatt_durs.scm` holds them
//! (University of Edinburgh, its permissive license), each NRL name taking the row of the same sound (IY `ii`, IH `i`,
//! AX `@`, ER `@@`, AH `uh`, UH `u`, UW `uu`, AO `oo`, a pause `#`). AX's formants are the uniform tube's (Fant 1960).

use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::{fill, named};

use super::constants::sounds::SOUNDS;
use super::text::MSG_UNKNOWN_SOUND;

/// The formants a sound sets, F1 to F3; the higher ones are fixed (Klatt's Table I) and belong to each renderer.
pub const FORMANT_COUNT: usize = 3;
/// The parallel branch's amplitudes, A2 to A6 and the bypass AB, which noise excites.
pub const BAND_COUNT: usize = 6;
/// The longest name of a sound, in letters.
const LONGEST_NAME: usize = 2;

/// Klatt's off: a level of 0 dB sounds nothing.
pub const OFF: f32 = 0.0;

/// What a speech sound is, which sets how it is laid out in time and which length rules apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundKind {
    Vowel,
    /// A liquid or a glide: w, y, r, l.
    Sonorant,
    Nasal,
    Fricative,
    /// A closure, then frication: CH and j.
    Affricate,
    /// A closure, a burst and, voiceless, aspiration.
    Plosive,
    /// Breath through the following sound's shape (h) or its own (WH).
    Aspirate,
    /// Silence between phrases of a line.
    Pause,
}

/// Where a sound's formants come from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FormantsFrom {
    /// Its own targets.
    Own,
    /// The following sound's, its first bandwidth widened to this many hertz.
    Following { first_bandwidth: f32 },
}

/// One formant's frequency and bandwidth, in Hz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormantTarget {
    pub frequency: f32,
    pub bandwidth: f32,
}

pub type FormantTargets = [FormantTarget; FORMANT_COUNT];

/// A nasal's pole and zero, in Hz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nasal {
    pub pole: f32,
    pub zero: f32,
}

/// How loud each source is while a sound sounds, in dB, OFF where it is silent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundSource {
    /// The buzz of the voice.
    pub voicing: f32,
    /// The hiss at a narrowing, through the parallel bands.
    pub frication: f32,
    /// The hiss of breath, through the formants.
    pub aspiration: f32,
}

impl SoundSource {
    /// Whether the voice buzzes in the sound.
    pub fn is_voiced(&self) -> bool {
        self.voicing > OFF
    }
}

/// How a consonant moves the first formant of a vowel beside it, toward a low frequency by a change held between two
/// limits (eSpeak NG's `f1=` 0 to 3, `synthesize.c`'s `AdjustFormants`): not at all, a little (a voiced plosive's
/// release), much (a voiced closure or a nasal), or nearly shut (ng).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirstFormantMove {
    Unmoved,
    Lowered,
    Pulled,
    Closed,
}

/// Each move of F1 as `AdjustFormants` makes it, (toward, least, most) in Hz.
const LOWERED_FIRST: (f32, f32, f32) = (235.0, -100.0, -60.0);
const PULLED_FIRST: (f32, f32, f32) = (235.0, -300.0, -150.0);
const CLOSED_FIRST: (f32, f32, f32) = (100.0, -400.0, -300.0);
/// The share of its way toward its target F2 is moved: half.
const SECOND_FORMANT_SHARE: f32 = 0.5;
/// F1, F2 and F3's places among a sound's formants.
const FIRST_FORMANT: usize = 0;
const SECOND_FORMANT: usize = 1;
const THIRD_FORMANT: usize = 2;

impl FirstFormantMove {
    /// What the move reaches for and the least and most it changes F1 by, in Hz: (toward, least, most).
    const fn reach(self) -> Option<(f32, f32, f32)> {
        match self {
            FirstFormantMove::Unmoved => None,
            FirstFormantMove::Lowered => Some(LOWERED_FIRST),
            FirstFormantMove::Pulled => Some(PULLED_FIRST),
            FirstFormantMove::Closed => Some(CLOSED_FIRST),
        }
    }

    /// The first formant's change from a frequency, in Hz.
    fn change(self, first: f32) -> f32 {
        self.reach().map_or(0.0, |(toward, least, most)| (toward - first).max(least).min(most))
    }
}

/// How a consonant bends the formants of a vowel beside it where the two meet (eSpeak NG's `Vowelin`, for the vowel
/// after it, and `Vowelout`, for the vowel before it, in `phsource/phonemes`, GPL-3.0-or-later): F1 moved; F2 moved
/// half its way toward a target, the change held between a least and a most, in Hz, as `AdjustFormants` moves it;
/// F3 shifted; the bend fading to nothing over a length, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VowelBend {
    pub first: FirstFormantMove,
    pub second: (f32, f32, f32),
    pub third: f32,
    pub length: f32,
}

impl VowelBend {
    /// A vowel's formants where they meet the consonant, F3 kept at least as far above F2 as the vowel's own (decision
    /// 7195): r-colored [ɚ]'s F2 and F3 stand 230 Hz apart, and before "the" the bend took them within 65 Hz, two
    /// resonances on one another, which Toy said 12 dB over its line's median between "over" and "the".
    pub fn bent(&self, formants: &FormantTargets) -> FormantTargets {
        let (first, second, third) = (FIRST_FORMANT, SECOND_FORMANT, THIRD_FORMANT);
        let mut bent = *formants;
        bent[first].frequency += self.first.change(formants[first].frequency);
        let (target, least, most) = self.second;
        let toward = (target - formants[second].frequency) * SECOND_FORMANT_SHARE;
        bent[second].frequency += toward.max(least).min(most);
        let own_gap = formants[third].frequency - formants[second].frequency;
        bent[third].frequency =
            (bent[third].frequency + self.third).max(bent[second].frequency + own_gap);
        bent
    }
}

/// The bends a sound gives the vowel after it and the vowel before it; none for a vowel, or where eSpeak NG gives none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VowelBends {
    pub after: Option<VowelBend>,
    pub before: Option<VowelBend>,
}

/// A sound's inherent length and the shortest it stays recognizable, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundLengths {
    pub inherent: f32,
    pub minimum: f32,
}

/// How a sound's noise is shaped in the parallel branch: the amplitudes A2 to A6 and the bypass AB, in dB, and F6,
/// the resonance where its hiss peaks, which A6 sounds. Klatt's F6 stood at 4900 Hz for a synthesizer that stopped at
/// 5 kHz; each fricative's stands where English speakers' hiss peaks (Jongman, Wayland and Wong, JASA 108(3), 2000,
/// Table 1; SPEECH.md 3.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoiseShape {
    pub bands: [f32; BAND_COUNT],
    pub peak: FormantTarget,
}

/// One speech sound's declaration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundRow {
    /// The name the rules write and a person types between slashes.
    pub name: &'static str,
    pub kind: SoundKind,
    /// The formants at the sound's start and at its end; a vowel that glides has two.
    pub start: FormantTargets,
    pub end: FormantTargets,
    /// Where its formants come from: for a fricative or an aspirate all its noise's, for a plosive its burst's.
    pub formants_from: FormantsFrom,
    pub nasal: Option<Nasal>,
    pub noise: NoiseShape,
    pub source: SoundSource,
    pub lengths: SoundLengths,
    pub bends: VowelBends,
}

/// A speech sound: a row of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeechSound {
    index: usize,
}

impl SpeechSound {
    /// The sound of a name, None where no sound has it.
    pub fn from_name(name: &str) -> Option<SpeechSound> {
        SOUNDS.iter().position(|row| row.name == name).map(|index| SpeechSound { index })
    }

    /// The sound's declaration.
    pub fn row(self) -> &'static SoundRow {
        &SOUNDS[self.index]
    }

    pub fn kind(self) -> SoundKind {
        self.row().kind
    }

    /// Whether the sound is a vowel, which makes a syllable.
    pub fn is_vowel(self) -> bool {
        self.kind() == SoundKind::Vowel
    }

    /// Whether the sound is the weak vowel, which never takes a stress.
    pub fn is_weak(self) -> bool {
        self.row().name == WEAK_VOWEL
    }
}

/// The sounds of a run of names written together, such as `EHnIY`, each read as the longest name that stands there;
/// `place` is the run's first character's place in its line, counted from 1, for a refusal.
pub fn sounds_of_names(names: &str, place: usize) -> Result<Vec<SpeechSound>, ValueError> {
    let characters: Vec<char> = names.chars().collect();
    let mut sounds = Vec::with_capacity(characters.len());
    let mut at = 0;
    while at < characters.len() {
        let (sound, length) = longest_sound_at(&characters[at..])
            .ok_or_else(|| unknown_sound(&characters[at..], place + at))?;
        sounds.push(sound);
        at += length;
    }
    Ok(sounds)
}

/// The longest name of a sound that the characters begin with, and its length.
fn longest_sound_at(characters: &[char]) -> Option<(SpeechSound, usize)> {
    (1..=LONGEST_NAME.min(characters.len())).rev().find_map(|length| {
        let name: String = characters[..length].iter().collect();
        SpeechSound::from_name(&name).map(|sound| (sound, length))
    })
}

/// The refusal of characters that begin no sound's name, showing as many of them as the longest name.
fn unknown_sound(characters: &[char], place: usize) -> ValueError {
    let shown: String = characters.iter().take(LONGEST_NAME).collect();
    refusal_at(MSG_UNKNOWN_SOUND, place, shown)
}

/// A refusal of what stands at a place of a line, from its template.
pub(super) fn refusal_at(template: &str, place: usize, shown: String) -> ValueError {
    ValueError::new(named(template, &[(fill::PLACE, place.into()), (fill::VALUE, shown.into())]))
}

/// The pause's name: the comma that makes one in a line of words makes one between slashes too.
pub const PAUSE_NAME: &str = ",";
/// The weak vowel's name.
const WEAK_VOWEL: &str = "AX";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_of_names_reads_each_as_the_longest_name_standing_there() {
        let place = 1;
        let names: Vec<&str> = sounds_of_names("THrIY", place)
            .expect("every name is a sound's")
            .into_iter()
            .map(|sound| sound.row().name)
            .collect();
        assert_eq!(names.join(" "), "TH r IY");
    }

    #[test]
    fn a_name_no_sound_has_is_refused_with_its_place() {
        let place = 4;
        let error = sounds_of_names("AAQQ", place).expect_err("QQ is no sound");
        let shown = error.to_string();
        assert!(shown.starts_with("character 6"), "{shown}");
        assert!(shown.contains("(QQ)"), "{shown}");
    }

    #[test]
    fn every_name_is_one_sound_s_alone() {
        for (index, row) in SOUNDS.iter().enumerate() {
            let first = SOUNDS.iter().position(|other| other.name == row.name);
            assert_eq!(first, Some(index), "{} is named twice", row.name);
        }
    }
}
