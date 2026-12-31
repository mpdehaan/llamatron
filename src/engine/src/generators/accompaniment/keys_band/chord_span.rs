// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A stretch of a clip under one chord, and the pitches that a figure plays over it.

use llamatron_math::Rational;
use llamatron_model::objects::generators::figures::voices::{ChordTone, FigureTone};
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

use crate::chord_source::HeardChord;
use crate::generators::accompaniment::clip_parts::{ClipPart, PartRole};
use crate::generators::accompaniment::keys_band::chord_tones::{ChordTones, TRIAD_NOTES};
use crate::generators::accompaniment::keys_band::laid_figure::LaidStrike;
use crate::generators::note_limits::NoteLimits;
use crate::generators::voicing::Voicing;
use crate::sound::NoteSound;

/// `part` is an index into the clip's parts, `chord_start` is when the chord began, which can be in an earlier
/// stretch, and `voiced` is the chord's triad, lowest first, where a voicing places it.
#[derive(Clone, Debug)]
pub(super) struct ChordSpan {
    pub(super) part: usize,
    pub(super) start: Rational,
    pub(super) end: Rational,
    pub(super) chord_start: Rational,
    pub(super) chord: HeardChord,
    pub(super) tones: ChordTones,
    pub(super) voiced: Option<[i64; TRIAD_NOTES]>,
    pub(super) model: NoteSound,
}

impl ChordSpan {
    /// The notes of a strike, lowest first. A note outside the MIDI range is left out.
    pub(super) fn struck(&self, strike: &LaidStrike, limits: &NoteLimits) -> Vec<NoteSound> {
        let model =
            NoteSound { velocity: strike.touch.loudness(self.model.velocity), ..self.model };
        let pitches = self.pitches(strike, limits);
        pitches.iter().filter_map(|pitch| model.half_step(pitch - model.midi)).collect()
    }

    fn pitches(&self, strike: &LaidStrike, limits: &NoteLimits) -> Vec<i64> {
        let added: Vec<i64> = strike
            .added
            .iter()
            .filter_map(|voice| Some(self.placed(self.tones.own_pitch(*voice)?, *voice)))
            .collect();
        let is_replaced = |voice: &&FigureTone| !added.is_empty() && doubles_root(**voice, strike);
        let is_triad = strike.voices.iter().all(|voice| triad_index(voice.tone).is_some());
        let mut pitches: Vec<i64> = strike
            .voices
            .iter()
            .filter(|voice| !is_replaced(voice))
            .map(|voice| self.pitch(*voice, is_triad))
            .chain(added.iter().copied())
            .filter_map(|pitch| limits.moved_inside(pitch))
            .collect();
        pitches.sort();
        pitches.dedup();
        pitches
    }

    /// In a voicing, a strike of the triad's notes alone plays them from the lowest up, so that a broken chord still
    /// rises and falls as it is written.
    fn pitch(&self, voice: FigureTone, is_triad: bool) -> i64 {
        let index = triad_index(voice.tone).filter(|_| is_triad && voice.octaves >= 0);
        match (self.voiced, index) {
            (Some(voiced), Some(index)) => voiced[index] + voice.octaves * HALF_STEPS_PER_OCTAVE,
            _ => self.placed(self.tones.pitch(voice), voice),
        }
    }

    /// A pitch moved into the octave above the lowest note of the voicing, or above the highest for a ninth. The low
    /// notes of a left hand stay where they are.
    fn placed(&self, pitch: i64, voice: FigureTone) -> i64 {
        let Some([lowest, _, highest]) = self.voiced.filter(|_| voice.octaves >= 0) else {
            return pitch;
        };
        if voice.tone == ChordTone::Ninth {
            return highest + (pitch - highest).rem_euclid(HALF_STEPS_PER_OCTAVE);
        }
        let above = (pitch - lowest).rem_euclid(HALF_STEPS_PER_OCTAVE);
        lowest + above + voice.octaves * HALF_STEPS_PER_OCTAVE
    }
}

fn triad_index(tone: ChordTone) -> Option<usize> {
    [ChordTone::Root, ChordTone::Third, ChordTone::Fifth].iter().position(|each| *each == tone)
}

/// Whether a voice is the root an octave above another root of the strike. An added seventh or ninth replaces it.
fn doubles_root(voice: FigureTone, strike: &LaidStrike) -> bool {
    let lower = strike.voices.iter().find(|each| each.octaves >= 0 && each.tone == voice.tone);
    voice.tone == ChordTone::Root && lower.is_some_and(|lower| voice.octaves > lower.octaves)
}

/// Sets when each chord began, for a chord that comes back with no rest between. The clip's own notes between two
/// stretches are no rest.
pub(super) fn join_same_chords(stretches: &mut [ChordSpan], parts: &[ClipPart]) {
    for index in 1..stretches.len() {
        let (before, after) = stretches.split_at_mut(index);
        let previous = &before[index - 1];
        let stretch = &mut after[0];
        let mut between = parts[previous.part..stretch.part].iter().skip(1);
        if previous.chord == stretch.chord && between.all(|part| part.role != PartRole::Rest) {
            stretch.chord_start = previous.chord_start;
        }
    }
}

/// The stretch that a stretch leads into, which is the first one after the last since the clip repeats. None where the
/// clip's own notes or a rest are between the two.
pub(super) fn next_stretch<'s>(
    stretches: &'s [ChordSpan],
    index: usize,
    parts: &[ClipPart],
) -> Option<&'s ChordSpan> {
    let is_rest_of_beat = |part: &ClipPart| part.role == PartRole::RestOfBeat;
    let part = stretches[index].part;
    let (next, is_joined) = match stretches.get(index + 1) {
        Some(next) => (next, parts[part..next.part].iter().skip(1).all(is_rest_of_beat)),
        None => {
            let first = stretches.first()?;
            let mut between = parts[part + 1..].iter().chain(&parts[..first.part]);
            (first, between.all(is_rest_of_beat))
        }
    };
    is_joined.then_some(next)
}

/// Voices each chord nearest to the one before it. All stay within an octave of the first, so that a long clip does not
/// climb away from where it is written.
pub(super) fn voice_nearest(stretches: &mut [ChordSpan], voicing: &Voicing) {
    let Some(first) = stretches.first() else { return };
    let written = first.tones.triad();
    let mut before = voiced_triad(written, &written, voicing);
    let near_first = voicing.within_an_octave_of(&before);
    for stretch in stretches {
        let voiced = voiced_triad(stretch.tones.triad(), &before, &near_first);
        stretch.voiced = Some(voiced);
        before = voiced;
    }
}

/// A note that fits between the limits in no octave stays where it is, and is left out as it is struck.
fn voiced_triad(
    triad: [i64; TRIAD_NOTES],
    before: &[i64],
    voicing: &Voicing,
) -> [i64; TRIAD_NOTES] {
    let mut voiced = triad;
    for (pitch, nearest) in voiced.iter_mut().zip(voicing.pitches_nearest(&triad, before)) {
        *pitch = nearest.unwrap_or(*pitch);
    }
    voiced.sort();
    voiced
}
