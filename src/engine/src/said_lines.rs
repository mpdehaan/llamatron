// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lines of Words a clip says, one from each of its bar lines (SYN-37.15): each bar line starts the next line of
//! the Words of the pattern playing there, the lines looping and their count going on as the pattern plays again, and
//! each line said as a note of its own at the pitch the clip's notes have steered to by then, which only a speech synth
//! hears; the notes themselves only steer its pitch.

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

/// A line of Words a clip says from a bar line: where the bar starts in the clip, and the line with its bar's length,
/// cut where the clip ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineCue {
    pub start: Rational,
    pub said: SaidLine,
}

/// The line each bar line of a clip says, from its start to its end: the next of the Words of the pattern playing at the
/// bar line, the count of each pattern's lines going on from one of its plays to the next; a bar line where no pattern
/// with Words plays says nothing, and a line past the largest a cue holds is left out rather than said as another.
pub(crate) fn line_cues(
    plays: &[PatternPlay],
    bar: Rational,
    end: Rational,
    words_of: impl Fn(&str) -> WordsLines,
) -> Vec<LineCue> {
    let mut cues = Vec::new();
    if bar <= Rational::ZERO {
        return cues;
    }
    let mut said_so_far: HashMap<&str, usize> = HashMap::new();
    let mut start = Rational::ZERO;
    while start < end {
        let playing = plays.iter().find(|play| play.place.start <= start && start < play.place.end);
        if let Some(play) = playing {
            let words = words_of(&play.name);
            if words.count > 0 {
                let so_far = said_so_far.entry(play.name.as_str()).or_default();
                let line = u16::try_from(words.first + *so_far % words.count).ok();
                *so_far += 1;
                let length = bar.min(end - start);
                cues.extend(line.map(|line| LineCue { start, said: SaidLine { line, length } }));
            }
        }
        start = start + bar;
    }
    cues
}

/// Each line a clip says as a note: from its bar line for its bar, at the pitch and velocity of the clip's last note
/// started by then, else its first note, else middle C at full velocity.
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
