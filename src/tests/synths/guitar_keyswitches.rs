// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A step's keyswitch slots on a Guitar track mark its note with the Guitar's techniques: Palm mute in the first slot,
//! Bend in the third, so that Palm mute depth, Bend amount and Bend time are heard in the WAV export.

use std::ops::RangeInclusive;

use llamatron_core::data::Data;
use llamatron_engine::realizer::grid::ExportedSong;
use llamatron_engine::timing::keyswitch_events;
use llamatron_exporters::live::{live_set, DEFAULT_TEMPLATE};
use llamatron_exporters::midi::{clip_tree, song_file, stems, SongFileKind};
use llamatron_importers::reading::read_midi;
use llamatron_math::constants::units::PAIR;
use llamatron_math::rational::Rational;
use llamatron_midi::NOTE_ON;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec::SONG;
use llamatron_playback::realtime::timeline::{song_timeline, TimelineEvent};
use llamatron_synthesis::constants::spec::{OSCILLATORS, TYPE};
use llamatron_synthesis::synth::note_details::Techniques;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BEND_AMOUNT, BEND_TIME, NAME, PALM_MUTE_DEPTH,
};
use llamatron_synthesis::synth::oscillators::guitar::{BEND, PALM_MUTE};
use llamatron_tests::exported_sound::exported_set;
use llamatron_tests::scenarios::{midi_device, pattern_of, rendered, song_of_pattern};
use llamatron_tests::sounds::{built_in, settings};
use llamatron_tests::{exported_track_id, test_names};

use crate::synths::guitar_lines::decibels;
use crate::synths::testing::{energy_of_bin, slot_named, RATE};

/// The one step's note, the scale's first degree, middle C.
const DEGREE: i64 = 1;
const MIDDLE_C: f64 = 60.0;
/// The steps of the bar: the marked note, then rests that let it ring.
const STEPS: usize = 4;
/// When a muted note's highs are read after it starts, in seconds, and the shallow and deep palm mutes, in percent.
const DARK_FROM: f64 = 0.05;
const DARK_TO: f64 = 0.15;
const SHALLOW: i64 = 0;
const DEEP: i64 = 100;
/// When a bent note's pitch is read after it starts, in seconds, once the bend is done; a half step and a whole step
/// in semitones; and a short and a long Bend time, in milliseconds, with when the slow one is read while it rises.
const BENT_FROM: f64 = 0.3;
const BENT_TO: f64 = 0.45;
const HALF_STEP_UP: f64 = 1.0;
/// A half step, as Bend amount stores it, in cents.
const HALF_STEP_CENTS: i64 = 100;
const WHOLE_STEP_UP: f64 = 2.0;
const QUICK_BEND: i64 = 50;
const SLOW_BEND: i64 = 500;
const RISING_FROM: f64 = 0.06;
const RISING_TO: f64 = 0.12;
/// The names of the techniques that change how a note starts, as the Keyswitch Map shows them.
const LEGATO: &str = "Legato";
const TAP: &str = "Tap";
const HARMONIC: &str = "Harmonic";
const SQUEAL: &str = "Squeal";
/// D, the second degree, a step above middle C on the same string; A, the sixth, a natural harmonic of the open D
/// string; and C an octave up, the eighth, the pinched harmonic of the A string's third fret; and the semitones each
/// degree of C major is above middle C.
const SECOND_DEGREE: i64 = 2;
const HARMONIC_DEGREE: i64 = 6;
const SQUEAL_DEGREE: i64 = 8;
const MAJOR_SEMITONES: [f64; 8] = [0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0, 12.0];
/// The open D string and the A string's third fret, in semitones from middle C: the pitches a harmonic's string
/// would sound fretted plainly.
const OPEN_D_BELOW: f64 = -10.0;
const FRET_BELOW: f64 = -12.0;
/// How long an attack is read, in seconds; how much quieter a hammered attack's highs are than a tapped one's, and how
/// much quieter a tapped attack is than a picked one, in decibels.
const ATTACK_SECONDS: f64 = 0.010;
const HAMMERED_UNDER_TAPPED: RangeInclusive<f64> = 4.7..=10.7;
const TAPPED_DECIBELS: f64 = 1.0;
/// When a harmonic is read after it starts, in seconds; how far its string's own pitch must be under it, in
/// decibels; and the least difference between two exports' samples that is heard.
const RINGING: (f64, f64) = (0.15, 0.45);
const LEFT_DECIBELS: f64 = 20.0;
const LEAST_HEARD: f64 = 1e-3;

/// The semitones a degree of C major is above middle C.
fn semitones_of(degree: i64) -> f64 {
    MAJOR_SEMITONES[(degree - 1) as usize]
}

/// A song whose one track, a Guitar with some of its own settings, plays middle C on its first step with keyswitch
/// slots, the rest of the bar silent.
fn marked_song(slots: &[i64], own: &[(&str, Data)]) -> Setlist {
    marked_steps(&[(DEGREE, slots)], own)
}

/// A song whose one track, a Guitar with some of its own settings, plays a degree of C major on each of its first
/// steps with keyswitch slots, the rest of the bar silent.
fn marked_steps(steps: &[(i64, &[i64])], own: &[(&str, Data)]) -> Setlist {
    let mut degrees = vec![None; STEPS];
    for (step, (degree, _)) in steps.iter().enumerate() {
        degrees[step] = Some(*degree);
    }
    let mut bar = pattern_of(&degrees, &[]);
    for (step, (_, slots)) in steps.iter().enumerate() {
        let switched = Data::List(slots.iter().map(|slot| Data::whole(*slot)).collect());
        bar.set_value(PatternRowWords::KEYSWITCH, step, Some(switched)).expect("the keyswitches");
    }
    let mut pairs = vec![(TYPE, Data::text(NAME))];
    pairs.extend(own.iter().cloned());
    song_of_pattern(bar, TrackType::Normal, built_in(settings(&[(OSCILLATORS, settings(&pairs))])))
}

/// The techniques of every note the song sends the Guitar, its keyswitch notes left out, with when each starts, in
/// seconds.
fn sent_techniques(set: &Setlist) -> Vec<(f64, Techniques)> {
    let grid = rendered(set);
    let track = exported_track_id(&grid, test_names::LEAD);
    let timeline = song_timeline(&grid, &[(track, midi_device())]).expect("the timeline");
    let is_note = |event: &&TimelineEvent| event.kind == i64::from(NOTE_ON) && !event.switch;
    let started = timeline.iter().filter(is_note);
    started.map(|event| (event.seconds, event.details.marks.style.techniques)).collect()
}

/// A stretch of one channel of a WAV export: its rate and its samples.
struct Exported {
    rate: f64,
    samples: Vec<f64>,
}

impl Exported {
    /// The energy of its changes from one sample to the next, which rise with frequency.
    fn highs(&self) -> f64 {
        let change = |pair: &[f64]| (pair[1] - pair[0]) * (pair[1] - pair[0]);
        self.samples.windows(PAIR).map(change).sum()
    }

    /// Its energy at middle C raised some semitones: the frequency given to the bin, which reads samples at the tests'
    /// rate, scaled to the export's.
    fn energy_above(&self, semitones: f64) -> f64 {
        energy_of_bin(&self.samples, frequency_of(MIDDLE_C + semitones) * RATE / self.rate)
    }
}

/// One channel of the song's WAV export between two times after its first note starts, in seconds.
fn exported_after_start(set: &Setlist, (from, to): (f64, f64)) -> Exported {
    let start = sent_techniques(set)[0].0;
    let (rate, samples) = exported_set(set);
    let rate = f64::from(rate);
    let frame = |seconds: f64| ((start + seconds) * rate) as usize * PAIR;
    let samples = samples[frame(from)..frame(to)].iter().step_by(PAIR).copied().collect();
    Exported { rate, samples }
}

#[test]
fn a_steps_first_and_third_keyswitch_slots_mark_its_note_palm_muted_and_bent() {
    let (first, third) = (PALM_MUTE as i64, BEND as i64);
    let sent = sent_techniques(&marked_song(&[first, third], &[]));
    assert!(!sent.is_empty(), "the step's note is sent");
    for (_, techniques) in sent {
        assert!(techniques.has(PALM_MUTE) && techniques.has(BEND), "{techniques:?}");
    }
    let plain = sent_techniques(&marked_song(&[], &[]));
    assert!(plain.iter().all(|(_, techniques)| *techniques == Techniques::default()));
}

#[test]
fn a_step_marked_palm_mute_is_darker_the_deeper_the_guitars_palm_mute_depth() {
    let highs = |depth: i64| {
        let set = marked_song(&[PALM_MUTE as i64], &[(PALM_MUTE_DEPTH, Data::whole(depth))]);
        exported_after_start(&set, (DARK_FROM, DARK_TO)).highs()
    };
    let (shallow, deep) = (highs(SHALLOW), highs(DEEP));
    assert!(deep < shallow, "deep {deep} against shallow {shallow}");
}

#[test]
fn a_step_marked_bend_rises_by_the_guitars_bend_amount() {
    let bent = |own: &[(&str, Data)]| {
        exported_after_start(&marked_song(&[BEND as i64], own), (BENT_FROM, BENT_TO))
    };
    let whole = bent(&[]);
    assert!(whole.energy_above(WHOLE_STEP_UP) > whole.energy_above(HALF_STEP_UP));
    let half = bent(&[(BEND_AMOUNT, Data::whole(HALF_STEP_CENTS))]);
    assert!(half.energy_above(HALF_STEP_UP) > half.energy_above(WHOLE_STEP_UP));
}

#[test]
fn a_step_marked_bend_rises_within_the_guitars_bend_time() {
    let rising = |milliseconds: i64| {
        let set = marked_song(&[BEND as i64], &[(BEND_TIME, Data::whole(milliseconds))]);
        let rising = exported_after_start(&set, (RISING_FROM, RISING_TO));
        rising.energy_above(WHOLE_STEP_UP) / rising.energy_above(0.0)
    };
    let (quick, slow) = (rising(QUICK_BEND), rising(SLOW_BEND));
    assert!(quick > slow, "quick {quick} against slow {slow}");
}

/// The slot of a technique a Guitar's Keyswitch Map names.
fn slot_of(name: &str) -> i64 {
    let guitar = built_in(settings(&[(OSCILLATORS, settings(&[(TYPE, Data::text(NAME))]))]));
    slot_named(&guitar, name) as i64
}

/// One channel of a song's WAV export between two times after a note starts, in seconds: its first, or its second.
fn exported_after(set: &Setlist, note: usize, (from, to): (f64, f64)) -> Exported {
    let start = sent_techniques(set)[note].0;
    let first = sent_techniques(set)[0].0;
    exported_after_start(set, (start - first + from, start - first + to))
}

/// Whether two exports differ by more than rounding.
fn is_heard_apart(one: &Exported, other: &Exported) -> bool {
    let apart = one.samples.iter().zip(&other.samples).map(|(a, b)| (a - b).abs());
    apart.fold(0.0, f64::max) > LEAST_HEARD
}

#[test]
fn a_step_marked_legato_after_a_lower_one_is_hammered_on_softer_than_a_tap_in_the_wav_export() {
    let second = |marks: &[i64]| {
        let set = marked_steps(&[(DEGREE, &[]), (SECOND_DEGREE, marks)], &[]);
        exported_after(&set, 1, (0.0, ATTACK_SECONDS))
    };
    let (hammered, picked) = (second(&[slot_of(LEGATO)]), second(&[]));
    assert!(is_heard_apart(&hammered, &picked), "the marked step sounds as a picked one");
    let under = decibels(second(&[slot_of(TAP)]).highs(), hammered.highs());
    assert!(HAMMERED_UNDER_TAPPED.contains(&under), "the hammer-on is {under} dB under the tap");
}

#[test]
fn a_step_marked_tap_is_tapped_softer_in_the_wav_export() {
    let tapped = marked_song(&[slot_of(TAP)], &[]);
    let level = |set: &Setlist| {
        let attack = exported_after(set, 0, (0.0, ATTACK_SECONDS));
        attack.samples.iter().map(|sample| sample * sample).sum::<f64>()
    };
    let softer = decibels(level(&marked_song(&[], &[])), level(&tapped));
    assert!(softer >= TAPPED_DECIBELS, "the tapped attack is only {softer} dB softer");
}

#[test]
fn steps_marked_harmonic_and_squeal_sound_their_written_pitch_as_harmonics_in_the_wav_export() {
    for (name, degree, string_below) in
        [(HARMONIC, HARMONIC_DEGREE, OPEN_D_BELOW), (SQUEAL, SQUEAL_DEGREE, FRET_BELOW)]
    {
        let marked = exported_after(&marked_steps(&[(degree, &[slot_of(name)])], &[]), 0, RINGING);
        let plain = exported_after(&marked_steps(&[(degree, &[])], &[]), 0, RINGING);
        assert!(is_heard_apart(&marked, &plain), "{name} sounds as the fretted note");
        let written = marked.energy_above(semitones_of(degree));
        let string = marked.energy_above(string_below);
        let left = decibels(written, string);
        assert!(left >= LEFT_DECIBELS, "{name}: its string's own pitch is only {left} dB under it");
    }
}

/// The pitches of every note of MIDI files, read back.
fn pitches_in(files: &[(String, Vec<u8>)]) -> Vec<i64> {
    let read = |(_, bytes): &(String, Vec<u8>)| read_midi(bytes).expect("the file reads back");
    let parts: Vec<_> = files.iter().map(read).flat_map(|contents| contents.parts).collect();
    parts.iter().flat_map(|part| &part.notes).map(|note| note.pitch).collect()
}

/// The MIDI keys of every note of the Live set, read back.
fn keys_in_live_set(grid: &ExportedSong) -> Vec<i64> {
    let xml = live_set(grid, DEFAULT_TEMPLATE).expect("the set writes");
    let text = String::from_utf8(xml).expect("the set is text");
    let set = llamatron_exporters::xml::parse(&text).expect("the set reads back");
    let mut found = Vec::new();
    set.each(&mut found);
    let keys = found.iter().filter(|element| element.tag == "MidiKey");
    keys.filter_map(|element| Rational::parse_whole(element.get("Value")?).ok()).collect()
}

/// A Guitar step marked Palm mute, whose keyswitch is MIDI note 0 in the Guitar's Keyswitch Map, sends no keyswitch note
/// live, whatever route the track takes, and writes no note 0 in the MIDI file, the stems, the clip files or the Live
/// set, since only the Guitar reads it as Palm mute (4371, 4373 A).
#[test]
fn a_guitar_step_marked_palm_mute_sends_and_exports_no_keyswitch_note() {
    let grid = rendered(&marked_song(&[PALM_MUTE as i64], &[]));
    let palm_mute = PALM_MUTE as i64;
    let clip = grid.rows[0].clip_of(exported_track_id(&grid, test_names::LEAD)).expect("a clip");
    let switches = keyswitch_events(clip, Rational::whole(1));
    assert!(switches.iter().any(|note| note.midi_number == palm_mute), "the clip has the note");
    let track = exported_track_id(&grid, test_names::LEAD);
    let timeline = song_timeline(&grid, &[(track, midi_device())]).expect("the timeline");
    assert!(!timeline.is_empty(), "the step's note is sent");
    assert!(timeline.iter().all(|event| !event.switch), "no keyswitch is sent live");
    let mut files = vec![song_file(&grid, SONG, SongFileKind::Plain).expect("the MIDI file")];
    files.extend(stems(&grid, SONG).expect("the stems"));
    files.extend(clip_tree(&grid, SONG).expect("the clip files"));
    let exported = pitches_in(&files);
    assert!(!exported.is_empty(), "the step's note is exported");
    assert!(!exported.contains(&palm_mute), "{exported:?}");
    assert!(!keys_in_live_set(&grid).contains(&palm_mute), "the Live set");
}
