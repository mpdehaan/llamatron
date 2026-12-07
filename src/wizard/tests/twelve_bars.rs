// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The twelve-bar's tune in its three forms, with both writers: sung lines leave the last two bars of each four-bar
//! line for the answering instrument and close home; a riff chorus says one one-bar riff through its first four bars;
//! a stop-time chorus opens with four short calls, one at the start of each bar; and a sung chorus's answers fill the
//! room each line leaves, and nothing else.

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_music_theory::numeral::{KeyScale, Numeral, I, IV, V};
use llamatron_music_theory::tune::TuneNote;
use llamatron_wizard::chorus_methods::expectation::ExpectationWriter;
use llamatron_wizard::chorus_methods::lines::STRONG_BEAT_TICKS;
use llamatron_wizard::chorus_methods::stock::StockWriter;
use llamatron_wizard::chorus_methods::twelve_bar::{
    twelve_bar_tune, TwelveBarForm, TwelveBarRequest, TwelveBarTune, TWELVE_BARS,
};
use llamatron_wizard::chorus_methods::writer::Writer;
use llamatron_wizard::subgenre::TICKS_IN_A_BAR;

const SEEDS: [i128; 3] = [1, 17, 40];
const HOME_DEGREE: i64 = 1;
const BARS_IN_A_LINE: usize = 4;
/// The bars of a line a sung line leaves for the answer: its third and fourth.
const ANSWER_BARS: [usize; 2] = [2, 3];
const LINES: usize = 3;
/// The twelve-bar's chords, a bar each.
const TWELVE_BAR: [Numeral; TWELVE_BARS] = [I, I, I, I, IV, IV, I, I, V, IV, I, V];

fn tune_of(writer: &dyn Writer, form: TwelveBarForm, seed: i128) -> TwelveBarTune {
    let request = TwelveBarRequest {
        writer,
        chords: &TWELVE_BAR,
        form,
    };
    twelve_bar_tune(&request, &mut MersenneTwister::new(Seed::Whole(seed)))
}

fn writers(seed: i128) -> Vec<Box<dyn Writer>> {
    let scale = KeyScale::Minor;
    let drawn = ExpectationWriter::drawn(scale, &mut MersenneTwister::new(Seed::Whole(seed)));
    vec![Box::new(StockWriter::on(scale)), Box::new(drawn)]
}

fn notes_in_bar(notes: &[TuneNote], bar: usize) -> Vec<TuneNote> {
    notes
        .iter()
        .filter(|note| note.start / TICKS_IN_A_BAR == bar)
        .copied()
        .collect()
}

/// Each bar's notes as their rhythm within the bar.
fn rhythm_in_bar(notes: &[TuneNote], bar: usize) -> Vec<(usize, usize)> {
    notes_in_bar(notes, bar)
        .iter()
        .map(|note| (note.start - bar * TICKS_IN_A_BAR, note.length))
        .collect()
}

/// A tune in a form by every writer on every seed.
fn every_twelve_bar(form: TwelveBarForm) -> Vec<TwelveBarTune> {
    let mut tunes = Vec::new();
    for seed in SEEDS {
        tunes.extend(
            writers(seed)
                .iter()
                .map(|writer| tune_of(writer.as_ref(), form, seed)),
        );
    }
    tunes
}

/// The notes of a tune in a form by every writer on every seed.
fn every_tune(form: TwelveBarForm) -> Vec<Vec<TuneNote>> {
    every_twelve_bar(form)
        .into_iter()
        .map(|tune| tune.notes)
        .collect()
}

#[test]
fn a_sung_chorus_answers_in_the_room_each_line_leaves_and_nowhere_else() {
    let room = answer_bars();
    for tune in every_twelve_bar(TwelveBarForm::SungLines) {
        let answered: Vec<usize> = tune
            .answers
            .iter()
            .map(|note| note.start / TICKS_IN_A_BAR)
            .collect();
        assert!(
            answered.iter().all(|bar| room.contains(bar)),
            "{answered:?}"
        );
        for line in 0..LINES {
            let first_room_bar = line * BARS_IN_A_LINE + ANSWER_BARS[0];
            assert!(
                answered.contains(&first_room_bar),
                "line {line}: {answered:?}"
            );
        }
    }
}

/// The bars of a twelve-bar a sung line leaves for its answer.
fn answer_bars() -> Vec<usize> {
    (0..LINES)
        .flat_map(|line| ANSWER_BARS.map(|answer| line * BARS_IN_A_LINE + answer))
        .collect()
}

#[test]
fn sung_lines_leave_room_for_the_answer_and_close_home() {
    for notes in every_tune(TwelveBarForm::SungLines) {
        for bar in answer_bars() {
            assert!(notes_in_bar(&notes, bar).is_empty(), "bar {bar}");
        }
        assert_eq!(notes.last().map(|note| note.degree()), Some(HOME_DEGREE));
    }
}

#[test]
fn a_riff_chorus_says_one_riff_through_its_first_line() {
    for notes in every_tune(TwelveBarForm::RiffChorus) {
        let riff = rhythm_in_bar(&notes, 0);
        assert!(!riff.is_empty());
        for bar in 1..BARS_IN_A_LINE {
            assert_eq!(rhythm_in_bar(&notes, bar), riff, "bar {bar}");
        }
    }
}

#[test]
fn a_stop_time_chorus_opens_with_a_short_call_in_each_bar() {
    for notes in every_tune(TwelveBarForm::StopTimeRefrain) {
        for bar in 0..BARS_IN_A_LINE {
            let calls = notes_in_bar(&notes, bar);
            let short = calls
                .iter()
                .all(|note| note.start - bar * TICKS_IN_A_BAR < STRONG_BEAT_TICKS);
            assert!(!calls.is_empty() && short, "bar {bar}");
        }
    }
}
