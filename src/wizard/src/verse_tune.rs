// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's verse tune, written after its chorus and against it (WIZ-59.47; Temperley, "The Melodic-Harmonic
//! 'Divorce' in Rock", loose verse and tight chorus; Nobile, *Form as Harmony in Rock Music*): by the chorus's writer,
//! to a verse plan drawn from the subgenre's, eight bars of four lines. It is lower than the chorus (its highest note
//! at least two scale steps under the chorus's), busier (its line's rhythm the hook's with its longer notes split, so
//! that it has more notes a bar), it starts differently (after the downbeat where the hook starts on it), it never
//! closes, and it borrows from the hook only the one thread its style allows. Its last line hands off to the chorus:
//! it ends a step from the chorus's first strong note, under it where it can, or on degree 5 beneath it, and never
//! home; where a pre-chorus comes between, the
//! pre-chorus takes the hand-off and the verse ends half.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::{Numeral, DEGREES_IN_A_SCALE};
use llamatron_music_theory::tune::{degree_of, eighths, TuneNote, TICKS_IN_AN_EIGHTH};

use crate::chorus_methods::lines::{end, moved, Ending, LINES, LINE_TICKS, STRONG_BEAT_TICKS};
use crate::chorus_methods::plans::{written_chorus, ChorusRequest, LinePlan};
use crate::chorus_methods::writer::{rhythm_of, NewNotes, Rhythm, Writer};
use crate::chorus_tune::{Arrival, ChorusTune};
use crate::subgenre::TICKS_IN_A_BAR;

/// How far under the chorus's highest note the verse's highest stays, in scale steps: a third.
const UNDER_THE_CHORUS: i64 = 2;
/// How much busier the verse is than the chorus, in notes a bar, at the least.
const BUSIER_BY: f64 = 1.3;
/// The shortest note the verse's rhythm splits in two: a quarter.
const SPLITTABLE: usize = eighths(2);
/// How many times the rhythm's longer notes may be split to make it busy enough.
const MOST_SPLITS: usize = 3;
/// The degree a verse hands off on where a step from the chorus's first strong note will not do, and the home note it
/// never ends on.
const HAND_OFF_DEGREE: i64 = 5;
const HOME_DEGREE: i64 = 1;
/// A thinner figure keeps every other note.
const EVERY_OTHER: usize = 2;

/// The thread a verse borrows from its song's hook: one at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thread {
    /// Nothing but the frame: contrast alone carries the song.
    Nothing,
    /// The hook's first bar's rhythm, once, in the verse's last line, on lower notes.
    RhythmEcho,
    /// The hook's contour turned over: where the hook rises, the verse's line falls.
    OppositeShape,
    /// The hook's figure on fewer notes and lower: songs whose verse and chorus share their chords.
    SameFigureThinner,
}

/// What the verse tune is written from: the chorus's writer, the verse's chords for eight bars, its plan, its thread,
/// and how the chorus is reached.
pub struct VerseFrame<'a> {
    pub writer: &'a dyn Writer,
    pub chords: &'a [Numeral],
    pub plan: LinePlan,
    pub thread: Thread,
    pub arrival: Arrival,
}

/// The song's verse tune: its plan and its eight bars of notes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerseTune {
    pub plan: LinePlan,
    pub notes: Vec<TuneNote>,
}

/// The verse tune, written against the song's chorus tune.
pub fn written_verse_tune(
    frame: &VerseFrame<'_>,
    chorus: &ChorusTune,
    generator: &mut MersenneTwister,
) -> VerseTune {
    let ceiling = peak_of(&chorus.notes).min(peak_of(&chorus.hook)) - UNDER_THE_CHORUS;
    let writer = VerseWriter {
        inner: frame.writer,
        rhythm: verse_rhythm(&chorus.hook, chorus.notes.len()),
        ceiling,
        thread: frame.thread,
        hook: &chorus.hook,
    };
    let request = ChorusRequest {
        chords: frame.chords,
        writer: &writer,
        plan: frame.plan,
    };
    let mut notes = written_chorus(&request, generator);
    let handing = HandOff {
        chorus,
        arrival: frame.arrival,
        ceiling,
    };
    handing.applied(&mut notes);
    VerseTune {
        plan: frame.plan,
        notes,
    }
}

fn peak_of(notes: &[TuneNote]) -> i64 {
    notes.iter().map(|note| note.step).max().unwrap_or(0)
}

/// The verse line's rhythm: the hook's, its longer notes split until the verse has enough more notes a bar than the
/// chorus, its first note moved after the downbeat where the hook starts on it.
fn verse_rhythm(hook: &[TuneNote], chorus_notes: usize) -> Rhythm {
    let wanted = (chorus_notes as f64 / LINES as f64 * BUSIER_BY).ceil() as usize;
    let mut rhythm = rhythm_of(hook);
    for _ in 0..MOST_SPLITS {
        if rhythm.len() >= wanted {
            break;
        }
        rhythm = split_long(&rhythm);
    }
    if rhythm.first().is_some_and(|(start, _)| *start == 0) {
        rhythm[0] = (
            TICKS_IN_AN_EIGHTH,
            rhythm[0].1.saturating_sub(TICKS_IN_AN_EIGHTH).max(1),
        );
    }
    rhythm
}

/// A rhythm with each note of a quarter or longer split in two on the eighth grid: the first part the most whole eighths
/// up to half the note, so that a dotted quarter becomes an eighth and a quarter.
fn split_long(rhythm: &[(usize, usize)]) -> Rhythm {
    let mut split = Vec::new();
    for (start, length) in rhythm {
        if *length < SPLITTABLE {
            split.push((*start, *length));
            continue;
        }
        let first = (length / 2 / TICKS_IN_AN_EIGHTH).max(1) * TICKS_IN_AN_EIGHTH;
        split.push((*start, first));
        split.push((start + first, length - first));
    }
    split
}

/// How the verse hands off to its chorus: the chorus, how it is reached, and the verse's ceiling.
struct HandOff<'a> {
    chorus: &'a ChorusTune,
    arrival: Arrival,
    ceiling: i64,
}

impl HandOff<'_> {
    /// The verse's last line handing off: after the verse, its last note a step under the chorus's first strong note,
    /// rising into it, or degree 5 beneath that note where the step would rise over the verse's ceiling; after a
    /// pre-chorus, ending half.
    fn applied(&self, notes: &mut [TuneNote]) {
        if self.arrival == Arrival::AfterPreChorus {
            ended_half(notes);
            return;
        }
        let target = self
            .chorus
            .notes
            .iter()
            .find(|note| note.start.is_multiple_of(STRONG_BEAT_TICKS))
            .map(|note| note.step);
        if let (Some(target), Some(last)) = (target, notes.last_mut()) {
            last.step = self.handing_step(target);
        }
    }

    /// The step the verse hands off on: a step under the chorus's first strong note, else a step over it, else degree
    /// 5 beneath it, the first under the ceiling and not the home note, since a verse never closes.
    fn handing_step(&self, target: i64) -> i64 {
        let five_beneath = (target - DEGREES_IN_A_SCALE..target)
            .rev()
            .find(|step| degree_of(*step) == HAND_OFF_DEGREE);
        [Some(target - 1), Some(target + 1), five_beneath]
            .into_iter()
            .flatten()
            .find(|step| *step <= self.ceiling && degree_of(*step) != HOME_DEGREE)
            .unwrap_or(self.ceiling)
    }
}

/// A verse's last line ended half, leading into the pre-chorus.
fn ended_half(notes: &mut [TuneNote]) {
    let last_line = LINES - 1;
    let Some(from) = notes
        .iter()
        .position(|note| note.start / LINE_TICKS == last_line)
    else {
        return;
    };
    end(&mut notes[from..], Ending::Half);
}

/// The chorus's writer, writing a verse: each line on the verse's own busy rhythm, the answer with new notes from where
/// the line ends, lowered whole under the ceiling, the thread taken where the style allows one.
struct VerseWriter<'a> {
    inner: &'a dyn Writer,
    rhythm: Rhythm,
    ceiling: i64,
    thread: Thread,
    hook: &'a [TuneNote],
}

impl VerseWriter<'_> {
    /// Notes moved down whole until none is above the ceiling.
    fn lowered(&self, notes: Vec<TuneNote>) -> Vec<TuneNote> {
        let over = peak_of(&notes) - self.ceiling;
        if over <= 0 {
            return notes;
        }
        notes
            .into_iter()
            .map(|note| TuneNote {
                step: note.step - over,
                ..note
            })
            .collect()
    }

    /// The verse's opening line as its thread shapes it.
    fn threaded(&self, line: Vec<TuneNote>) -> Vec<TuneNote> {
        match self.thread {
            Thread::Nothing | Thread::RhythmEcho => line,
            Thread::OppositeShape => turned_over(&line, self.hook),
            Thread::SameFigureThinner => thinner(self.hook),
        }
    }
}

impl Writer for VerseWriter<'_> {
    fn hook(&self, chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
        let from = self.ceiling - UNDER_THE_CHORUS;
        let line = NewNotes {
            rhythm: &self.rhythm,
            from,
            chords,
        };
        let written = self.inner.notes_on(&line, generator);
        self.lowered(self.threaded(written))
    }

    fn answer(
        &self,
        hook: &[TuneNote],
        chords: &[Numeral],
        generator: &mut MersenneTwister,
    ) -> Vec<TuneNote> {
        let from = hook.last().map_or(self.ceiling, |note| note.step);
        let line = NewNotes {
            rhythm: &self.rhythm,
            from,
            chords,
        };
        let answer = self.inner.notes_on(&line, generator);
        let answer = if self.thread == Thread::RhythmEcho {
            echoed(&answer, self.hook)
        } else {
            answer
        };
        self.lowered(answer)
    }

    fn notes_on(&self, line: &NewNotes<'_>, generator: &mut MersenneTwister) -> Vec<TuneNote> {
        self.lowered(self.inner.notes_on(line, generator))
    }
}

/// A line whose moves go the other way from the hook's: where the hook goes up from its first note to its last, the
/// line comes down by the same moves, and the other way about.
fn turned_over(line: &[TuneNote], hook: &[TuneNote]) -> Vec<TuneNote> {
    let rises = match (hook.first(), hook.last()) {
        (Some(first), Some(last)) => last.step > first.step,
        _ => return line.to_vec(),
    };
    let Some(first) = line.first().map(|note| note.step) else {
        return line.to_vec();
    };
    let line_rises = line.last().is_some_and(|last| last.step > first);
    if rises != line_rises {
        return line.to_vec();
    }
    line.iter()
        .map(|note| TuneNote {
            step: 2 * first - note.step,
            ..*note
        })
        .collect()
}

/// The hook's first bar on fewer notes, every other one, a third lower.
fn thinner(hook: &[TuneNote]) -> Vec<TuneNote> {
    let first_bar: Vec<TuneNote> = hook
        .iter()
        .filter(|note| note.start < TICKS_IN_A_BAR)
        .copied()
        .collect();
    let mut kept: Vec<TuneNote> = first_bar.iter().step_by(EVERY_OTHER).copied().collect();
    for (place, note) in kept.iter_mut().enumerate() {
        let next = first_bar
            .iter()
            .step_by(EVERY_OTHER)
            .nth(place + 1)
            .map_or(LINE_TICKS, |each| each.start);
        note.length = next - note.start;
        note.step -= UNDER_THE_CHORUS;
    }
    kept
}

/// An answer whose second bar takes the hook's first bar's rhythm, once, on the answer's own notes.
fn echoed(answer: &[TuneNote], hook: &[TuneNote]) -> Vec<TuneNote> {
    let head: Vec<TuneNote> = answer
        .iter()
        .filter(|note| note.start < TICKS_IN_A_BAR)
        .copied()
        .collect();
    let steps: Vec<i64> = answer.iter().map(|note| note.step).collect();
    let echo = hook
        .iter()
        .filter(|note| note.start < TICKS_IN_A_BAR)
        .enumerate()
        .map(|(place, note)| TuneNote {
            start: note.start + TICKS_IN_A_BAR,
            length: note.length,
            step: steps.get(place).copied().unwrap_or(note.step) - UNDER_THE_CHORUS,
        });
    head.into_iter().chain(echo).collect()
}

impl VerseTune {
    /// The verse laid over a verse section of some bars: eight as written, sixteen as the eight twice, four as its
    /// first two lines; None where the length is not one the verse is laid over.
    pub fn over_bars(&self, bars: usize) -> Option<Vec<TuneNote>> {
        let verse_bars = LINES * LINE_TICKS / TICKS_IN_A_BAR;
        let half = verse_bars / 2;
        if bars == half {
            let first_half = self
                .notes
                .iter()
                .filter(|note| note.start < half * TICKS_IN_A_BAR)
                .copied()
                .collect();
            return Some(first_half);
        }
        if !bars.is_multiple_of(verse_bars) {
            return None;
        }
        let statements = bars / verse_bars;
        Some(
            (0..statements)
                .flat_map(|time| moved(&self.notes, time * verse_bars * TICKS_IN_A_BAR, 0))
                .collect(),
        )
    }
}
