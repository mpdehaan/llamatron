// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Ties and sequences: a pass cut short, a tied step keeping what sounds before it, the sounds of a pass laid in
//! a row, and the rests between them.

use llamatron_math::Rational;

use crate::error::Rendered;
use crate::keyswitch::SwitchedSlots;
use crate::pattern_player::Pass;
use crate::sound::Sound;

/// What a pass played before a step's statement cut it at an end: a note still sounding cut there, and the CC messages
/// and keyswitches before it; nothing at all where it was cut at its start. Done says whether the statement ended the
/// clip rather than only starting the pattern over.
pub(super) fn cut_short(played: Pass, end: Rational, done: bool) -> Rendered<Pass> {
    if end <= Rational::ZERO {
        return Ok(Pass {
            sounds: Vec::new(),
            tied_from_before: Rational::ZERO,
            length: Rational::ZERO,
            done,
            controls: Vec::new(),
            keyswitches: Vec::new(),
        });
    }
    let cut = crate::clip::Clip::of(played.sounds, None).section(Rational::ZERO, end)?;
    Ok(Pass {
        sounds: cut.sounds,
        tied_from_before: played.tied_from_before.min(end),
        length: end,
        done,
        controls: played
            .controls
            .into_iter()
            .filter(|control| control.time < end)
            .collect(),
        keyswitches: played
            .keyswitches
            .into_iter()
            .filter(|slots| slots.start < end)
            .map(|slots| SwitchedSlots {
                end: slots.end.min(end),
                ..slots
            })
            .collect(),
    })
}

fn total_length(pieces: &[Sound]) -> Rational {
    pieces
        .iter()
        .fold(Rational::ZERO, |total, piece| total + piece.place())
}

/// What a step sounds, lasting exactly until end, for a tie on the step that ends there: the last piece lengthened, or
/// where the gate reached past the tie, the pieces sharing the tied span equally, so that a ratchet keeps its count.
pub(super) fn tied(sounding: &(Rational, Vec<Sound>), end: Rational) -> (Rational, Vec<Sound>) {
    let (start, pieces) = sounding;
    let extra = end - (*start + total_length(pieces));
    let last = &pieces[pieces.len() - 1];
    if extra == Rational::ZERO || last.is_rest() {
        return sounding.clone();
    }
    if extra > Rational::ZERO {
        let mut lengthened = pieces[..pieces.len() - 1].to_vec();
        lengthened.push(last.lasting(Some(last.place() + extra)));
        return (*start, lengthened);
    }
    let span = (end - *start) / Rational::whole(pieces.len() as i128);
    (
        *start,
        pieces
            .iter()
            .map(|piece| piece.lasting(Some(span)))
            .collect(),
    )
}

/// The notes of a pass as a clip's sequence of sounds: a note whose gate reaches exactly to the next is an ordinary position,
/// a shorter one is followed by rests a step each, and a longer one is held so that the next starts while it sounds.
pub(super) fn in_sequence(
    sounding: &[(Rational, Vec<Sound>)],
    length: Rational,
    step_length: Rational,
) -> Vec<Sound> {
    let mut positions = Vec::new();
    let mut now = Rational::ZERO;
    for (place, (start, played)) in sounding.iter().enumerate() {
        let following = sounding
            .get(place + 1)
            .map(|(start, _)| *start)
            .unwrap_or(length);
        if now < *start {
            positions.extend(rests(now, *start, step_length));
        }
        let gate = total_length(played);
        let gap = following - *start;
        if gap < gate {
            if played.len() == 1 && played[0].is_rest() {
                // Probability dropped the note, so there is nothing to hold over the next note: its steps are silent.
                positions.extend(rests(*start, following, step_length));
            } else if played.len() > 1 {
                positions.push(Sound::phrase(played.clone(), gap));
            } else {
                positions.push(Sound::held(played[0].clone(), gap));
            }
            now = following;
        } else {
            positions.extend(played.iter().cloned());
            now = *start + gate;
        }
    }
    if now < length {
        positions.extend(rests(now, length, step_length));
    }
    positions
}

/// The rests from a start to an end, one a step, the first ending at the next step.
fn rests(start: Rational, end: Rational, step_length: Rational) -> Vec<Sound> {
    let mut rests = Vec::new();
    let mut now = start;
    let mut step_end = step_length * Rational::whole((start / step_length).floor() + 1);
    while now < end {
        let piece_end = step_end.min(end);
        rests.push(Sound::Rest(piece_end - now));
        now = piece_end;
        step_end = step_end + step_length;
    }
    rests
}
