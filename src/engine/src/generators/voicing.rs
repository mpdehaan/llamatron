// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Voices each chord of a clip in the inversion and octave nearest to the chord before it, between Lowest note and
//! Highest note.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::generators::voicing::{is_voiced, ROOT_IN_BASS};
use llamatron_model::objects::generators::GeneratorSettings;

use crate::clip::Clip;
use crate::error::Rendered;
use crate::generators::nearest_voicing::nearest_voicing;
use crate::generators::note_limits::NoteLimits;
use crate::sound::{NoteSound, Playable};

pub(crate) struct Voicing {
    limits: NoteLimits,
    is_root_in_bass: bool,
}

impl Voicing {
    /// None for a mode, or a setting of it, that plays its chords as they are.
    pub(crate) fn from_settings(settings: &GeneratorSettings) -> Option<Voicing> {
        is_voiced(settings).then(|| Voicing {
            limits: NoteLimits::from_settings(settings),
            is_root_in_bass: settings.get(&ROOT_IN_BASS),
        })
    }

    /// The voicing with its limits no further than an octave from some pitches, given lowest first.
    pub(crate) fn within_an_octave_of(&self, pitches: &[i64]) -> Voicing {
        Voicing { limits: self.limits.within_an_octave_of(pitches), ..*self }
    }

    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        let mut before: Option<Vec<i64>> = None;
        let sounds = clip.resolved_sounds()?;
        let voiced = sounds.iter().map(|sound| self.voiced(sound, &mut before)).collect();
        Ok(Clip { sounds: voiced, ..clip.clone() })
    }

    /// `before` is the pitches of the chord before, lowest first, and becomes those of this one. The first chord plays as
    /// it is written, also where it is outside the limits.
    fn voiced(&self, sound: &Playable, before: &mut Option<Vec<i64>>) -> Playable {
        match sound {
            Playable::Held { length, sound } => Playable::held(self.voiced(sound, before), *length),
            Playable::Chord { notes, .. } => {
                let voiced = match before.as_deref() {
                    Some(before) => self.voiced_notes(notes, before),
                    None => notes.clone(),
                };
                if voiced.is_empty() {
                    return Playable::Rest(sound.place());
                }
                let mut pitches: Vec<i64> = voiced.iter().map(|note| note.midi).collect();
                pitches.sort();
                *before = Some(pitches);
                Playable::chord(voiced)
            }
            other => other.clone(),
        }
    }

    /// The notes stay in the order they are written in, which an arpeggiator can play them in.
    fn voiced_notes(&self, notes: &[NoteSound], before: &[i64]) -> Vec<NoteSound> {
        let mut lowest_first: Vec<usize> = (0..notes.len()).collect();
        lowest_first.sort_by_key(|place| notes[*place].midi);
        let pitches: Vec<i64> = lowest_first.iter().map(|place| notes[*place].midi).collect();
        let nearest = self.pitches_nearest(&pitches, before);
        let mut moved: Vec<(usize, Option<i64>)> = lowest_first.into_iter().zip(nearest).collect();
        moved.sort_by_key(|(place, _)| *place);
        let voiced = notes.iter().zip(moved);
        voiced.filter_map(|(note, (_, pitch))| note.half_step(pitch? - note.midi)).collect()
    }

    /// Where each pitch of a chord goes, the chord given lowest first. Where no inversion fits between the limits, each
    /// pitch moves by octaves until it fits, and is None where it never does.
    pub(crate) fn pitches_nearest(&self, pitches: &[i64], before: &[i64]) -> Vec<Option<i64>> {
        match self.nearest(pitches, before) {
            Some(voiced) => voiced.into_iter().map(Some).collect(),
            None => pitches.iter().map(|pitch| self.limits.moved_inside(*pitch)).collect(),
        }
    }

    fn nearest(&self, pitches: &[i64], before: &[i64]) -> Option<Vec<i64>> {
        if !self.is_root_in_bass {
            return nearest_voicing(pitches, before, |tried| self.limits.has_all(tried));
        }
        let (lowest, others) = pitches.split_first()?;
        let bass = self.limits.moved_inside(*lowest)?;
        let target = if before.len() > 1 { &before[1..] } else { before };
        let is_over_bass = |tried: &[i64]| tried.iter().all(|pitch| *pitch > bass);
        let fits = |tried: &[i64]| self.limits.has_all(tried) && is_over_bass(tried);
        let voiced = nearest_voicing(others, target, fits)?;
        Some([bass].into_iter().chain(voiced).collect())
    }
}
