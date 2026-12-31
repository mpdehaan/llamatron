// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A stretch of a clip under one chord, and the pitches that a figure plays over it.

use llamatron_math::Rational;
use llamatron_model::objects::generators::figures::voices::{ChordTone, FigureTone};
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

use crate::chord_source::HeardChord;
use crate::generators::accompaniment::clip_parts::{ClipPart, PartRole};
use crate::generators::accompaniment::keys_band::chord_tones::{
    chord_pitches, ChordTones, TRIAD_NOTES,
};
use crate::generators::accompaniment::keys_band::laid_figure::LaidStrike;
use crate::generators::note_limits::NoteLimits;
use crate::generators::voicing::Voicing;
use crate::sound::NoteSound;

const TRIAD_TONES: [ChordTone; TRIAD_NOTES] = [ChordTone::Root, ChordTone::Third, ChordTone::Fifth];

/// `part` is an index into the clip's parts, `chord_start` is when the chord began, which can be in an earlier
/// stretch, and `voiced` is the chord's notes, lowest first, where a voicing places them.
#[derive(Clone, Debug)]
pub(super) struct ChordSpan {
    pub(super) part: usize,
    pub(super) start: Rational,
    pub(super) end: Rational,
    pub(super) chord_start: Rational,
    pub(super) chord: HeardChord,
    pub(super) tones: ChordTones,
    pub(super) voiced: Option<Vec<i64>>,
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
        let struck = match chord_octaves(strike.voices) {
            Some(octaves) => self.whole_chord(strike.voices, octaves),
            None => self.figure_notes(strike.voices),
        };
        let mut pitches: Vec<i64> =
            struck.into_iter().filter_map(|pitch| limits.moved_inside(pitch)).collect();
        pitches.sort();
        pitches.dedup();
        pitches
    }

    /// Every note of the chord some octaves up, with the strike's own low notes under it. A root that the strike
    /// doubles an octave up is left out of a chord of more than three notes.
    fn whole_chord(&self, voices: &[FigureTone], octaves: i64) -> Vec<i64> {
        let chord = self.voiced.clone().unwrap_or_else(|| self.written_chord());
        let is_doubled = |voice: &&FigureTone| {
            chord.len() <= TRIAD_NOTES && voice.tone == ChordTone::Root && voice.octaves > octaves
        };
        let up = |pitch: i64, octaves: i64| pitch + octaves * HALF_STEPS_PER_OCTAVE;
        let low = voices.iter().filter(|voice| voice.octaves < 0);
        let low = low.map(|voice| self.tones.pitch(*voice));
        let doubled = voices.iter().filter(is_doubled);
        let doubled = doubled.filter_map(|voice| Some(up(*chord.first()?, voice.octaves)));
        chord.iter().map(|pitch| up(*pitch, octaves)).chain(low).chain(doubled).collect()
    }

    fn written_chord(&self) -> Vec<i64> {
        chord_pitches(self.tones.root, &self.chord.1)
    }

    fn figure_notes(&self, voices: &[FigureTone]) -> Vec<i64> {
        let is_triad = voices.iter().all(|voice| triad_index(voice.tone).is_some());
        voices.iter().map(|voice| self.pitch(*voice, is_triad)).collect()
    }

    /// In a voicing, a strike of the triad's notes alone plays them from the lowest up, so that a broken chord still
    /// rises and falls as it is written, and any other note is in the octave above the lowest of the voicing. The low
    /// notes of a left hand stay where they are.
    fn pitch(&self, voice: FigureTone, is_triad: bool) -> i64 {
        let Some(voiced) = self.voiced.as_ref().filter(|_| voice.octaves >= 0) else {
            return self.tones.pitch(voice);
        };
        let up = voice.octaves * HALF_STEPS_PER_OCTAVE;
        match triad_index(voice.tone).filter(|_| is_triad) {
            Some(index) => self.voiced_triad(voiced)[index] + up,
            None => above_lowest(voiced, self.tones.pitch(voice)) + up,
        }
    }

    /// The triad's notes where the voicing has them, lowest first.
    fn voiced_triad(&self, voiced: &[i64]) -> [i64; TRIAD_NOTES] {
        let is_same_class =
            |pitch: i64, note: i64| (pitch - note).rem_euclid(HALF_STEPS_PER_OCTAVE) == 0;
        let mut triad = self.tones.triad().map(|pitch| {
            let own = voiced.iter().copied().find(|note| is_same_class(pitch, *note));
            own.unwrap_or_else(|| above_lowest(voiced, pitch))
        });
        triad.sort();
        triad
    }
}

/// A pitch moved into the octave above the lowest of some others, which are given lowest first.
fn above_lowest(voiced: &[i64], pitch: i64) -> i64 {
    voiced
        .first()
        .map_or(pitch, |lowest| lowest + (pitch - lowest).rem_euclid(HALF_STEPS_PER_OCTAVE))
}

fn triad_index(tone: ChordTone) -> Option<usize> {
    TRIAD_TONES.iter().position(|each| *each == tone)
}

/// How many octaves up a strike plays the chord, or None for a strike of some of its notes. A strike of the root, the
/// third and the fifth together is the chord.
fn chord_octaves(voices: &[FigureTone]) -> Option<i64> {
    let upper: Vec<&FigureTone> = voices.iter().filter(|voice| voice.octaves >= 0).collect();
    let is_chord = TRIAD_TONES.iter().all(|tone| upper.iter().any(|voice| voice.tone == *tone));
    upper.first().filter(|_| is_chord).map(|voice| voice.octaves)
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
    let written = first.written_chord();
    let mut before = voiced_chord(&written, &written, voicing);
    let near_first = voicing.within_an_octave_of(&before);
    for stretch in stretches {
        before = voiced_chord(&stretch.written_chord(), &before, &near_first);
        stretch.voiced = Some(before.clone());
    }
}

/// A note that fits between the limits in no octave stays where it is, and is left out as it is struck.
fn voiced_chord(chord: &[i64], before: &[i64], voicing: &Voicing) -> Vec<i64> {
    let nearest = voicing.pitches_nearest(chord, before);
    let mut voiced: Vec<i64> =
        chord.iter().zip(nearest).map(|(pitch, nearest)| nearest.unwrap_or(*pitch)).collect();
    voiced.sort();
    voiced
}
