// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The WAV export's levels: a song played quietly is written as finely as the same song played loudly, each sample
//! rounded once, after the export has brought the song to its loudness.

use std::collections::BTreeSet;
use std::path::Path;

use llamatron_core::data::Data;
use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_exporters::wav;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::offline::render_song;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::dsp::CEILING;
use llamatron_tests::scenarios::{pattern_of, rendered, song_of_pattern};
use llamatron_tests::sounds::{built_in, settings};

/// Where the tests write their WAV files, in the top folder's scratch folder, which git ignores.
const WORKING_FOLDER: &str = "../../scratch/wav_levels_tests";
/// The bytes of a WAV file before its samples.
const HEADER_BYTES: usize = 44;
const HIGHEST_SAMPLE: f64 = 32767.0;
/// The degrees of the tune.
const TUNE: [i64; 4] = [1, 3, 5, 8];
/// A quiet and a loud Volume, in percent, neither of which the limiter turns down.
const QUIET: i128 = 1;
const LOUD: i128 = 25;
/// The most the quiet song may lack of the levels the loud one uses, and the most rounding once moves a sample.
const LEAST_LEVELS: f64 = 0.95;
const HALF_A_LEVEL: f64 = 0.500_001;

/// A tune on one saw at a Volume.
fn tune_at(volume: i128) -> Setlist {
    let oscillators = settings(&[(spec::TYPE, Data::text(spec::BASIC))]);
    let made = settings(&[(spec::VOLUME, Data::Whole(volume)), (OSCILLATORS, oscillators)]);
    let pattern = pattern_of(&TUNE.map(Some), &[]);
    song_of_pattern(pattern, TrackType::Normal, built_in(made))
}

/// What a set's song plays, and the 16-bit samples of its WAV file, read back.
fn played_and_written(set: &Setlist, file: &str) -> (Vec<f64>, Vec<i16>) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(WORKING_FOLDER);
    std::fs::create_dir_all(&folder).expect("the working folder");
    let path = folder.join(file);
    let grid = rendered(set);
    let document = Document::new(set.clone(), None);
    let played = render_song(&document, &grid, TEST_SEED).expect("the song plays offline").samples;
    wav::export(&document, &grid, TEST_SEED, &path).expect("the export is written");
    let bytes = std::fs::read(&path).expect("the export is there");
    let pairs = bytes[HEADER_BYTES..].as_chunks().0;
    let written = pairs.iter().map(|pair| i16::from_le_bytes(*pair)).collect();
    (played, written)
}

/// A song played 28 dB quieter is written with as many different levels as the loud one, and every sample of either is
/// the played one at the export's loudness, rounded once.
#[test]
fn a_quiet_songs_wav_export_is_written_as_finely_as_a_loud_ones() {
    let levels = [(LOUD, "loud.wav"), (QUIET, "quiet.wav")].map(|(volume, file)| {
        let (played, written) = played_and_written(&tune_at(volume), file);
        assert_eq!(played.len(), written.len(), "{file}: every sample is written");
        let loudest = played.iter().fold(0.0, |most: f64, sample| most.max(sample.abs()));
        let to_full = HIGHEST_SAMPLE * CEILING / loudest;
        let furthest = played
            .iter()
            .zip(&written)
            .map(|(sample, level)| (sample * to_full - f64::from(*level)).abs())
            .fold(0.0, f64::max);
        assert!(furthest <= HALF_A_LEVEL, "{file}: a sample stands {furthest} levels off");
        written.iter().collect::<BTreeSet<_>>().len()
    });
    let [loud, quiet] = levels;
    assert!(quiet as f64 >= loud as f64 * LEAST_LEVELS, "{quiet} levels against {loud}");
}
