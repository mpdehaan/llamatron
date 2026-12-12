// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every way of writing a chorus shares: where its lines start, the chord tones under a note, notes moved along
//! the chorus or the scale, strong notes settled on their chords, and a line's ending made open, half or closed.

use llamatron_core::editing::word::ClosedSet;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::{degree_of, eighths, step_of, TuneNote};
use llamatron_strings::labels;

use crate::main_idea::shape::nearest_tone;
use crate::subgenre::TICKS_IN_A_BAR;

/// The bars of a line, the lines of a chorus, and a line's ticks.
pub(crate) const LINE_BARS: usize = 2;
pub const LINES: usize = 4;
pub const LINE_TICKS: usize = LINE_BARS * TICKS_IN_A_BAR;
/// The octave the tune's home note sits in: the singer's middle.
pub(crate) const TUNE_OCTAVE: i64 = 4;
/// The ticks of the half bar whose start is a strong beat.
pub const STRONG_BEAT_TICKS: usize = eighths(4);
/// The degrees a closed line ends on, those a half-closed one may (at rest, not home), and those an open one may.
const CLOSED: [i64; 1] = [1];
const HALF: [i64; 2] = [3, 5];
const OPEN: [i64; 2] = [2, 5];
/// How far either way a line's end looks for its degree, in scale steps.
const ENDING_REACH: i64 = 3;

/// The tones in the key of the chord under a time, in ticks from the chorus's start.
pub(crate) fn tones_at(chords: &[Numeral], tick: usize) -> Vec<i64> {
    chords
        .get(tick / TICKS_IN_A_BAR)
        .or(chords.last())
        .map(|chord| chord.tones_in_key())
        .unwrap_or_default()
}

/// The chords under a line, a bar each, from a chorus's chords.
pub(crate) fn line_chords(chords: &[Numeral], place: usize) -> &[Numeral] {
    let first = (place * LINE_BARS).min(chords.len());
    &chords[first..(first + LINE_BARS).min(chords.len())]
}

/// The step of a degree in the tune's octave.
pub(crate) fn home_step(degree: i64) -> i64 {
    step_of(degree, TUNE_OCTAVE)
}

/// Whether a time, in ticks, falls on beat 1 or 3.
pub(crate) fn is_strong(tick: usize) -> bool {
    tick.is_multiple_of(STRONG_BEAT_TICKS)
}

/// Notes moved later by some ticks and up or down by some scale steps.
pub(crate) fn moved(notes: &[TuneNote], eighths: usize, steps: i64) -> Vec<TuneNote> {
    notes
        .iter()
        .map(|note| TuneNote {
            start: note.start + eighths,
            length: note.length,
            step: note.step + steps,
        })
        .collect()
}

/// The notes on beats 1 and 3 moved to the nearest tone of the chord under them.
pub(crate) fn settle_strong(notes: &mut [TuneNote], chords: &[Numeral]) {
    for note in notes.iter_mut().filter(|note| is_strong(note.start)) {
        note.step = nearest_tone(note.step, &tones_at(chords, note.start));
    }
}

/// How a line ends: on the home note, closed, or on a second or a fifth, asking to go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// On degree 2 or 5: a question that must go on.
    Open,
    /// On degree 3 or 5: at rest, but not home.
    Half,
    /// On the home note: the end, on a chorus's last line only.
    Closed,
}

/// The endings of a chorus's lines as a period has them: open, half, open, closed, the first close weaker than the
/// last (Caplin, *Classical Form*), so that the chorus does not end at its fourth bar.
pub(crate) const PERIOD_ENDINGS: [Ending; LINES] =
    [Ending::Open, Ending::Half, Ending::Open, Ending::Closed];

/// Each ending, by the name a person sees on the wizard's Composition tab.
impl ClosedSet for Ending {
    const ALL: &'static [Ending] = &[Ending::Open, Ending::Half, Ending::Closed];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_ENDING_OPEN,
        labels::MSG_WIZARD_ENDING_HALF,
        labels::MSG_WIZARD_ENDING_CLOSED,
    ];
}

impl Ending {
    /// The degrees a line with this ending may end on.
    pub fn degrees(self) -> &'static [i64] {
        match self {
            Ending::Open => &OPEN,
            Ending::Half => &HALF,
            Ending::Closed => &CLOSED,
        }
    }
}

/// A line's last note moved to the nearest note of its ending.
pub(crate) fn end(notes: &mut [TuneNote], ending: Ending) {
    end_on(notes, ending.degrees());
}

/// A line's last note moved to the nearest home note, so that the line closes.
pub(crate) fn close(notes: &mut [TuneNote]) {
    end_on(notes, &CLOSED);
}

/// A line's last note moved to the nearest second or fifth, so that the line asks to go on.
pub(crate) fn open(notes: &mut [TuneNote]) {
    end_on(notes, &OPEN);
}

fn end_on(notes: &mut [TuneNote], degrees: &[i64]) {
    let Some(last) = notes.last_mut() else {
        return;
    };
    last.step = (last.step - ENDING_REACH..=last.step + ENDING_REACH)
        .filter(|step| degrees.contains(&degree_of(*step)))
        .min_by_key(|step| ((step - last.step).abs(), *step))
        .unwrap_or(last.step);
}

/// Four lines laid end to end, each fitted inside its line and moved to its place in the chorus.
pub(crate) fn chorus_of(lines: &[Vec<TuneNote>; LINES]) -> Vec<TuneNote> {
    lines
        .iter()
        .enumerate()
        .flat_map(|(place, line)| moved(&fitted(line), place * LINE_TICKS, 0))
        .collect()
}

/// A line's notes in order, each ending by the next one's start and the last by the line's end, those starting
/// past the line's end left out.
fn fitted(line: &[TuneNote]) -> Vec<TuneNote> {
    let mut notes: Vec<TuneNote> =
        line.iter().filter(|note| note.start < LINE_TICKS).copied().collect();
    notes.sort_by_key(|note| note.start);
    notes.dedup_by_key(|note| note.start);
    let ends: Vec<usize> =
        notes.iter().skip(1).map(|note| note.start).chain([LINE_TICKS]).collect();
    for (note, end) in notes.iter_mut().zip(ends) {
        note.length = note.length.min(end - note.start).max(1);
    }
    notes
}
