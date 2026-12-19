// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lines of Words a clip says, one for each pass of a pattern (SYN-37.16): each pass says the next line of its
//! pattern's Words, spread over the pass, the lines starting over when they run out and their count going on from pass
//! to pass and through the scene's repeats since it was launched; each line said as a note of its own at the pitch the
//! clip's notes have steered to by then, which only a speech synth hears; the notes themselves only steer its pitch.

use std::collections::HashMap;

use llamatron_math::Rational;
use llamatron_midi::{MAX_VELOCITY, MIDDLE_C};
use llamatron_synthesis::synth::oscillators::speech::SaidLine;

use crate::pattern_plays::PatternPlay;
use crate::timing::NoteEvent;

/// A pattern's lines among every line a sound holds (`Setlist::words_lines`): where the first stands, and how many
/// there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WordsLines {
    pub(crate) first: usize,
    pub(crate) count: usize,
}

/// A line of Words a clip says from the start of a pass: where the pass starts in the clip, and the line with the
/// pass's length, cut where the clip ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineCue {
    pub start: Rational,
    pub said: SaidLine,
}

/// How many times each pattern played, by its name: the passes said before a clip, which its count of lines goes on
/// from.
pub(crate) type PassCounts = HashMap<String, usize>;

/// The line each pass of a pattern with Words says in a clip, in time order: the next of the pattern's Words after the
/// passes counted before the clip and those of the clip before it, spread over the pass; a pass at or past the clip's
/// end says nothing, and a line past the largest a cue holds is left out rather than said as another.
pub(crate) fn line_cues(
    plays: &[PatternPlay],
    end: Rational,
    words_of: impl Fn(&str) -> WordsLines,
    before: &PassCounts,
) -> Vec<LineCue> {
    let mut passes = before.clone();
    let mut cues = Vec::new();
    for play in plays.iter().filter(|play| play.place.start < end) {
        let words = words_of(&play.name);
        if words.count == 0 {
            continue;
        }
        let so_far = passes.entry(play.name.clone()).or_default();
        let line = u16::try_from(words.first + *so_far % words.count).ok();
        *so_far += 1;
        let (start, length) = (play.place.start, play.place.end.min(end) - play.place.start);
        cues.extend(line.map(|line| LineCue { start, said: SaidLine { line, length } }));
    }
    cues
}

/// How many times each pattern played in a clip, by its name, added to counts before it.
pub(crate) fn count_passes(counts: &mut PassCounts, plays: &[PatternPlay]) {
    for play in plays {
        *counts.entry(play.name.clone()).or_default() += 1;
    }
}

/// Each line a clip says as a note: from its pass's start for its pass, at the pitch and velocity of the clip's last
/// note started by then, else its first note, else middle C at full velocity.
pub fn line_notes(cues: &[LineCue], notes: &[NoteEvent]) -> Vec<NoteEvent> {
    cues.iter()
        .map(|cue| {
            let steering = notes
                .iter()
                .filter(|note| note.start <= cue.start)
                .max_by_key(|note| note.start)
                .or_else(|| notes.iter().min_by_key(|note| note.start));
            NoteEvent {
                start: cue.start,
                end: cue.start + cue.said.length,
                midi_number: steering.map_or(MIDDLE_C, |note| note.midi_number),
                velocity: steering.map_or(MAX_VELOCITY, |note| note.velocity),
                words_line: Some(cue.said),
            }
        })
        .collect()
}
