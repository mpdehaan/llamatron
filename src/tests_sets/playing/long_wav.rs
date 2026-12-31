// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The WAV export of a long, dense song plays every note, to the song's end, however many there are.

use llamatron_backend::constants::audio::STEREO;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_engine::song_events::{song_seconds, timed_track};
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::{Pattern, STEP_SIZE};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::objects::{scene, song};
use llamatron_playback::constants::spec;
use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::offline::{render_song, SongToRender};
use llamatron_synthesis::constants::spec::{BASIC, OSCILLATORS, TYPE, VOICES};
use llamatron_tests_sets::instruments::built_in;
use llamatron_tests_sets::scenarios::{pattern_of, rendered, song_of_pattern};
use llamatron_tests_sets::{exported_track_id, test_names};
use llamatron_tests_sound::sounds::settings;

/// A pattern of a chord on every short step, played over and over at the highest tempo, so that a song of many
/// thousands of notes takes little time to play.
const STEPS: usize = 64;
const SHORT_STEP: (i128, i128) = (1, 32);
const THIRTEENTH_CHORD: i64 = 13;
const ROOT: i64 = 1;
const PASSES: i64 = 100;
/// More events than the sound card's engine has room for at once: a note's start and its end are one each.
const MANY_EVENTS: usize = 1 << 16;
/// How long a part of the song is listened to, in seconds, and how much of the start's loudness its end must have.
const HEARD_SECONDS: f64 = 1.0;
const LEAST_SHARE: f64 = 0.5;

/// The dense pattern.
fn dense_pattern() -> Pattern {
    let mut pattern = pattern_of(&[Some(ROOT); STEPS], &[]);
    let step = Rational::new(SHORT_STEP.0, SHORT_STEP.1);
    pattern.set(&STEP_SIZE, Some(step)).expect("a short step");
    for step in 0..STEPS {
        let chord = Some(Data::whole(THIRTEENTH_CHORD));
        pattern.set_value(PatternRowWords::CHORD, step, chord).expect("the chord");
    }
    pattern
}

/// A synth of one voice, which plays the lowest note of each chord.
fn one_voice() -> Instrument {
    let basic = settings(&[(TYPE, BASIC.into())]);
    built_in(settings(&[(OSCILLATORS, basic), (VOICES, 1.into())]))
}

/// The song: the pattern played over and over through an instrument.
fn dense_song(instrument: Instrument) -> Setlist {
    let mut set = song_of_pattern(dense_pattern(), TrackType::Normal, instrument);
    let song = set.song_mut(spec::SONG).expect("the song");
    let fastest = Rational::whole(song::settings::MAX_TEMPO.into());
    song.set(&song::TEMPO, Some(fastest)).expect("the song's tempo");
    let only = song.scene_mut(0).expect("the scene");
    only.set(&scene::REPEAT, Some(PASSES)).expect("the scene's repeat");
    set
}

/// The loudness of a second of a stereo sound from a moment on, in seconds.
fn loudness_from(samples: &[f64], rate: u32, from: f64) -> f64 {
    let place = |seconds: f64| (seconds * f64::from(rate)) as usize * STEREO;
    let heard = &samples[place(from)..place(from + HEARD_SECONDS)];
    (heard.iter().map(|sample| sample * sample).sum::<f64>() / heard.len() as f64).sqrt()
}

#[test]
fn a_wav_export_of_a_long_dense_song_sounds_to_its_end() {
    let set = dense_song(one_voice());
    let grid = rendered(&set);
    let track = exported_track_id(&grid, test_names::LEAD);
    let timed = timed_track(&grid, track).expect("the track plays").expect("it has notes");
    assert!(timed.notes.len() > MANY_EVENTS, "{} starts and ends", timed.notes.len());
    let ends = song_seconds(&grid).expect("the song has a length");
    let sound = render_song(
        &SongToRender::new(&Document::new(set, None), &grid, TEST_SEED),
        &ExportProgress::default(),
    )
    .expect("it exports");
    let start = loudness_from(&sound.samples, sound.rate, 0.0);
    let end = loudness_from(&sound.samples, sound.rate, ends - HEARD_SECONDS);
    assert!(start > 0.0, "the song sounds");
    assert!(end > LEAST_SHARE * start, "its last second sounds at {end}, its first at {start}");
}
