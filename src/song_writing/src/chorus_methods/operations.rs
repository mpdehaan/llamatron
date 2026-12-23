// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The operations that make a line of a chorus from its hook (Schoenberg, *Fundamentals of Musical Composition*;
//! Caplin, *Classical Form*; Perricone, *Melody in Songwriting*). The head's rhythm is kept in every one that does not
//! say otherwise, since rhythm is what a listener recognizes first, and no single note is moved onto a chord tone:
//! a line meets a new chord by moving whole, or by staying put where its notes are all pentatonic.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::{degree_of, TuneNote};
use llamatron_strings::labels;

use crate::chorus_methods::lines::{tones_at, LINE_TICKS, STRONG_BEAT_TICKS};
use crate::chorus_methods::writer::{rhythm_of, NewLineInputs, Writer};
use crate::subgenre::TICKS_IN_A_BAR;

/// The major pentatonic's degrees, which sit over any of the key's chords without a clash.
const PENTATONIC: [i64; 5] = [1, 2, 3, 5, 6];
/// How far a transposition may move the line, in scale steps, nearest first; and one that must climb.
const TRANSPOSED_MOVES: [i64; 5] = [0, 1, -1, 2, -2];
const TRANSPOSED_UP_MOVES: [i64; 3] = [1, 2, 3];
/// How much higher each statement of the cut-short head climbs, in scale steps.
const CLIMB: i64 = 1;
/// The scale steps of an octave.
const OCTAVE_STEPS: i64 = 7;
/// How far above the line's highest note a higher peak looks for a tone of its chord, in scale steps.
const LIFT_REACH: i64 = 4;

/// A way of making a line from the hook.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineOperation {
    /// Nothing changes.
    Repeated,
    /// The whole line moved by scale steps to sit on its chords; rhythm and shape exact.
    Transposed,
    /// The whole line moved up by the fewest scale steps that sit it on its chords.
    TransposedUp,
    /// Nothing changes while the chords change under it, where every note is pentatonic; the line transposed otherwise.
    SameNotes,
    /// Every note new, the rhythm exact.
    SameRhythmNewNotes,
    /// The first bar kept, the second bar new.
    NewSecondBar,
    /// The line's highest note raised to the next tone of its chord up.
    HigherPeak,
    /// The first half bar said again and again, each time a step higher.
    ShortenedAndRising,
    /// The last note held to the line's end.
    LongerLastNote,
    /// The whole line an octave up.
    OctaveHigher,
}

/// Each operation, by the name a person sees on the wizard's Composition tab.
impl ClosedSet for LineOperation {
    const ALL: &'static [LineOperation] = &[
        LineOperation::Repeated,
        LineOperation::Transposed,
        LineOperation::TransposedUp,
        LineOperation::SameNotes,
        LineOperation::SameRhythmNewNotes,
        LineOperation::NewSecondBar,
        LineOperation::HigherPeak,
        LineOperation::ShortenedAndRising,
        LineOperation::LongerLastNote,
        LineOperation::OctaveHigher,
    ];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_OPERATION_REPEATED,
        labels::MSG_WIZARD_OPERATION_TRANSPOSED,
        labels::MSG_WIZARD_OPERATION_TRANSPOSED_UP,
        labels::MSG_WIZARD_OPERATION_SAME_NOTES,
        labels::MSG_WIZARD_OPERATION_NEW_NOTES,
        labels::MSG_WIZARD_OPERATION_NEW_SECOND_BAR,
        labels::MSG_WIZARD_OPERATION_HIGHER_PEAK,
        labels::MSG_WIZARD_OPERATION_SHORTENED,
        labels::MSG_WIZARD_OPERATION_LONGER_LAST_NOTE,
        labels::MSG_WIZARD_OPERATION_OCTAVE_HIGHER,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// What an operation works on: the hook, the line's chords, and the writer for the operations that need new notes.
pub(crate) struct OperationInputs<'a> {
    pub(crate) hook: &'a [TuneNote],
    pub(crate) chords: &'a [Numeral],
    pub(crate) writer: &'a dyn Writer,
}

impl LineOperation {
    /// The line this operation makes from the hook.
    pub(crate) fn line(
        self,
        source: &OperationInputs<'_>,
        generator: &mut MersenneTwister,
    ) -> Vec<TuneNote> {
        match self {
            LineOperation::Repeated => source.hook.to_vec(),
            LineOperation::Transposed => transposed(source, &TRANSPOSED_MOVES),
            LineOperation::TransposedUp => transposed(source, &TRANSPOSED_UP_MOVES),
            LineOperation::SameNotes if is_pentatonic(source.hook) => source.hook.to_vec(),
            LineOperation::SameNotes => transposed(source, &TRANSPOSED_MOVES),
            LineOperation::SameRhythmNewNotes => renoted(source, generator),
            LineOperation::NewSecondBar => with_new_second_bar(source, generator),
            LineOperation::HigherPeak => with_higher_peak(source),
            LineOperation::ShortenedAndRising => shortened_and_rising(source.hook),
            LineOperation::LongerLastNote => with_longer_last_note(source.hook),
            LineOperation::OctaveHigher => moved_by(source.hook, OCTAVE_STEPS),
        }
    }
}

fn is_pentatonic(notes: &[TuneNote]) -> bool {
    notes.iter().all(|note| PENTATONIC.contains(&degree_of(note.step)))
}

fn moved_by(notes: &[TuneNote], steps: i64) -> Vec<TuneNote> {
    notes.iter().map(|note| TuneNote { step: note.step + steps, ..*note }).collect()
}

/// The hook moved, among some moves taken nearest first, by the one that puts the most of its strong-beat notes on its
/// chords' tones.
fn transposed(source: &OperationInputs<'_>, moves: &[i64]) -> Vec<TuneNote> {
    let mut best = source.hook.to_vec();
    let mut best_fit = None;
    for steps in moves.iter().copied() {
        let moved = moved_by(source.hook, steps);
        let fit = strong_tones(&moved, source.chords);
        if best_fit.is_none_or(|best_fit| fit > best_fit) {
            best_fit = Some(fit);
            best = moved;
        }
    }
    best
}

/// How many notes on beats 1 and 3 are tones of the chord under them.
fn strong_tones(notes: &[TuneNote], chords: &[Numeral]) -> usize {
    notes
        .iter()
        .filter(|note| note.start.is_multiple_of(STRONG_BEAT_TICKS))
        .filter(|note| tones_at(chords, note.start).contains(&degree_of(note.step)))
        .count()
}

fn renoted(source: &OperationInputs<'_>, generator: &mut MersenneTwister) -> Vec<TuneNote> {
    let rhythm = rhythm_of(source.hook);
    let from = source.hook.first().map_or(0, |note| note.step);
    let line = NewLineInputs { rhythm: &rhythm, from, chords: source.chords };
    source.writer.notes_on(&line, generator)
}

/// The hook's first bar, then new notes on the hook's second-bar rhythm, starting near the first bar's last note.
fn with_new_second_bar(
    source: &OperationInputs<'_>,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let (head, tail): (Vec<TuneNote>, Vec<TuneNote>) =
        source.hook.iter().partition(|note| note.start < TICKS_IN_A_BAR);
    let from = head.last().map_or(0, |note| note.step);
    let rhythm = rhythm_of(&tail);
    let line = NewLineInputs { rhythm: &rhythm, from, chords: source.chords };
    let mut notes = head;
    notes.extend(source.writer.notes_on(&line, generator));
    notes
}

fn with_higher_peak(source: &OperationInputs<'_>) -> Vec<TuneNote> {
    let mut notes = source.hook.to_vec();
    let Some(peak) = notes.iter_mut().max_by_key(|note| note.step) else {
        return notes;
    };
    let tones = tones_at(source.chords, peak.start);
    let higher =
        (peak.step + 1..=peak.step + LIFT_REACH).find(|step| tones.contains(&degree_of(*step)));
    peak.step = higher.unwrap_or(peak.step);
    notes
}

/// The hook's first half bar said at each half bar of the line, each a step higher, its last note held to the end.
fn shortened_and_rising(hook: &[TuneNote]) -> Vec<TuneNote> {
    let unit: Vec<TuneNote> =
        hook.iter().filter(|note| note.start < STRONG_BEAT_TICKS).copied().collect();
    let statements = LINE_TICKS / STRONG_BEAT_TICKS;
    let mut notes = Vec::new();
    for statement in 0..statements {
        let climb = CLIMB * statement as i64;
        notes.extend(unit.iter().map(|note| TuneNote {
            start: note.start + statement * STRONG_BEAT_TICKS,
            step: note.step + climb,
            ..*note
        }));
    }
    with_longer_last_note(&notes)
}

fn with_longer_last_note(notes: &[TuneNote]) -> Vec<TuneNote> {
    let mut held = notes.to_vec();
    if let Some(last) = held.last_mut() {
        last.length = LINE_TICKS.saturating_sub(last.start).max(last.length);
    }
    held
}
