// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A phrase laid out in time as frames, every renderer's reading of it: each frame the targets and sources of the
//! sound sounding then (`../llamatron_designs/notes/synthesis/SPEECH.md` 4.1).
//!
//! A frame lasts 5 ms, the update interval of Klatt's Table I; a renderer moves its formants between frames by its
//! own followers (SPEECH.md 3.5). A vowel glides from its first formants to its last over its frames; a plosive is a
//! closure (silence, or the voice bar for b, d and g), a burst and, for p, t and k, aspiration through the next sound's
//! formants; an affricate is a closure and its frication, half its length each; h breathes through the next sound's
//! formants. A consonant bends the ends of the vowels beside it, the bend fading over its length, as eSpeak NG
//! (GPL-3.0-or-later) applies its consonants' `Vowelin` and `Vowelout` (SPEECH.md 3.5).

use super::constants::sounds::{BREATH, VOICE_BAR};
use super::constants::voices::{Delivery, VoiceRow};
use super::intonation::spoken_pitch;
use super::lengths::{is_noisy, lengths_of, SpeechTiming};
use super::line::{Emphasis, Phrase, SpokenSound};
use super::settings::PitchSource;
use super::sounds::{
    FormantTarget, FormantTargets, FormantsFrom, Nasal, NoiseShape, SoundKind, SoundRow,
    SoundSource, VowelBend, BAND_COUNT, FORMANT_COUNT, OFF,
};
use super::stress::Stress;

/// How long a frame lasts, in milliseconds.
pub const FRAME_LENGTH: f32 = 5.0;
/// A plosive's burst, in frames (5 to 10 ms in SPEECH.md 4.1).
const BURST_FRAMES: usize = 2;
/// A voiceless plosive's aspiration before voicing starts, in milliseconds, the usual English voice onset time: a
/// starting value tuned by ear (SPEECH.md 4.1).
const ASPIRATION_LENGTH: f32 = 50.0;
/// Where in its frame a vowel's glide is taken, as a share of the frame.
const FRAME_MIDDLE: f32 = 0.5;
/// The mark ending a line that asks, which Spoken pitch ends rising.
const QUESTION_MARK: char = '?';
/// A vowel's amplitude by its stress, as eSpeak NG (GPL-3.0-or-later) sets English's (`stress_amps2` in
/// `tr_languages.c`): unstressed 18, stressed 20, the stressed vowel of a word typed in capitals 25, and the last vowel
/// before a pause or the line's end at most 19 (`LOPT_MAXAMP_EOC`). They scale the sound linearly: an unstressed vowel
/// sounds at the voicing its row declares, a stressed one 0.9 dB over it (SPEECH.md 3.6).
const UNSTRESSED_AMPLITUDE: f32 = 18.0;
const STRESSED_AMPLITUDE: f32 = 20.0;
const EMPHASIZED_AMPLITUDE: f32 = 25.0;
const CLAUSE_END_AMPLITUDE: f32 = 19.0;
const DECIBELS_A_DECADE: f32 = 20.0;

/// What sounds during one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// The place in its phrase of the sound the frame belongs to.
    pub sound: usize,
    pub formants: FormantTargets,
    pub nasal: Option<Nasal>,
    pub noise: NoiseShape,
    pub source: SoundSource,
    pub stress: Stress,
    /// Whether the frame belongs to a noisy consonant, whose length and noise Consonants sets.
    pub is_noisy: bool,
}

/// A line of Words as every renderer reads it: its frames, and each frame's pitch in half steps from the note, which
/// Spoken pitch sets and Note leaves at none; a line the front end refuses has none, and says nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct SaidFrames {
    pub(crate) frames: Vec<Frame>,
    pub(crate) pitches: Vec<f64>,
}

impl SaidFrames {
    /// A line's frames in a voice: its syllables evened where the voice says them alike, and its spoken pitch's rise
    /// and fall kept by the voice's share of it.
    pub(super) fn of(
        line: &str,
        timing: SpeechTiming,
        pitch: PitchSource,
        voice: &VoiceRow,
    ) -> SaidFrames {
        let Ok(phrase) = Phrase::from_line(line) else {
            return SaidFrames::default();
        };
        let phrase = match voice.delivery {
            Delivery::Stressed => phrase,
            Delivery::Even => phrase.evened(),
        };
        let frames = frames_of(&phrase, timing);
        let pitches = match pitch {
            PitchSource::Spoken => spoken_pitch(&frames, line.trim_end().ends_with(QUESTION_MARK)),
            PitchSource::Note => vec![0.0; frames.len()],
        };
        let pitches = pitches.into_iter().map(|half_steps| half_steps * voice.intonation).collect();
        SaidFrames { frames, pitches }
    }
}

/// The frames a phrase lasts at a pace and a balance of consonants.
pub fn frames_of(phrase: &Phrase, timing: SpeechTiming) -> Vec<Frame> {
    let sounds = phrase.sounds();
    let lengths = lengths_of(phrase, timing);
    let mut frames = Vec::new();
    for (at, length) in lengths.into_iter().enumerate() {
        let layout = Layout { sounds, at, timing };
        layout.lay_out(frame_count(length), &mut frames);
    }
    frames
}

/// The frames a length takes, at least one.
fn frame_count(length: f32) -> usize {
    ((length / FRAME_LENGTH).round() as usize).max(1)
}

/// One sound of a phrase being laid out.
struct Layout<'a> {
    sounds: &'a [SpokenSound],
    at: usize,
    timing: SpeechTiming,
}

impl Layout<'_> {
    fn row(&self) -> &'static SoundRow {
        self.sounds[self.at].sound.row()
    }

    fn lay_out(&self, count: usize, frames: &mut Vec<Frame>) {
        let row = self.row();
        match row.kind {
            SoundKind::Vowel => {
                let bends = self.vowel_bends();
                frames.extend((0..count).map(|frame| {
                    let share = (frame as f32 + FRAME_MIDDLE) / count as f32;
                    let own = glided(&row.start, &row.end, share);
                    let since_start = (frame as f32 + FRAME_MIDDLE) * FRAME_LENGTH;
                    let before_end = count as f32 * FRAME_LENGTH - since_start;
                    self.frame(bends.bent(own, since_start, before_end), self.stressed(row.source))
                }));
            }
            SoundKind::Plosive => self.lay_out_plosive(count, frames),
            SoundKind::Affricate => {
                let closure = count / 2;
                frames.extend((0..closure).map(|_| self.closure()));
                frames.extend((closure..count).map(|_| self.noise(row.start, row.source)));
            }
            _ => frames.extend((0..count).map(|_| self.noise(self.own_formants(), row.source))),
        }
    }

    fn lay_out_plosive(&self, count: usize, frames: &mut Vec<Frame>) {
        let row = self.row();
        frames.extend((0..count).map(|_| self.closure()));
        if self.is_before_closure() {
            return;
        }
        frames.extend((0..BURST_FRAMES).map(|_| self.noise(self.own_formants(), row.source)));
        if !self.is_aspirated() {
            return;
        }
        let stretched = ASPIRATION_LENGTH * self.timing.consonant_stretch();
        let aspiration = frame_count(self.timing.paced(stretched, 0.0));
        frames.extend((0..aspiration).map(|_| self.noise(self.following_formants(), BREATH)));
    }

    /// Whether the next sound starts with a closure of its own (a plosive or an affricate), so that a plosive before it
    /// is held shut into it and never released: the k of "quick brown", which would otherwise burst between the words.
    fn is_before_closure(&self) -> bool {
        self.sounds.get(self.at + 1).is_some_and(|next| {
            matches!(next.sound.kind(), SoundKind::Plosive | SoundKind::Affricate)
        })
    }

    /// Whether a plosive is released into aspiration: a voiceless one before a vowel or a sonorant, never after a
    /// voiceless fricative (the t of "stop"), and never before another consonant, a pause or the line's end, where
    /// English releases it unaspirated (Klatt 1980's text; "fox" and "jumps" would otherwise end in 50 ms of breath).
    fn is_aspirated(&self) -> bool {
        let is_after_hiss = self.at.checked_sub(1).is_some_and(|before| {
            let row = self.sounds[before].sound.row();
            row.kind == SoundKind::Fricative && !row.source.is_voiced()
        });
        let is_before_voice = self.sounds.get(self.at + 1).is_some_and(|next| {
            matches!(next.sound.kind(), SoundKind::Vowel | SoundKind::Sonorant)
        });
        !self.row().source.is_voiced() && is_before_voice && !is_after_hiss
    }

    /// A vowel's source, its voicing raised by its stress as eSpeak NG raises English's: the declared voicing is an
    /// unstressed vowel's.
    fn stressed(&self, source: SoundSource) -> SoundSource {
        let spoken = &self.sounds[self.at];
        let amplitude = match (spoken.stress, spoken.emphasis) {
            (Stress::Stressed, Emphasis::Emphasized) => EMPHASIZED_AMPLITUDE,
            (Stress::Stressed, Emphasis::Plain) => STRESSED_AMPLITUDE,
            (Stress::Unstressed, _) => UNSTRESSED_AMPLITUDE,
        };
        let amplitude =
            if self.is_clause_end() { amplitude.min(CLAUSE_END_AMPLITUDE) } else { amplitude };
        let raised = DECIBELS_A_DECADE * (amplitude / UNSTRESSED_AMPLITUDE).log10();
        SoundSource { voicing: source.voicing + raised, ..source }
    }

    /// Whether no vowel follows this sound before a pause or the line's end.
    fn is_clause_end(&self) -> bool {
        let after = &self.sounds[self.at + 1..];
        let clause = after.iter().take_while(|spoken| spoken.sound.kind() != SoundKind::Pause);
        !clause.into_iter().any(|spoken| spoken.sound.is_vowel())
    }

    /// The closure of a plosive or an affricate: silence, or the voice bar where it is voiced.
    fn closure(&self) -> Frame {
        let row = self.row();
        let voicing = if row.source.is_voiced() { VOICE_BAR } else { OFF };
        let source = SoundSource { voicing, frication: OFF, aspiration: OFF };
        let silent = NoiseShape { bands: [OFF; BAND_COUNT], ..row.noise };
        Frame { noise: silent, ..self.frame(self.own_formants(), source) }
    }

    /// A frame of the sound's own noise, set by Consonants where it is a noisy consonant.
    fn noise(&self, formants: FormantTargets, source: SoundSource) -> Frame {
        let row = self.row();
        let source = if is_noisy(row.kind) { self.consonant_noise(source) } else { source };
        self.frame(formants, source)
    }

    fn consonant_noise(&self, source: SoundSource) -> SoundSource {
        let gain = self.timing.noise_gain();
        let level = |level: f32| match gain {
            Some(gain) if level > OFF => (level + gain).max(OFF),
            _ => OFF,
        };
        SoundSource {
            frication: level(source.frication),
            aspiration: level(source.aspiration),
            ..source
        }
    }

    fn frame(&self, formants: FormantTargets, source: SoundSource) -> Frame {
        let row = self.row();
        let stress = self.sounds[self.at].stress;
        Frame {
            sound: self.at,
            formants,
            nasal: row.nasal,
            noise: row.noise,
            source,
            stress,
            is_noisy: is_noisy(row.kind),
        }
    }

    /// The sound's formants: its own, or the next sound's where it breathes through them.
    fn own_formants(&self) -> FormantTargets {
        match self.row().formants_from {
            FormantsFrom::Own => self.row().start,
            FormantsFrom::Following { first_bandwidth } => {
                let mut formants = self.following_formants();
                formants[0].bandwidth = first_bandwidth;
                formants
            }
        }
    }

    /// The first formants of the next sound, the sound's own where none follows: a following vowel's as this sound
    /// bends them, so that a plosive's breath runs into the vowel's bent start.
    fn following_formants(&self) -> FormantTargets {
        let Some(next) = self.sounds.get(self.at + 1) else {
            return self.row().start;
        };
        let start = next.sound.row().start;
        match self.row().bends.after {
            Some(bend) if next.sound.is_vowel() => bend.bent(&start),
            _ => start,
        }
    }

    /// How the consonants beside a vowel bend its two ends: the one before it its start, the one after it its end.
    fn vowel_bends(&self) -> VowelEdges {
        let row = self.row();
        let before = self.at.checked_sub(1).map(|at| self.sounds[at].sound.row());
        let after = self.sounds.get(self.at + 1).map(|next| next.sound.row());
        VowelEdges {
            start: before
                .and_then(|consonant| consonant.bends.after)
                .map(|bend| EdgeBend::of(&bend, &row.start)),
            end: after
                .and_then(|consonant| consonant.bends.before)
                .map(|bend| EdgeBend::of(&bend, &row.end)),
        }
    }
}

/// How far a consonant moves each of a vowel's formants where the two meet, in Hz, and over how many milliseconds the
/// move fades into the vowel's own formants.
struct EdgeBend {
    moves: [f32; FORMANT_COUNT],
    length: f32,
}

impl EdgeBend {
    fn of(bend: &VowelBend, formants: &FormantTargets) -> EdgeBend {
        let bent = bend.bent(formants);
        let mut moves = [0.0; FORMANT_COUNT];
        for (moved, (bent, own)) in moves.iter_mut().zip(bent.iter().zip(formants)) {
            *moved = bent.frequency - own.frequency;
        }
        EdgeBend { moves, length: bend.length }
    }

    /// The share of the move left at a distance from the meeting, in milliseconds: all of it there, falling evenly
    /// to none at the bend's length.
    fn share_at(&self, distance: f32) -> f32 {
        (1.0 - distance / self.length).max(0.0)
    }
}

/// The bends of a vowel's start and end by the consonants beside it, none where no consonant bends it.
struct VowelEdges {
    start: Option<EdgeBend>,
    end: Option<EdgeBend>,
}

impl VowelEdges {
    /// A vowel's own formants at a time since its start and before its end, in milliseconds, bent by its edges.
    fn bent(
        &self,
        mut formants: FormantTargets,
        since_start: f32,
        before_end: f32,
    ) -> FormantTargets {
        let edges = [(&self.start, since_start), (&self.end, before_end)];
        for (edge, distance) in edges {
            let Some(edge) = edge else { continue };
            let share = edge.share_at(distance);
            for (formant, moved) in formants.iter_mut().zip(edge.moves) {
                formant.frequency += moved * share;
            }
        }
        formants
    }
}

/// FormantTargets a share of the way from a start to an end.
fn glided(start: &FormantTargets, end: &FormantTargets, share: f32) -> FormantTargets {
    let between = |from: f32, to: f32| from + (to - from) * share;
    let mut formants = *start;
    for (formant, (from, to)) in formants.iter_mut().zip(start.iter().zip(end)) {
        *formant = FormantTarget {
            frequency: between(from.frequency, to.frequency),
            bandwidth: between(from.bandwidth, to.bandwidth),
        };
    }
    formants
}
