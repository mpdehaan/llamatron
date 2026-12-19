// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Speech's Toy, played as playback writes its sound: the test's line, "hello", is heard where its vowels are; every
//! setting of the Toy's column, and Pitch, Glide and Size, changes what it says; and each gauge the Mod Matrix moves
//! changes it while it sounds, without a step.

use llamatron_backend::instrument::patch::voice::{NoteStart, Voice};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::dsp::DECIBELS_A_DECADE;
use llamatron_tests::sounds::{list, said_spec, sent_spec};

use crate::synths::testing::{
    differs, energy_of, first_note, instrument, played, route, sound, text, typed, whole, CHUNK,
    HELD_SECONDS, RATE,
};

/// Where "hello" is heard: its first 25 ms, the toy's first frame, which lands from silence, and the span of its
/// vowels, from 100 ms to 350 ms; and how much quieter the first is at the most.
const FIRST_FRAME_SECONDS: f64 = 0.025;
const VOWELS_FROM_SECONDS: f64 = 0.1;
const VOWELS_TO_SECONDS: f64 = 0.35;
const QUIET_SHARE: f64 = 0.01;

/// One note of Speech saying the test's line, its oscillators' settings those given, through no filter.
fn said(settings: &[(&str, Data)]) -> Vec<f32> {
    let mut pairs = vec![(spec::TYPE, text(spec::SPEECH))];
    pairs.extend(settings.iter().cloned());
    let voice = sound(&[(OSCILLATORS, sound(&pairs)), (SoundWords::FILTER, typed(spec::NONE))]);
    played(&instrument(voice))
}

/// The energy of a span of a playing, in seconds, a sample a second's share of it.
fn energy_between(playing: &[f32], from: f64, to: f64) -> f64 {
    let (first, last) = ((from * RATE) as usize, (to * RATE) as usize);
    energy_of(&playing[first..last]) / (last - first) as f64
}

#[test]
fn hello_is_heard_where_its_vowels_are_and_not_before_its_first_frame() {
    let hello = said(&[]);
    let vowels = energy_between(&hello, VOWELS_FROM_SECONDS, VOWELS_TO_SECONDS);
    let first = energy_between(&hello, 0.0, FIRST_FRAME_SECONDS);
    assert!(vowels > 0.0, "hello's vowels sound");
    assert!(first < vowels * QUIET_SHARE, "the first frame is quiet: {first} against {vowels}");
}

/// A line of several words, with word-final plosives before a consonant ("fox", "jumps") and plosives meeting across
/// words ("quick brown", "big dog"); how long each note of it is held, and how many notes play one after another.
const WORDS_LINE: &str = "the quick brown fox jumps over the big dog";
const LINE_HELD_SECONDS: f64 = 2.8;
const LINE_NOTES: usize = 3;
/// The span a level is measured over, 10 ms, and the quietest span counted as sounding, as a share of full.
const SPAN_SECONDS: f64 = 0.01;
const SOUNDING: f64 = 0.003;

/// Notes of Speech one after another, each saying a line with its oscillators' settings those given, held and
/// released, through no filter.
fn said_notes(line: &str, settings: &[(&str, Data)], notes: usize) -> Vec<f32> {
    let mut pairs = vec![(spec::TYPE, text(spec::SPEECH))];
    pairs.extend(settings.iter().cloned());
    let voice = sound(&[(OSCILLATORS, sound(&pairs)), (SoundWords::FILTER, typed(spec::NONE))]);
    let mut patch = Patch::compiled(&said_spec(&instrument(voice), &[line]), RATE);
    let note_samples = (LINE_HELD_SECONDS * RATE) as i64;
    let mut out = Vec::new();
    for number in 0..notes {
        let begins = number as i64 * note_samples;
        let mut voice =
            Voice::new(NoteStart { id: number as u64 + 1, start: begins, ..first_note() });
        patch.begin(&mut voice);
        voice.release_at = Some(begins + note_samples - CHUNK as i64);
        for start in (begins..begins + note_samples).step_by(CHUNK) {
            patch.ready(CHUNK);
            patch.buffer[..CHUNK].fill(0.0);
            patch.play(&mut voice, start, CHUNK);
            patch.finish(CHUNK);
            out.extend_from_slice(&patch.buffer[..CHUNK]);
        }
    }
    out
}

/// Saying a line of words at the defaults, note after note, no consonant bursts out between the words: the loudest
/// 10 ms span stands within 12 dB of the median sounding span, where an unreleased plosive's burst and a word-final
/// plosive's breath stood 20 dB above it.
#[test]
fn a_line_of_words_says_no_burst_between_them() {
    let playing = said_notes(WORDS_LINE, &[], LINE_NOTES);
    let span = (SPAN_SECONDS * RATE) as usize;
    let mut levels: Vec<f64> = playing
        .chunks(span)
        .map(|chunk| (energy_of(chunk) / chunk.len() as f64).sqrt())
        .filter(|level| *level > SOUNDING)
        .collect();
    levels.sort_by(f64::total_cmp);
    let (median, loudest) = (levels[levels.len() / 2], levels[levels.len() - 1]);
    let above = DECIBELS_A_DECADE * (loudest / median).log10();
    let most_above = 12.0;
    assert!(above < most_above, "the loudest span stands {above:.1} dB above the median");
}

/// Breath at its default is a hiss under the voice, not as loud as it: through a vowel, the breath alone (Buzz at 0%)
/// stands at least 8 dB under the voice alone (Breath at 0%), where it once stood level with it.
#[test]
fn breath_at_its_default_hisses_well_under_the_voice() {
    let (vowel, one_note) = ("ah", 1);
    let level = |settings: &[(&str, Data)]| {
        let playing = said_notes(vowel, settings, one_note);
        energy_between(&playing, VOWELS_FROM_SECONDS, VOWELS_TO_SECONDS).sqrt()
    };
    let hiss = level(&[(spec::BUZZ, whole(0))]);
    let voice = level(&[(spec::BREATH, whole(0))]);
    let under = DECIBELS_A_DECADE * (voice / hiss).log10();
    let least_under = 8.0;
    assert!(under > least_under, "the breath stands {under:.1} dB under the voice");
}

/// Each setting of Toy's column, and the voice's Pitch, Size and Glide and the words' Pace and Consonants, at a value
/// away from its start.
fn moved_settings() -> Vec<(&'static str, Data)> {
    let (buzz, breath, clock, size, pace, consonants) = (100, 0, 16_000, 7, 50, 100);
    vec![
        (spec::BUZZ, whole(buzz)),
        (spec::BREATH, whole(breath)),
        (spec::SPEECH_GRAIN, text(spec::FINE)),
        (spec::CLOCK, whole(clock)),
        (spec::SPEECH_PITCH, text(spec::SPOKEN)),
        (spec::SIZE, whole(size)),
        (spec::SOUND_GLIDE, Data::Bool(false)),
        (spec::PACE, whole(pace)),
        (spec::CONSONANTS, whole(consonants)),
    ]
}

#[test]
fn every_toy_setting_changes_what_it_says() {
    let plain = said(&[]);
    for (setting, value) in moved_settings() {
        let changed = said(&[(setting, value)]);
        assert!(differs(&plain, &changed), "{setting} changes the sound");
    }
}

/// Where "hello" is moved, in chunks: in its vowels, and in its /h/, its one noisy consonant, which Consonants alone
/// of the gauges moves only there.
const IN_THE_VOWELS: usize = 28;
const IN_THE_H: usize = 6;

/// Every gauge of Toy's that the Mod Matrix moves, and the chunk it is moved at.
const MOVED_GAUGES: [(&str, usize); 6] = [
    (spec::SIZE, IN_THE_VOWELS),
    (spec::PACE, IN_THE_VOWELS),
    (spec::CONSONANTS, IN_THE_H),
    (spec::BUZZ, IN_THE_VOWELS),
    (spec::BREATH, IN_THE_VOWELS),
    (spec::CLOCK, IN_THE_VOWELS),
];

/// One held note of Speech with a MIDI CC routed to a gauge, the CC turned from its lowest to its highest at a chunk
/// while the note sounds, or never.
fn said_moved(gauge: &str, moved_at: Option<usize>) -> Vec<f32> {
    let (cc, amount, highest) = (20, 100, 127.0);
    let control = format!("{}{cc}", spec::CC);
    let oscillators = sound(&[(spec::TYPE, text(spec::SPEECH))]);
    let voice = sound(&[
        (OSCILLATORS, oscillators),
        (SoundWords::FILTER, typed(spec::NONE)),
        (spec::MATRIX, list(vec![route(&control, gauge, amount)])),
    ]);
    let spec = sent_spec(&instrument(voice));
    let mut patch = Patch::compiled(&spec, RATE);
    let mut voice = Voice::new(first_note());
    patch.begin(&mut voice);
    let mut out = Vec::new();
    for chunk in 0..(HELD_SECONDS * RATE) as usize / CHUNK {
        if moved_at == Some(chunk) {
            patch.set_control(cc, highest);
        }
        patch.ready(CHUNK);
        patch.buffer[..CHUNK].fill(0.0);
        patch.play(&mut voice, (chunk * CHUNK) as i64, CHUNK);
        patch.finish(CHUNK);
        out.extend_from_slice(&patch.buffer[..CHUNK]);
    }
    out
}

/// How much the sound moved differs from the sound unmoved over a span of samples from the move: their difference's
/// energy, a sample's share of it.
fn difference_over(still: &[f32], moved: &[f32], from: usize, span: (usize, usize)) -> f64 {
    let (first, last) = (from + span.0, from + span.1);
    let difference: Vec<f32> = (first..last).map(|at| moved[at] - still[at]).collect();
    energy_of(&difference) / (last - first) as f64
}

/// Each gauge the Mod Matrix moves, moved while "hello" sounds, changes what it says, gliding from where it stood: in
/// the first millisecond after the move, the sound differs from the unmoved sound by a small share of how much it
/// differs once the move has glided most of its way, ten milliseconds on, rather than jumping there at once.
#[test]
fn a_mod_matrix_move_while_a_note_sounds_changes_it_without_a_step() {
    let (first_millisecond, glided_most) = ((0, 48), (480, 528));
    let small_share = 0.2;
    for (gauge, moved_chunk) in MOVED_GAUGES {
        let moved_from = moved_chunk * CHUNK;
        let (still, moved) = (said_moved(gauge, None), said_moved(gauge, Some(moved_chunk)));
        assert!(differs(&still[moved_from..], &moved[moved_from..]), "{gauge} changes the sound");
        let at_once = difference_over(&still, &moved, moved_from, first_millisecond);
        let later = difference_over(&still, &moved, moved_from, glided_most);
        assert!(at_once < later * small_share, "{gauge} glides: {at_once} against {later}");
    }
}
