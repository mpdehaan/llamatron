// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chorus locks onto its chords: a locked line keeps the draw whose long notes miss their chords least and a floating
//! one keeps its first draw; and across every subgenre's choruses, most long notes (each line's last aside, which its
//! ending sets) are tones of the chord under them.

use std::cell::Cell;

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_music_theory::numeral::{Numeral, I, IV, V};
use llamatron_music_theory::tune::{eighths, TuneNote};
use llamatron_wizard::chart::{Chart, Choices, Part};
use llamatron_wizard::chorus_methods::chord_lock::{long_notes_off_chords, ChordLock};
use llamatron_wizard::chorus_methods::lines::{LINES, LINE_TICKS};
use llamatron_wizard::chorus_tune::{ChorusTune, CHORUS_TUNE_BARS};
use llamatron_wizard::genres::SUBGENRES;

const SEEDS: std::ops::Range<i64> = 1..21;
const SEED: i128 = 5;
const CHORDS: [Numeral; 2] = [I, V];
/// Steps of the tune's octave: C is 28, E 30, F 31, so that a long E sits on the home chord and a long F does not.
const ON_THE_CHORD: i64 = 30;
const OFF_THE_CHORD: i64 = 31;
const LONG: usize = eighths(4);
/// The eighths of a beat, the shortest long note.
const EIGHTHS_IN_A_BEAT: usize = 2;
const A_BEAT: usize = eighths(EIGHTHS_IN_A_BEAT);
/// The least share of choruses' long notes on chord tones: without the lock, about 54% were.
const LEAST_SHARE_ON_CHORDS: f64 = 0.7;

/// A line of a long note then a short last note, the long one on a step.
fn line_with_long_note_on(step: i64) -> Vec<TuneNote> {
    let last = TuneNote {
        start: LONG,
        length: eighths(1),
        step,
    };
    vec![
        TuneNote {
            start: 0,
            length: LONG,
            step,
        },
        last,
    ]
}

/// The next of some drawn steps, counted in a cell; the step on the chord once they run out.
fn next_draw(drawn: &Cell<usize>, draws: &[i64]) -> i64 {
    let place = drawn.get();
    drawn.set(place + 1);
    draws.get(place).copied().unwrap_or(ON_THE_CHORD)
}

#[test]
fn a_locked_line_keeps_the_draw_that_misses_least_and_a_floating_one_its_first() {
    let draws = [OFF_THE_CHORD, ON_THE_CHORD];
    for (lock, expected) in [
        (ChordLock::Locked, ON_THE_CHORD),
        (ChordLock::Floating, OFF_THE_CHORD),
    ] {
        let drawn = Cell::new(0);
        let line = lock.drawn(
            |line| long_notes_off_chords(line, &CHORDS),
            &mut MersenneTwister::new(Seed::Whole(SEED)),
            |_| line_with_long_note_on(next_draw(&drawn, &draws)),
        );
        assert_eq!(
            line.first().map(|note| note.step),
            Some(expected),
            "{lock:?}"
        );
    }
    assert_eq!(
        long_notes_off_chords(&line_with_long_note_on(OFF_THE_CHORD), &[IV]),
        0
    );
}

/// A song's eight-bar chorus tune and the chords of a chorus section at least as long.
fn chorus_and_chords(chart: &Chart) -> Option<(&ChorusTune, &[Numeral])> {
    let tune = chart
        .chorus
        .as_ref()
        .filter(|tune| tune.part == Part::Chorus && tune.bars == CHORUS_TUNE_BARS)?;
    let section = chart
        .sections
        .iter()
        .find(|section| section.part == Part::Chorus && section.chords.len() >= CHORUS_TUNE_BARS)?;
    Some((tune, &section.chords[..CHORUS_TUNE_BARS]))
}

/// Each chorus's long notes but each line's last, counted as on their chords and in all.
fn long_notes_counted(chart: &Chart) -> (usize, usize) {
    let Some((tune, chords)) = chorus_and_chords(chart) else {
        return (0, 0);
    };
    let mut counted = (0, 0);
    for line in 0..LINES {
        let notes: Vec<TuneNote> = tune
            .notes
            .iter()
            .filter(|note| note.start / LINE_TICKS == line)
            .copied()
            .collect();
        let long = long_notes_of(&notes);
        let missed = long_notes_off_chords(&notes, chords);
        counted = (counted.0 + long - missed, counted.1 + long);
    }
    counted
}

/// How many notes of a line but its last are a beat or longer.
fn long_notes_of(notes: &[TuneNote]) -> usize {
    notes
        .iter()
        .take(notes.len().saturating_sub(1))
        .filter(|note| note.length >= A_BEAT)
        .count()
}

#[test]
fn most_long_notes_of_every_subgenres_choruses_are_tones_of_their_chords() {
    let (mut on, mut all) = (0, 0);
    for subgenre in SUBGENRES {
        for seed in SEEDS {
            let (on_chords, long) =
                long_notes_counted(&Chart::write(&Choices::new(subgenre, seed)));
            on += on_chords;
            all += long;
        }
    }
    let share = on as f64 / all.max(1) as f64;
    assert!(share >= LEAST_SHARE_ON_CHORDS, "{on} of {all}");
}
