// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Hand-written notes on a Guitar track are placed on strings and frets before they are played, clip by clip: every
//! note has a place, and a looped clip and a repeated section play their notes on the same strings every time, so that
//! a play from any bar and the WAV export, which play the song's timeline, hear the same strings.

use llamatron_core::data::Data;
use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_math::constants::units::PAIR;
use llamatron_midi::NOTE_ON;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec;
use llamatron_playback::launches::Playback;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_playback::realtime::timeline::song_timeline;
use llamatron_synthesis::constants::spec::{OSCILLATORS, TYPE};
use llamatron_synthesis::synth::note_details::LanePlace;
use llamatron_synthesis::synth::oscillators::guitar::constants::NAME;
use llamatron_tests_sets::exported_sound::exported_set;
use llamatron_tests_sets::instruments::built_in;
use llamatron_tests_sets::scenarios::{midi_device, pattern_of, rendered, song_of_pattern};
use llamatron_tests_sets::{exported_track_id, test_names, track_id};
use llamatron_tests_sound::sounds::settings;

/// A two-bar tune of quarter notes by scale degree, climbing past the open position and back.
const TUNE: [i64; 8] = [1, 3, 5, 8, 10, 8, 6, 4];
/// How many times the clip plays its pattern.
const PASSES: i64 = 2;
/// The scenes that play the clip, as a section played twice, and the second's name.
const SCENES: usize = 2;
const SECOND_SCENE: &str = test_names::AFTER;

/// A song whose one track, on a Guitar, plays the tune looped in each of two scenes.
fn guitar_song() -> Setlist {
    let degrees: Vec<Option<i64>> = TUNE.iter().map(|degree| Some(*degree)).collect();
    let guitar = settings(&[(OSCILLATORS, settings(&[(TYPE, Data::text(NAME))]))]);
    let mut set = song_of_pattern(pattern_of(&degrees, &[]), TrackType::Normal, built_in(guitar));
    let song = set.song_mut(spec::SONG).expect("the song");
    let lead = track_id(song, test_names::LEAD);
    let looped = || {
        let mut clip = ClipSlot::playing(test_names::LEAD).expect("a clip plays a pattern");
        clip.set_repeat(Some(PASSES)).expect("played twice");
        clip
    };
    song.replace_or_add_clip(0, lead, looped());
    song.add_scene(1, SECOND_SCENE);
    song.replace_or_add_clip(1, lead, looped());
    set
}

/// The place of each note the song's timeline starts, in time order, as the backend receives it.
fn places_played() -> Vec<Option<LanePlace>> {
    let set = guitar_song();
    let grid = rendered(&set);
    let track = exported_track_id(&grid, test_names::LEAD);
    let timeline = song_timeline(&grid, &[(track, midi_device())]).expect("the timeline");
    let started = timeline.iter().filter(|event| event.kind == i64::from(NOTE_ON));
    started.map(|event| event.details.marks.style.place).collect()
}

#[test]
fn every_hand_written_note_on_a_guitar_has_a_string_and_a_fret() {
    let places = places_played();
    assert_eq!(places.len(), TUNE.len() * PASSES as usize * SCENES);
    assert!(places.iter().all(Option::is_some), "{places:?}");
}

/// The second scene played from its start, as a person plays the song from a later bar: the places of the notes the
/// backend is sent.
fn places_played_from_the_second_scene() -> Vec<Option<LanePlace>> {
    let document = Document::new(guitar_song(), None);
    let clock = TestClock::default();
    let mut playback = Playback::default();
    playback.use_test_clock(&clock);
    playback.seed_plays(TEST_SEED);
    playback.play_from_scene(&document, 1).expect("the song plays");
    let sent = playback.transport().sent_events();
    let started = sent.iter().filter(|event| event.kind == i64::from(NOTE_ON));
    started.map(|event| event.details.marks.style.place).collect()
}

#[test]
fn a_play_from_a_later_scene_plays_its_notes_on_the_same_strings_as_the_song_from_its_start() {
    let first_pass = places_played()[..TUNE.len()].to_vec();
    let from_later = places_played_from_the_second_scene();
    assert!(!from_later.is_empty(), "the second scene sends its notes");
    for pass in from_later.chunks(TUNE.len()) {
        assert_eq!(pass, &first_pass[..pass.len()]);
    }
}

/// How long before and after a note starts its WAV export is read, in seconds.
const ONSET_SECONDS: f64 = 0.02;

#[test]
fn every_hand_written_note_on_a_guitar_is_heard_in_the_wav_export() {
    let set = guitar_song();
    let (rate, samples) = exported_set(&set);
    let grid = rendered(&set);
    let track = exported_track_id(&grid, test_names::LEAD);
    let timeline = song_timeline(&grid, &[(track, midi_device())]).expect("the timeline");
    // Left and right in turn, a pair a sample.
    let frame = |seconds: f64| (seconds * f64::from(rate)) as usize * PAIR;
    let energy = |from: f64, to: f64| -> f64 {
        samples[frame(from).min(samples.len())..frame(to).min(samples.len())]
            .iter()
            .map(|sample| sample * sample)
            .sum()
    };
    let starts = timeline.iter().filter(|event| event.kind == i64::from(NOTE_ON));
    for (number, start) in starts.map(|event| event.seconds).enumerate() {
        let before = energy((start - ONSET_SECONDS).max(0.0), start);
        let after = energy(start, start + ONSET_SECONDS);
        assert!(
            after > before,
            "note {number} at {start} s: {after} after against {before} before"
        );
    }
}

#[test]
fn a_looped_clip_and_a_repeated_section_play_on_the_same_strings_every_time() {
    let places = places_played();
    let first = &places[..TUNE.len()];
    for pass in places.chunks(TUNE.len()) {
        assert_eq!(pass, first);
    }
}
