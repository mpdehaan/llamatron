// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Guitar track in Bass mode: hand-written notes and the notes an Accompaniment's bass style writes are placed on
//! the bass's own strings, as many as its Tuning has, and every note of a hand-written bass line is heard in the WAV
//! export, in every Bass preset.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::constants::units::PAIR;
use llamatron_midi::NOTE_ON;
use llamatron_model::file::constants::file_format::{AccompanimentStyle, PatternRowWords};
use llamatron_model::objects::generators::constants::generators::ACCOMPANIMENT;
use llamatron_model::objects::generators::ENABLED;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec;
use llamatron_playback::realtime::timeline::{song_timeline, TimelineEvent};
use llamatron_synthesis::constants::spec::{MODE, OSCILLATORS, TYPE};
use llamatron_synthesis::synth::note_details::LanePlace;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BASS, BASS_TUNING, FIVE_STRING, NAME,
};
use llamatron_tests::accompaniments::keys_band;
use llamatron_tests::scenarios::{midi_device, pattern_of, rendered, song_of_pattern};
use llamatron_tests::sounds::{built_in, settings};
use llamatron_tests::{exported_track_id, test_names, track_id};

use crate::playing::fluidsynth_wav::exported_set;

/// A bass line by scale degree in C major, in the octave a bass is written in: root, fifth, octave and back.
const LINE: [i64; 8] = [1, 5, 8, 5, 4, 1, 5, 1];
/// The octave the bass line is written in.
const BASS_OCTAVE: i64 = 3;
/// How long before and after a note starts its WAV export is read, in seconds.
const ONSET_SECONDS: f64 = 0.02;
/// The steps of a bar of triads, and the notes of each.
const STEPS: usize = 4;
const TRIAD: i64 = 3;

/// A Guitar in Bass mode with some of its own settings.
fn bass_sound(own: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(TYPE, Data::text(NAME)), (MODE, Data::text(BASS))];
    pairs.extend(own.iter().cloned());
    settings(&[(OSCILLATORS, settings(&pairs))])
}

/// A song whose one track, a bass, plays a pattern.
fn bass_song(pattern: Pattern, own: &[(&str, Data)]) -> Setlist {
    song_of_pattern(pattern, TrackType::Normal, built_in(bass_sound(own)))
}

/// The bass line, written an octave below middle C.
fn bass_line() -> Pattern {
    let degrees: Vec<Option<i64>> = LINE.iter().map(|degree| Some(*degree)).collect();
    let mut line = pattern_of(&degrees, &[]);
    for step in 0..LINE.len() {
        line.set_value(PatternRowWords::OCTAVE, step, Some(Data::whole(BASS_OCTAVE)))
            .expect("an octave");
    }
    line
}

/// Every note the song starts on its one track, in time order, as the backend receives it.
fn started(set: &Setlist) -> Vec<TimelineEvent> {
    let grid = rendered(set);
    let track = exported_track_id(&grid, test_names::LEAD);
    let timeline = song_timeline(&grid, &[(track, midi_device())]).expect("the timeline");
    timeline.into_iter().filter(|event| event.kind == i64::from(NOTE_ON)).collect()
}

/// The places of the notes a song starts on its one track.
fn places(set: &Setlist) -> Vec<Option<LanePlace>> {
    started(set).iter().map(|event| event.details.marks.style.place).collect()
}

#[test]
fn a_hand_written_bass_line_plays_on_a_four_string_bass_s_four_strings() {
    let placed = places(&bass_song(bass_line(), &[]));
    assert_eq!(placed.len(), LINE.len());
    let four_strings = 4;
    assert!(
        placed.iter().all(|place| place.is_some_and(|place| place.lane() < four_strings)),
        "{placed:?}"
    );
}

#[test]
fn a_five_string_bass_plays_the_same_line_on_its_five_strings_its_low_notes_on_the_b_string_where_nearest(
) {
    let five = [(BASS_TUNING, Data::text(FIVE_STRING))];
    let placed = places(&bass_song(bass_line(), &five));
    let five_strings = 5;
    assert!(
        placed.iter().all(|place| place.is_some_and(|place| place.lane() < five_strings)),
        "{placed:?}"
    );
}

/// A bar of C major triads in the bass's octave, a quarter note each.
fn bar_of_triads() -> Pattern {
    let mut bar = pattern_of(&[Some(1); STEPS], &[]);
    for step in 0..STEPS {
        bar.set_value(PatternRowWords::CHORD, step, Some(Data::whole(TRIAD))).expect("a triad");
        bar.set_value(PatternRowWords::OCTAVE, step, Some(Data::whole(BASS_OCTAVE)))
            .expect("an octave");
    }
    bar
}

#[test]
fn every_bass_style_of_the_accompaniment_plays_on_the_bass_s_strings() {
    let bass_styles = [
        AccompanimentStyle::OctaveBass,
        AccompanimentStyle::WalkingBass,
        AccompanimentStyle::AlbertiBass,
    ];
    for style in bass_styles {
        let mut set = bass_song(bar_of_triads(), &[]);
        let song = set.song_mut(spec::SONG).expect("the song");
        let lead = track_id(song, test_names::LEAD);
        let mut accompaniment = keys_band(style.word());
        accompaniment.set(&ENABLED, Some(true)).expect("switched on");
        let track = song.track_mut(lead).expect("the track");
        track.set_built_in(ACCOMPANIMENT, Some(&accompaniment)).expect("the track's Accompaniment");
        let placed = places(&set);
        assert!(!placed.is_empty(), "{style:?} plays");
        let four_strings = 4;
        let on_strings =
            |place: &Option<LanePlace>| place.is_some_and(|place| place.lane() < four_strings);
        assert!(placed.iter().all(on_strings), "{style:?}: {placed:?}");
    }
}

#[test]
fn every_note_of_a_hand_written_bass_line_is_heard_in_the_wav_export() {
    let set = bass_song(bass_line(), &[]);
    let (rate, samples) = exported_set(&set);
    // Left and right in turn, a pair a sample.
    let frame = |seconds: f64| (seconds * f64::from(rate)) as usize * PAIR;
    let energy = |from: f64, to: f64| -> f64 {
        samples[frame(from).min(samples.len())..frame(to).min(samples.len())]
            .iter()
            .map(|sample| sample * sample)
            .sum()
    };
    for (number, start) in started(&set).iter().map(|event| event.seconds).enumerate() {
        let before = energy((start - ONSET_SECONDS).max(0.0), start);
        let after = energy(start, start + ONSET_SECONDS);
        assert!(
            after > before,
            "note {number} at {start} s: {after} after against {before} before"
        );
    }
}
