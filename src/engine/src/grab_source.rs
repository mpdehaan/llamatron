// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a track has played, for another track's grab steps to take notes from, as a step sequencer's note grab does: the note each position of a finished clip starts, a chord's its root, its first note as
//! built, by when it starts on the grid.

use llamatron_math::Rational;
use llamatron_model::values::scale::Scale;

use crate::clip::Clip;
use crate::error::Rendered;
use crate::sound::{struck_sounds, Playable};
use crate::timing::degree_note;

pub(crate) struct GrabSource {
    onsets: Vec<(Rational, i64)>,
}

impl GrabSource {
    pub(crate) fn of(clip: &Clip) -> Rendered<GrabSource> {
        let end = clip.total_length()?;
        let sounds = clip.resolved_sounds()?;
        let mut onsets = Vec::new();
        for (time, sound) in struck_sounds(&sounds, end) {
            onsets.push((time, root(sound, clip.scale.as_ref())?));
        }
        onsets.sort_by_key(|(time, _)| *time);
        Ok(GrabSource { onsets })
    }

    /// The MIDI number of the note most recently started at or before a time, or None before the first.
    pub(crate) fn note_at(&self, time: Rational) -> Option<i64> {
        let started = self.onsets.partition_point(|(start, _)| *start <= time);
        (started > 0).then(|| self.onsets[started - 1].1)
    }
}

fn root(sound: &Playable, scale: Option<&Scale>) -> Rendered<i64> {
    match sound {
        Playable::Note(note) => Ok(note.midi),
        Playable::Chord { notes, .. } => Ok(notes.first().map(|note| note.midi).unwrap_or(0)),
        Playable::Degree { .. } => Ok(degree_note(sound, scale)?.map_or(0, |note| note.midi)),
        _ => Ok(0),
    }
}
