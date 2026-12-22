// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The notes of a kit pattern's step: one for each hit that its chance lets play, all at once.

use llamatron_math::Rational;
use llamatron_midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_model::objects::pattern::kit_hits::KitHit;
use llamatron_model::objects::pattern::rows::MAX_PROBABILITY;
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track::Track;
use llamatron_model::values::tables::note::SHARP_NAMES;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_synthesis::synth::note_details::NoteMarks;

use crate::order::SeededRandom;
use crate::sound::{NoteGlide, NoteSound, Playable};

/// The notes that a kit sends in place of its sounds' own numbers, by sound.
pub(super) struct KitNotes(Vec<(i64, i64)>);

/// What a step adds to its hits: how long they last, the velocity a hit with none of its own plays at, and the velocity
/// of an accent. A pass that only counts plays every hit, whatever its chance.
pub(super) struct HitAdditions {
    pub(super) length: Rational,
    pub(super) default_velocity: i64,
    pub(super) accent: i64,
    pub(super) counting: bool,
}

impl KitNotes {
    /// The notes of the kit that a track plays through.
    pub(super) fn of(song: &Song, track: &Track) -> KitNotes {
        let instrument = song.instrument_of(track);
        KitNotes(instrument.map_or(Vec::new(), |held| held.kit_notes()))
    }

    fn note_of(&self, sound: i64) -> i64 {
        let found = self.0.iter().find(|(own, _)| *own == sound);
        found.map_or(sound, |(_, note)| *note)
    }

    fn note(&self, sound: i64, hit: &KitHit, play: &HitAdditions) -> NoteSound {
        let midi = self.note_of(sound);
        let accent = if hit.accent { play.accent } else { 0 };
        let velocity = hit.velocity.or_default(play.default_velocity) + accent;
        NoteSound {
            length: Some(play.length),
            midi,
            velocity: velocity.clamp(MIN_VELOCITY, MAX_VELOCITY),
            glide: NoteGlide::Off,
            marks: NoteMarks { accent: hit.accent, ..NoteMarks::default() },
            name: SHARP_NAMES[midi.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize],
        }
    }

    /// What a step's hits play together, or None where every one of them is left to chance and fails.
    pub(super) fn sound(
        &self,
        hits: &[(i64, KitHit)],
        play: &HitAdditions,
        rolls: &mut SeededRandom,
    ) -> Option<Playable> {
        let mut notes = Vec::with_capacity(hits.len());
        for (sound, hit) in hits {
            if play.counting || plays(hit, rolls) {
                notes.push(self.note(*sound, hit, play));
            }
        }
        match notes.as_slice() {
            [] => None,
            [note] => Some(Playable::Note(*note)),
            _ => Some(Playable::chord(notes)),
        }
    }
}

fn plays(hit: &KitHit, rolls: &mut SeededRandom) -> bool {
    hit.chance.is_none_or(|chance| {
        chance >= MAX_PROBABILITY || rolls.random() * (MAX_PROBABILITY as f64) < chance as f64
    })
}
