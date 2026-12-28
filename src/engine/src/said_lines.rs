// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pieces of Words a clip says: one line for each pass of a pattern, spread over the pass (SYN-37.16), or under
//! Speech's Note trigger one word at each of the pass's notes, said at its own speed (SYN-37.17). Each pass says its
//! pattern's next pieces, which start over when they run out, their count going on from pass to pass and through the
//! scene's repeats since it was launched; each piece is said as a note of its own (a word where the clip's timing
//! moves its note), at the pitch the clip's notes have steered to by then, which only a speech synth hears; the notes
//! themselves only steer its pitch.

use std::collections::HashMap;

use llamatron_math::Rational;
use llamatron_midi::{MAX_VELOCITY, MIDDLE_C};
use llamatron_synthesis::synth::note_details::NoteDetails;
use llamatron_synthesis::synth::oscillators::speech::{LineFit, SaidLine, SpeechCue};

use crate::clip::FinishedClip;
use crate::pattern_plays::PatternPlay;
use crate::timing::NoteEvent;

/// A pattern's pieces among every piece a sound holds (`Setlist::words_lines` as its cue makes them): where the first
/// stands, and how many there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WordsLines {
    pub(crate) first: usize,
    pub(crate) count: usize,
}

/// A piece of Words a clip says: where in the clip it starts, and the piece with the time it is given, to the end of
/// its pass, cut where the clip ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineCue {
    pub start: Rational,
    pub said: SaidLine,
}

/// How many pieces each pattern said, by its name: those said before a clip, which its count goes on from.
pub(crate) type PassCounts = HashMap<String, usize>;

/// What a clip's pieces follow from: what cues them; where the clip's notes start, in order, notes starting together
/// counted once, which only a cue of each note reads; and the pieces each pattern said before the clip.
pub(crate) struct Cueing {
    pub(crate) cue: SpeechCue,
    pub(crate) note_starts: Vec<Rational>,
    pub(crate) before: PassCounts,
}

impl Cueing {
    /// Where a pass from its start to its end starts its pieces: its line at its start, or a word at each note.
    fn starts(&self, start: Rational, end: Rational) -> Vec<Rational> {
        match self.cue {
            SpeechCue::EachPass => vec![start],
            SpeechCue::EachNote => {
                let within = |note: &&Rational| **note >= start && **note < end;
                self.note_starts.iter().filter(within).copied().collect()
            }
        }
    }
}

/// The pieces each pass of a pattern with Words says in a clip, in time order: the next of the pattern's pieces after
/// those said before the clip and in the clip before it; a pass at or past the clip's end says nothing, and a piece
/// past the largest a cue holds is left out rather than said as another.
pub(crate) fn line_cues(
    plays: &[PatternPlay],
    end: Rational,
    words_of: impl Fn(&str) -> WordsLines,
    cueing: &Cueing,
) -> Vec<LineCue> {
    let mut said = cueing.before.clone();
    let mut cues = Vec::new();
    for play in plays.iter().filter(|play| play.place.start < end) {
        let words = words_of(&play.name);
        if words.count == 0 {
            continue;
        }
        let so_far = said.entry(play.name.clone()).or_default();
        let pass_end = play.place.end.min(end);
        for start in cueing.starts(play.place.start, pass_end) {
            let line = u16::try_from(words.first + *so_far % words.count).ok();
            *so_far += 1;
            let (length, fit) = (pass_end - start, cueing.cue.fit());
            cues.extend(line.map(|line| LineCue { start, said: SaidLine { line, length, fit } }));
        }
    }
    cues
}

/// How many pieces each pattern said in a clip, by its name, added to counts before it: each cue counted for the pass
/// it starts in.
pub(crate) fn count_said(counts: &mut PassCounts, plays: &[PatternPlay], cues: &[LineCue]) {
    for cue in cues {
        let pass =
            plays.iter().find(|play| play.place.start <= cue.start && cue.start < play.place.end);
        if let Some(pass) = pass {
            *counts.entry(pass.name.clone()).or_default() += 1;
        }
    }
}

/// Each piece a clip says as a note, for the time it is given, at the pitch and velocity and with the marks of the clip's
/// last note started by then, else its first note, else middle C at full velocity: a word said at its own speed from
/// where the clip's timing moves its note, a line squeezed into its pass from the pass's start.
pub fn line_notes(clip: &FinishedClip, notes: &[NoteEvent]) -> Vec<NoteEvent> {
    clip.lines
        .iter()
        .map(|cue| {
            let start = match cue.said.fit {
                LineFit::Natural => clip.timing.onset_at(cue.start),
                LineFit::Squeezed => cue.start,
            };
            let steering = notes
                .iter()
                .filter(|note| note.start <= start)
                .max_by_key(|note| note.start)
                .or_else(|| notes.iter().min_by_key(|note| note.start));
            NoteEvent {
                start,
                end: start + cue.said.length,
                written: cue.start,
                midi_number: steering.map_or(MIDDLE_C, |note| note.midi_number),
                velocity: steering.map_or(MAX_VELOCITY, |note| note.velocity),
                details: NoteDetails {
                    words_line: Some(cue.said),
                    ..steering.map(|note| note.details).unwrap_or_default()
                },
            }
        })
        .collect()
}
