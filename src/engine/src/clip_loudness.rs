// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How loud a clip plays: its velocity, its scene's and its track's, and the velocity fades of its scene and its own,
//! each a percentage of the others, scale the velocity of each of its notes.

use llamatron_math::Rational;
use llamatron_midi::{MAX_VELOCITY, MIN_VELOCITY};

use crate::fades::ClipFade;
use crate::sound::{NoteSound, Playable};
use crate::units::UNCHANGED_PERCENT;

/// The percentages of a note's written velocity that a clip plays at: its track's, its scene's and its own, each where
/// it is set; and the velocity fades of its scene and its own, of each a fade in before a fade out.
pub(crate) struct ClipVelocity {
    pub(crate) levels: Vec<Option<i64>>,
    pub(crate) fades: Vec<Vec<ClipFade>>,
}

impl ClipVelocity {
    pub(crate) fn is_as_written(&self) -> bool {
        self.level() == Rational::whole(UNCHANGED_PERCENT) && self.fades.iter().all(Vec::is_empty)
    }

    /// A clip's sounds, each at its percentage of its written velocity at the time it starts.
    pub(crate) fn applied_to(&self, sounds: &[Playable]) -> Vec<Playable> {
        let level = self.level();
        let mut now = Rational::ZERO;
        let mut result = Vec::with_capacity(sounds.len());
        for sound in sounds {
            result.push(with_velocity(sound, self.faded(level, now)));
            now = now + sound.place();
        }
        result
    }

    /// The levels multiplied, as a percentage.
    fn level(&self) -> Rational {
        let set = self.levels.iter().flatten();
        set.map(|level| Rational::whole(i128::from(*level)))
            .fold(Rational::whole(UNCHANGED_PERCENT), scaled)
    }

    /// A level at a time from the clip's start, by the fade of the scene and the fade of the clip there. Where a fade in
    /// and a fade out of one of them overlap, the fade in is used.
    fn faded(&self, level: Rational, time: Rational) -> Rational {
        let percent = |fades: &Vec<ClipFade>| fades.iter().find_map(|fade| fade.percent_at(time));
        self.fades.iter().filter_map(percent).fold(level, scaled)
    }
}

/// A level scaled by a percentage.
fn scaled(level: Rational, percent: Rational) -> Rational {
    level * percent / Rational::whole(UNCHANGED_PERCENT)
}

fn scaled_note(note: &NoteSound, percent: Rational) -> NoteSound {
    let velocity = scaled(Rational::whole(note.velocity as i128), percent)
        .round()
        .clamp(MIN_VELOCITY as i128, MAX_VELOCITY as i128) as i64;
    NoteSound { velocity, ..*note }
}

/// A sound with every note's velocity scaled by a percentage, limited to the velocities MIDI allows.
fn with_velocity(sound: &Playable, percent: Rational) -> Playable {
    match sound {
        Playable::Note(note) => Playable::Note(scaled_note(note, percent)),
        Playable::Chord { length, notes } => Playable::Chord {
            length: *length,
            notes: notes.iter().map(|note| scaled_note(note, percent)).collect(),
        },
        Playable::Held { length, sound } => {
            Playable::Held { length: *length, sound: Box::new(with_velocity(sound, percent)) }
        }
        Playable::Phrase { length, parts } => Playable::Phrase {
            length: *length,
            parts: parts.iter().map(|part| with_velocity(part, percent)).collect(),
        },
        rest @ Playable::Rest(_) => rest.clone(),
    }
}
