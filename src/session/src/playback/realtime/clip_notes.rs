// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's notes as they sound, read from its events counted from its scene's start: what the green light after a
//! track's name asks, and what sounds at a moment where a clip is cut.

use crate::playback::realtime::timeline::{TimelineEvent, NOTE_OFF, NOTE_ON};

/// A note of a clip as it sounds: its start and end in seconds from the scene's start.
#[derive(Clone, Copy, Debug, PartialEq)]
struct HeardClipNote {
    on: f64,
    off: f64,
}

/// A note's port, channel and number, which say which note off ends it; keys sort by port, then channel, then number.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct NoteId {
    pub(crate) port: String,
    pub(crate) channel: i64,
    pub(crate) number: i64,
}

/// A note that has started and not yet ended: its key and when it started.
struct OpenNote {
    key: NoteId,
    on: f64,
}

/// Each note on with its note off, keyswitches left out.
fn heard_notes(events: &[TimelineEvent]) -> Vec<HeardClipNote> {
    let mut notes = Vec::new();
    let mut open: Vec<OpenNote> = Vec::new();
    for event in events.iter().filter(|event| !event.switch) {
        let key = NoteId { port: event.port.clone(), channel: event.channel, number: event.number };
        if event.kind == NOTE_ON {
            open.retain(|held| held.key != key);
            open.push(OpenNote { key, on: event.seconds });
        } else if event.kind == NOTE_OFF {
            if let Some(place) = open.iter().position(|held| held.key == key) {
                let ended = open.remove(place);
                notes.push(HeardClipNote { on: ended.on, off: event.seconds });
            }
        }
    }
    notes
}

/// Whether a note of the clip sounds at a moment counted from the scene's start.
pub(crate) fn is_sounding(events: &[TimelineEvent], elapsed: f64) -> bool {
    heard_notes(events).iter().any(|note| note.on <= elapsed && note.off > elapsed)
}

/// The key of every note that has started and not ended at a moment, for cutting the clip there.
pub(crate) fn sounding_across(events: &[TimelineEvent], elapsed: f64) -> Vec<NoteId> {
    let mut notes: Vec<NoteId> = Vec::new();
    for event in events {
        if event.seconds >= elapsed {
            break;
        }
        let key = NoteId { port: event.port.clone(), channel: event.channel, number: event.number };
        if event.kind == NOTE_ON {
            if !notes.contains(&key) {
                notes.push(key);
            }
        } else if event.kind == NOTE_OFF {
            notes.retain(|held| *held != key);
        }
    }
    notes.sort();
    notes
}
