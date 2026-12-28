// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of a clip that an Accompaniment plays over chords: its chords, its single notes, its rests, and, in a clip
//! with no chord of its own, the stretches with nothing written while a chord of the track that Chords from names is down.

use llamatron_math::Rational;
use llamatron_synthesis::synth::note_details::NoteMarks;

use crate::chord_source::ChordSource;
use crate::clip::Clip;
use crate::error::Rendered;
use crate::generators::parts::{lasting, parts_of, ClipEvent};
use crate::positions::notes_of;
use crate::sound::{struck_sounds, NoteSound, Playable};

/// What a part of a clip is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PartRole {
    /// Two or more notes struck together, which an Accompaniment plays its own way.
    Chord,
    /// Nothing written, in a clip with no chord of its own, while a chord of the track followed is down: a note that
    /// lasts as long as the stretch, at the pitch that the chord is played around.
    Filled,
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

/// The parts of a clip, one after another, given the song's beat and the chords of the track that Chords from names, if
/// it names one. That track fills only a clip that has no chord of its own: in a clip that has one, a rest is a rest.
/// A clip with no notes of its own is one filled stretch, where there is such a track.
pub(super) fn clip_parts(
    clip: &Clip,
    beat: Rational,
    followed: Option<&ChordSource>,
) -> Rendered<Vec<ClipPart>> {
    let sounds = clip.resolved_sounds()?;
    let Some(lowest) = lowest_note(&sounds, clip.total_length()?) else {
        return parts_with_no_note(clip, followed);
    };
    let events = with_joined_rests(parts_of(&sounds));
    let filling = followed.filter(|_| !has_chord(&events));
    let mut parts = Vec::new();
    let mut next_beat = Rational::ZERO;
    for event in events {
        if event.sound.is_rest() {
            parts.extend(rest_parts(&event, next_beat, lowest, filling));
            continue;
        }
        next_beat = beat_at_or_after(event.start + event.place, beat);
        let role = role_of(&event);
        parts.push(ClipPart { event, role });
    }
    Ok(parts)
}

fn parts_with_no_note(clip: &Clip, followed: Option<&ChordSource>) -> Rendered<Vec<ClipPart>> {
    let filled = match followed {
        Some(chords) => chords.filling(clip)?.sounds,
        None => clip.resolved_sounds()?,
    };
    let part = |event: ClipEvent| {
        let role = if event.is_note() { PartRole::Filled } else { PartRole::Rest };
        ClipPart { event, role }
    };
    Ok(parts_of(&filled).into_iter().map(part).collect())
}

fn has_chord(events: &[ClipEvent]) -> bool {
    events.iter().any(|event| role_of(event) == PartRole::Chord)
}

fn role_of(event: &ClipEvent) -> PartRole {
    if event.is_note() && event.notes().len() > 1 && event.place > Rational::ZERO {
        PartRole::Chord
    } else {
        PartRole::AsWritten
    }
}

/// The parts of a rest: what is left of the beat that the sound before it ends in, then a filled stretch while a chord of
/// the track that fills the clip is down, if one does, at the clip's lowest note and as loud.
fn rest_parts(
    rest: &ClipEvent,
    next_beat: Rational,
    lowest: NoteSound,
    filling: Option<&ChordSource>,
) -> Vec<ClipPart> {
    let end = rest.start + rest.place;
    let free = next_beat.clamp(rest.start, end);
    let mut parts = rest_between(rest.start, free, PartRole::RestOfBeat);
    let mut now = free;
    for (start, until) in filling.map_or_else(Vec::new, |chords| chords.sounding_between(free, end))
    {
        parts.extend(rest_between(now, start, PartRole::Rest));
        let note = NoteSound { marks: NoteMarks::default(), ..lowest };
        let place = until - start;
        let event = ClipEvent::struck(start, place, lasting(&Playable::Note(note), place));
        parts.push(ClipPart { event, role: PartRole::Filled });
        now = until;
    }
    parts.extend(rest_between(now, end, PartRole::Rest));
    parts
}

fn beat_at_or_after(time: Rational, beat: Rational) -> Rational {
    Rational::whole((time / beat).ceil()) * beat
}

/// A rest from one time to another, or nothing where no time is between them.
fn rest_between(start: Rational, end: Rational, role: PartRole) -> Vec<ClipPart> {
    if start >= end {
        return Vec::new();
    }
    vec![ClipPart { event: ClipEvent::rest(start, end - start), role }]
}

/// The lowest note that a clip's sounds strike, or None where they strike none.
fn lowest_note(sounds: &[Playable], end: Rational) -> Option<NoteSound> {
    let struck = struck_sounds(sounds, end);
    struck.into_iter().flat_map(|(_, sound)| notes_of(sound)).min_by_key(|note| note.midi)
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
