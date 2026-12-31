// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of a clip that a Style plays over chords: its chords, its single notes and its rests.

use llamatron_math::Rational;

use crate::clip::Clip;
use crate::error::Rendered;
use crate::generators::parts::{parts_of, ClipEvent};

/// What a part of a clip is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PartRole {
    /// Two or more notes struck together, which a Style plays its own way.
    Chord,
    /// A single note, or anything else that plays as it is written.
    AsWritten,
    /// Nothing: what is left of the beat that a note or a chord of the clip ends in.
    RestOfBeat,
    /// Nothing: a rest.
    Rest,
}

/// A part of a clip, and what it is.
#[derive(Clone, Debug)]
pub(super) struct ClipPart {
    pub(super) event: ClipEvent,
    pub(super) role: PartRole,
}

/// The parts of a clip, one after another, given the song's beat.
pub(super) fn clip_parts(clip: &Clip, beat: Rational) -> Rendered<Vec<ClipPart>> {
    let mut parts = Vec::new();
    let mut next_beat = Rational::ZERO;
    for event in with_joined_rests(parts_of(&clip.resolved_sounds()?)) {
        if event.sound.is_rest() {
            parts.extend(rest_parts(&event, next_beat));
            continue;
        }
        next_beat = beat_at_or_after(event.start + event.place, beat);
        let role = role_of(&event);
        parts.push(ClipPart { event, role });
    }
    Ok(parts)
}

fn role_of(event: &ClipEvent) -> PartRole {
    if event.is_note() && event.notes().len() > 1 && event.place > Rational::ZERO {
        PartRole::Chord
    } else {
        PartRole::AsWritten
    }
}

/// The parts of a rest: what is left of the beat that the sound before it ends in, then the rest after it.
fn rest_parts(rest: &ClipEvent, next_beat: Rational) -> impl Iterator<Item = ClipPart> {
    let end = rest.start + rest.place;
    let beat_ends = next_beat.clamp(rest.start, end);
    let rest_of_beat = rest_between(rest.start, beat_ends, PartRole::RestOfBeat);
    rest_of_beat.into_iter().chain(rest_between(beat_ends, end, PartRole::Rest))
}

fn beat_at_or_after(time: Rational, beat: Rational) -> Rational {
    Rational::whole((time / beat).ceil()) * beat
}

/// A rest from one time to another, or None where no time is between them.
fn rest_between(start: Rational, end: Rational, role: PartRole) -> Option<ClipPart> {
    (start < end).then(|| ClipPart { event: ClipEvent::rest(start, end - start), role })
}

/// Parts in which each run of rests is one rest.
fn with_joined_rests(parts: Vec<ClipEvent>) -> Vec<ClipEvent> {
    let mut joined: Vec<ClipEvent> = Vec::new();
    for part in parts {
        match joined.last_mut() {
            Some(last) if last.sound.is_rest() && part.sound.is_rest() => {
                *last = ClipEvent::rest(last.start, last.place + part.place);
            }
            _ => joined.push(part),
        }
    }
    joined
}
