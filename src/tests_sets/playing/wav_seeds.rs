// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The WAV export's built-in sound from its seed: one seed plays the same samples every time, as the tests and the
//! export comparisons need, and another seed, the song's notes the same, plays other samples, as each export does.

use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::offline::{render_song, SongToRender};
use llamatron_tests_sets::read_set;
use llamatron_tests_sets::scenarios::rendered;

/// The scenario's set: a built-in synth holding one note through a scene, then a swell in the next.
const SCENARIO: &str = "playing/fades.yml";

#[test]
fn a_wav_export_from_one_seed_plays_the_same_samples_and_from_another_seed_other_samples() {
    let setlist = read_set(SCENARIO);
    let grid = rendered(&setlist);
    let document = Document::new(setlist, None);
    let played = |seed: i64| {
        render_song(&SongToRender::new(&document, &grid, seed), &ExportProgress::default())
            .expect("the song plays offline")
            .samples
    };
    let other_seed = TEST_SEED + 1;
    let first = played(TEST_SEED);
    assert!(first.iter().any(|sample| *sample != 0.0), "the synth is heard");
    assert_eq!(first, played(TEST_SEED), "the same seed plays the same samples");
    assert_ne!(first, played(other_seed), "another seed plays other samples");
}
