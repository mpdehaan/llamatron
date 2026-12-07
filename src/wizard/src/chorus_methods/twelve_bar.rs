// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The twelve-bar's tune (WIZ-59.53; Titon, *Early Downhome Blues*): three lines of four bars over the twelve-bar's
//! chords, in one of three forms. Sung lines: the line, about two bars of tune and two left for an answering
//! instrument; the same line staying put over the fourth chord; and an answering line that closes, the last two bars
//! the turnaround's. A riff chorus: a one-bar riff said through the first four bars, moved whole over the fourth
//! chord, then broken off into a closing line. A stop-time verse and refrain: four bars of short calls, one a bar,
//! over the band's hits, then an eight-bar refrain of the line, the line again, and the closing line.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::TuneNote;

use crate::chorus_methods::lines::{end, moved, Ending, LINE_BARS, LINE_TICKS, STRONG_BEAT_TICKS};
use crate::chorus_methods::operations::{LineSource, Operation};
use crate::chorus_methods::writer::Writer;
use crate::subgenre::TICKS_IN_A_BAR;

/// The bars of a twelve-bar chorus, and of each of its three lines.
pub const TWELVE_BARS: usize = 12;
const BARS_IN_A_LINE: usize = 4;
/// The lines of a twelve-bar, and the bar of each line where a sung line's answer starts: its third.
const LINES_OF_A_TWELVE_BAR: usize = TWELVE_BARS / BARS_IN_A_LINE;
const ANSWER_FROM_BAR: usize = 2;
/// The bars the riff, and a stop-time call, each take.
const RIFF_BARS: usize = 1;
/// How many times the riff is said in the first line, and the calls in the stop-time verse.
const STATEMENTS_IN_A_LINE: usize = BARS_IN_A_LINE / RIFF_BARS;

/// A form of the twelve-bar's tune.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TwelveBarForm {
    SungLines,
    RiffChorus,
    StopTimeRefrain,
}

/// What a twelve-bar's tune is written from: its writer, and its chords, a bar each, for twelve bars.
pub struct TwelveBarRequest<'a> {
    pub writer: &'a dyn Writer,
    pub chords: &'a [Numeral],
    pub form: TwelveBarForm,
}

/// A twelve-bar's tune, its hook (the line the song's main idea is), and the answering instrument's answers in the
/// room the tune leaves.
pub struct TwelveBarTune {
    pub notes: Vec<TuneNote>,
    pub hook: Vec<TuneNote>,
    pub answers: Vec<TuneNote>,
}

/// The twelve-bar's tune in its form.
pub fn twelve_bar_tune(
    request: &TwelveBarRequest<'_>,
    generator: &mut MersenneTwister,
) -> TwelveBarTune {
    let mut line = request.writer.hook(bars_from(request.chords, 0), generator);
    end(&mut line, Ending::Open);
    match request.form {
        TwelveBarForm::SungLines => sung_lines(request, &line, generator),
        TwelveBarForm::RiffChorus => riff_chorus(request, &line, generator),
        TwelveBarForm::StopTimeRefrain => stop_time(request, &line, generator),
    }
}

/// The chords of the bars from one on.
fn bars_from(chords: &[Numeral], bar: usize) -> &[Numeral] {
    chords.get(bar..).unwrap_or(&[])
}

/// The line, the line staying put over the fourth chord, and the closing line, each in its four bars.
fn sung_lines(
    request: &TwelveBarRequest<'_>,
    line: &[TuneNote],
    generator: &mut MersenneTwister,
) -> TwelveBarTune {
    let again = staying(request, line, BARS_IN_A_LINE, generator);
    let closing = closing_line(request, line, 2 * BARS_IN_A_LINE, generator);
    let mut notes = line.to_vec();
    notes.extend(moved(&again, BARS_IN_A_LINE * TICKS_IN_A_BAR, 0));
    notes.extend(moved(&closing, 2 * BARS_IN_A_LINE * TICKS_IN_A_BAR, 0));
    TwelveBarTune {
        notes,
        hook: line.to_vec(),
        answers: answers(request, line, generator),
    }
}

/// The riff said through the first line, moved whole over the second line's chords, then the closing line.
fn riff_chorus(
    request: &TwelveBarRequest<'_>,
    line: &[TuneNote],
    generator: &mut MersenneTwister,
) -> TwelveBarTune {
    let riff = first_bar(line);
    let mut notes = Vec::new();
    for statement in 0..STATEMENTS_IN_A_LINE {
        notes.extend(moved(&riff, statement * RIFF_BARS * TICKS_IN_A_BAR, 0));
    }
    for statement in 0..STATEMENTS_IN_A_LINE {
        let bar = BARS_IN_A_LINE + statement * RIFF_BARS;
        let remade = Remade {
            line: &riff,
            bar,
            operation: Operation::Sequence,
        };
        let fitted = made(request, &remade, generator);
        notes.extend(moved(&fitted, bar * TICKS_IN_A_BAR, 0));
    }
    let closing = closing_line(request, line, 2 * BARS_IN_A_LINE, generator);
    notes.extend(moved(&closing, 2 * BARS_IN_A_LINE * TICKS_IN_A_BAR, 0));
    TwelveBarTune {
        notes,
        hook: riff,
        answers: Vec::new(),
    }
}

/// Four short calls, the line's first half bar at each bar, then the refrain: the line, the line staying put, and the
/// closing line, in the last eight bars.
fn stop_time(
    request: &TwelveBarRequest<'_>,
    line: &[TuneNote],
    generator: &mut MersenneTwister,
) -> TwelveBarTune {
    let call: Vec<TuneNote> = line
        .iter()
        .filter(|note| note.start < STRONG_BEAT_TICKS)
        .copied()
        .collect();
    let mut notes = Vec::new();
    for statement in 0..STATEMENTS_IN_A_LINE {
        notes.extend(moved(&call, statement * RIFF_BARS * TICKS_IN_A_BAR, 0));
    }
    let refrain_bar = BARS_IN_A_LINE;
    let again = staying(request, line, refrain_bar + LINE_BARS, generator);
    let closing = closing_line(request, line, 2 * BARS_IN_A_LINE, generator);
    notes.extend(moved(line, refrain_bar * TICKS_IN_A_BAR, 0));
    notes.extend(moved(&again, refrain_bar * TICKS_IN_A_BAR + LINE_TICKS, 0));
    notes.extend(moved(&closing, 2 * BARS_IN_A_LINE * TICKS_IN_A_BAR, 0));
    TwelveBarTune {
        notes,
        hook: line.to_vec(),
        answers: Vec::new(),
    }
}

/// The answering instrument's answer in each line's last two bars: the writer's answer to the line over those bars'
/// chords, ending open so that it leads on, the last one round to the next chorus.
fn answers(
    request: &TwelveBarRequest<'_>,
    line: &[TuneNote],
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let mut notes = Vec::new();
    for place in 0..LINES_OF_A_TWELVE_BAR {
        let bar = place * BARS_IN_A_LINE + ANSWER_FROM_BAR;
        let mut answer = request
            .writer
            .answer(line, bars_from(request.chords, bar), generator);
        end(&mut answer, Ending::Open);
        notes.extend(moved(&answer, bar * TICKS_IN_A_BAR, 0));
    }
    notes
}

/// A line to make from another: the line, the bar from whose chords on it is made, and the operation.
struct Remade<'a> {
    line: &'a [TuneNote],
    bar: usize,
    operation: Operation,
}

/// The line staying put over the chords from a bar on, ending as it did.
fn staying(
    request: &TwelveBarRequest<'_>,
    line: &[TuneNote],
    bar: usize,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let remade = Remade {
        line,
        bar,
        operation: Operation::StayPut,
    };
    made(request, &remade, generator)
}

/// A line made from another by an operation, over the chords from a bar on.
fn made(
    request: &TwelveBarRequest<'_>,
    remade: &Remade<'_>,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let source = LineSource {
        hook: remade.line,
        chords: bars_from(request.chords, remade.bar),
        writer: request.writer,
    };
    remade.operation.line(&source, generator)
}

/// The writer's answer to the line, over the chords from a bar on, closing home.
fn closing_line(
    request: &TwelveBarRequest<'_>,
    line: &[TuneNote],
    bar: usize,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let mut closing = request
        .writer
        .answer(line, bars_from(request.chords, bar), generator);
    end(&mut closing, Ending::Closed);
    closing
}

/// A line's first bar.
fn first_bar(line: &[TuneNote]) -> Vec<TuneNote> {
    line.iter()
        .filter(|note| note.start < TICKS_IN_A_BAR)
        .copied()
        .collect()
}
