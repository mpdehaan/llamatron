// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The notes that a figure strikes, and how they become the parts of a clip.

use llamatron_math::Rational;

use crate::generators::parts::{lasting, ClipEvent};
use crate::sound::{NoteSound, Playable};

#[derive(Clone, Debug)]
pub(super) struct HitNotes {
    pub(super) start: Rational,
    pub(super) length: Rational,
    pub(super) notes: Vec<NoteSound>,
}

/// Adds what is left of a hit inside a span.
pub(super) fn push_hit(
    hits: &mut Vec<HitNotes>,
    hit: HitNotes,
    (start, end): (Rational, Rational),
) {
    let hit_end = (hit.start + hit.length).min(end);
    let begins = hit.start.max(start);
    if begins >= hit_end || hit.notes.is_empty() {
        return;
    }
    hits.push(HitNotes { start: begins, length: hit_end - begins, notes: hit.notes });
}

pub(super) fn stop_hits_at(hits: &mut Vec<HitNotes>, time: Rational) {
    hits.retain(|hit| hit.start < time);
    for hit in hits.iter_mut() {
        hit.length = hit.length.min(time - hit.start);
    }
}

/// The parts that fill a span with hits, each heard until the next one at most, and rests before the first and in a
/// span with none.
pub(super) fn parts_of_hits(
    hits: &[HitNotes],
    (start, end): (Rational, Rational),
) -> Vec<ClipEvent> {
    let mut ordered: Vec<&HitNotes> = hits.iter().collect();
    ordered.sort_by_key(|hit| hit.start);
    let mut parts = Vec::new();
    let mut now = start;
    for (index, hit) in ordered.iter().enumerate() {
        let next = ordered.get(index + 1).map_or(end, |after| after.start);
        if next <= hit.start {
            continue;
        }
        if hit.start > now {
            parts.push(ClipEvent::rest(now, hit.start - now));
        }
        let heard = hit.length.min(next - hit.start);
        parts.push(ClipEvent::struck(hit.start, next - hit.start, sound_of(&hit.notes, heard)));
        now = next;
    }
    if now < end {
        parts.push(ClipEvent::rest(now, end - now));
    }
    parts
}

fn sound_of(notes: &[NoteSound], heard: Rational) -> Playable {
    let sound = match notes {
        [note] => Playable::Note(*note),
        _ => Playable::chord(notes.to_vec()),
    };
    lasting(&sound, heard)
}
