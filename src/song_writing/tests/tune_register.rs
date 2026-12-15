// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tune sounds where the key places it, in a singer's register: in made songs of every subgenre, the tune's track
//! moves no note by its Transpose, and the main idea's highest note sounds no higher than E5, as arena rock's once did
//! an octave up on an overdriven guitar.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::track;
use llamatron_song_writing::chart::Chart;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::last_chorus::Pitches;
use llamatron_strings::song_wizard::MSG_WIZARD_TUNE_TRACK;

use super::made_song::MadeSong;

const SEEDS: std::ops::Range<i64> = 1..5;
/// The highest note of a singer's window for the peak, as a MIDI note number: E5.
const PEAK_HIGHEST: i64 = 76;

/// The MIDI note a chart's main idea peaks on.
fn peak_midi(chart: &Chart) -> i64 {
    let frame = chart.frame;
    let pitches = Pitches::of(frame.key, frame.shape());
    let peak = chart.main_idea.notes.iter().map(|note| note.step).max().unwrap_or(0);
    pitches.midi_of(peak)
}

#[test]
fn the_tune_sounds_in_a_singers_register() {
    for subgenre in SUBGENRES {
        for seed in SEEDS {
            let made = MadeSong::of(subgenre, seed);
            let peak = peak_midi(&made.chart);
            assert!(peak <= PEAK_HIGHEST, "{}, seed {seed}: peak {peak}", subgenre.name);
            let song = made.song();
            let tune = made.track(MSG_WIZARD_TUNE_TRACK).and_then(|id| song.track(id));
            let transpose = tune.and_then(|tune| tune.own(&track::TRANSPOSE));
            assert_eq!(transpose, None, "{}, seed {seed}", subgenre.name);
        }
    }
}
