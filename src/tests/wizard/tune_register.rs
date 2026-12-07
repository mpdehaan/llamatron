// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tune sounds where the key places it, in a singer's register: in made songs of every subgenre, the tune's track
//! moves no note by its Transpose, and the main idea's highest note sounds no higher than E5, as arena rock's once did
//! an octave up on an overdriven guitar.

use llamatron_model::objects::setlist::Setlist;
use llamatron_names::file_format::TrackSetting;
use llamatron_strings::song_wizard::MSG_WIZARD_TUNE_TRACK;
use llamatron_wizard::chart::{Chart, Choices};
use llamatron_wizard::genres::SUBGENRES;
use llamatron_wizard::last_chorus::Pitches;
use llamatron_wizard::make_song;

const SONG: &str = "made by the wizard";
const SEEDS: std::ops::Range<i64> = 1..5;
/// The highest note of a singer's window for the peak, as a MIDI note number: E5.
const PEAK_HIGHEST: i64 = 76;

/// The MIDI note a chart's main idea peaks on.
fn peak_midi(chart: &Chart) -> i64 {
    let frame = chart.frame;
    let pitches = Pitches::of(frame.key, frame.shape());
    let peak = chart
        .main_idea
        .notes
        .iter()
        .map(|note| note.step)
        .max()
        .unwrap_or(0);
    pitches.midi_of(peak)
}

#[test]
fn the_tune_sounds_in_a_singers_register() {
    for subgenre in SUBGENRES {
        for seed in SEEDS {
            let choices = Choices::new(subgenre, seed);
            let peak = peak_midi(&Chart::write(&choices));
            assert!(
                peak <= PEAK_HIGHEST,
                "{}, seed {seed}: peak {peak}",
                subgenre.name
            );
            let empty = Setlist::empty().expect("an empty set");
            let set = make_song(&empty, &choices, SONG).expect("the made song");
            let tune = set
                .song(SONG)
                .and_then(|song| song.track(MSG_WIZARD_TUNE_TRACK));
            let transpose = tune.and_then(|track| track.stored_value(TrackSetting::TRANSPOSE));
            assert_eq!(transpose, None, "{}, seed {seed}", subgenre.name);
        }
    }
}
