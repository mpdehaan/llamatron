// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arithmetic on the positions a clip lists: cutting positions to a length and taking
//! pieces out of them, which sections, repeats and generators need.

use llamatron_math::Rational;

use crate::sound::{NoteSound, Playable};

/// The event most recently started at or before a time, of events in the order they start; none before the first.
pub(crate) fn latest_started<Event>(
    events: &[(Rational, Event)],
    time: Rational,
) -> Option<&Event> {
    let started = events.partition_point(|(start, _)| *start <= time);
    events[..started].last().map(|(_, event)| event)
}

/// A position that lasts no longer than a length.
pub(crate) fn cut_position(position: &Playable, length: Rational) -> Playable {
    if position.place() <= length {
        return position.clone();
    }
    match position {
        Playable::Chord { notes, .. } => {
            Playable::chord(notes.iter().map(|note| cut_note(note, length)).collect())
        }
        other => other.with_length(Some(length)),
    }
}

fn cut_note(note: &NoteSound, length: Rational) -> NoteSound {
    if note.length.is_some_and(|own| own <= length) {
        return *note;
    }
    NoteSound { length: Some(length), ..*note }
}

/// Positions that last exactly a length, cutting notes off or adding a final rest.
pub(crate) fn fit_to_length(positions: &[Playable], length: Rational) -> Vec<Playable> {
    let mut result = Vec::new();
    let mut remaining = length;
    for position in positions {
        if remaining <= Rational::ZERO {
            break;
        }
        result.push(cut_position(position, remaining));
        remaining = remaining - position.place().min(remaining);
    }
    if remaining > Rational::ZERO {
        result.push(Playable::Rest(remaining));
    }
    result
}

/// The part of a position that starts offset into it and lasts length; the whole position is the position itself.
pub(crate) fn piece_of(position: &Playable, offset: Rational, length: Rational) -> Playable {
    let own = position.place();
    if offset == Rational::ZERO && own <= length {
        return position.clone();
    }
    match position {
        Playable::Rest(_) => Playable::Rest(length),
        Playable::Held { .. } | Playable::Phrase { .. } => match sound_from(position, offset) {
            None => Playable::Rest(length),
            Some(Playable::Held { sound, .. }) => {
                Playable::Held { length: (own - offset).min(length), sound }
            }
            Some(Playable::Phrase { parts, .. }) => {
                Playable::Phrase { length: (own - offset).min(length), parts }
            }
            Some(_) => Playable::Rest(length),
        },
        Playable::Chord { notes, .. } => {
            let pieces: Vec<NoteSound> = notes
                .iter()
                .filter(|note| offset < note.length.unwrap_or(Rational::ZERO))
                .map(|note| note_piece(note, offset, length))
                .collect();
            if pieces.is_empty() {
                return Playable::Rest(length);
            }
            Playable::chord(pieces)
        }
        note @ Playable::Note(_) => note.with_length(Some((own - offset).min(length))),
    }
}

fn note_piece(note: &NoteSound, offset: Rational, length: Rational) -> NoteSound {
    let own = note.length.unwrap_or(Rational::ZERO);
    if offset == Rational::ZERO && own <= length {
        return *note;
    }
    NoteSound { length: Some((own - offset).min(length)), ..*note }
}

/// What is left of a held sound or phrase from offset into it, with its length still the held place's, or None if it's over.
pub fn sound_from(held: &Playable, offset: Rational) -> Option<Playable> {
    match held {
        Playable::Held { length, sound } => {
            let longest = notes_of(sound)
                .iter()
                .map(|note| note.length.unwrap_or(Rational::ZERO))
                .filter(|own| offset < *own)
                .max()?;
            let piece = piece_of(sound, offset, longest - offset);
            if piece.is_rest() {
                return None;
            }
            Some(Playable::Held { length: *length, sound: Box::new(piece) })
        }
        Playable::Phrase { length, parts } => {
            let mut kept = Vec::new();
            let mut start = Rational::ZERO;
            for part in parts {
                let end = start + part.place();
                if offset < end {
                    if offset > start {
                        kept.push(piece_of(part, offset - start, end - offset));
                    } else {
                        kept.push(part.clone());
                    }
                }
                start = end;
            }
            if kept.is_empty() {
                return None;
            }
            Some(Playable::Phrase { length: *length, parts: kept })
        }
        _ => None,
    }
}

/// How long positions last, one after another.
pub(crate) fn total_length(positions: &[Playable]) -> Rational {
    positions.iter().fold(Rational::ZERO, |total, position| total + position.place())
}

/// The notes of a note or chord.
pub(crate) fn notes_of(sound: &Playable) -> Vec<NoteSound> {
    match sound {
        Playable::Note(note) => vec![*note],
        Playable::Chord { notes, .. } => notes.clone(),
        _ => Vec::new(),
    }
}
