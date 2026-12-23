// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When a finished clip sounds, which a musician reads from the track that carries the tune, to play round it: each stretch from when a note starts to when it stops, a held one past its place.

use llamatron_math::Rational;

use crate::clip::Clip;
use crate::error::Rendered;
use crate::positions::latest_started;
use crate::sound::Playable;

pub(crate) struct TuneSource {
    stretches: Vec<(Rational, Rational)>,
}

impl TuneSource {
    pub(crate) fn of(clip: &Clip) -> Rendered<TuneSource> {
        let mut stretches = Vec::new();
        let mut start = Rational::ZERO;
        for sound in clip.resolved_sounds()? {
            place_stretch(&sound, start, &mut stretches);
            start = start + sound.place();
        }
        stretches.sort();
        Ok(TuneSource { stretches })
    }

    /// Whether a note of the clip sounds at a time: one has started at or before it and not stopped.
    pub(crate) fn sounds_at(&self, time: Rational) -> bool {
        latest_started(&self.stretches, time).is_some_and(|end| time < *end)
    }

    /// When a note of the clip next starts after a time; None where none does.
    pub(crate) fn next_start_after(&self, time: Rational) -> Option<Rational> {
        let started = self.stretches.partition_point(|(start, _)| *start <= time);
        self.stretches.get(started).map(|(start, _)| *start)
    }
}

fn place_stretch(sound: &Playable, start: Rational, stretches: &mut Vec<(Rational, Rational)>) {
    match sound {
        Playable::Held { sound, .. } => place_stretch(sound, start, stretches),
        Playable::Phrase { parts, .. } => {
            let mut start = start;
            for part in parts {
                place_stretch(part, start, stretches);
                start = start + part.place();
            }
        }
        Playable::Rest(_) => {}
        other => stretches.push((start, start + other.place())),
    }
}
