// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every engine at its defaults plays every note of its suggested range evenly and in tune: each note a quarter second,
//! held to the largest level jump between neighboring notes, its middle tuning, the energy folded back under it and
//! the pitch limits. Run only by a landing (development/test_plan.yml), since it plays every note of every engine.

use libtest_mimic::Trial;
use llamatron_backend::instrument::patch::voice::{NoteStart, Voice};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::dsp::testing::note_readings::NoteSpectrum;
use llamatron_synthesis::dsp::testing::{decibels, rms};
use llamatron_synthesis::synth::note_details::NoteMarks;
use llamatron_synthesis::synth::oscillators::{
    self, frequency_of, Aliasing, OscillatorEntry, Tracking,
};
use llamatron_tests_sound::item_test::test_of_each;
use llamatron_tests_sound::sounds::sent_spec;
use llamatron_tests_sound::synth_playing::{
    first_note, instrument, placed_marks, sound, typed, CHUNK, RATE,
};

/// How long each note is played, in seconds, and the samples at its end it is read over, about a sixth of a second.
const NOTE_SECONDS: f64 = 0.25;
const READ_SAMPLES: usize = 8192;
/// The most a note's level may differ from its neighbor's, in decibels (3863 A), read over each two notes side by side.
const MOST_LEVEL_JUMP_DECIBELS: f64 = 3.0;
const NEIGHBORS: usize = 2;
/// The most an engine's middle tuning may stray, in cents, read over the notes from C2 to C8 (MIDI 36 to 108), where a
/// quarter second resolves a note's harmonics (3863 A).
const MOST_MIDDLE_CENTS: f64 = 5.0;
const TUNED_NOTES: std::ops::RangeInclusive<u8> = 36..=108;
/// The engines that suggest no range: the drums and Speech.
const WITHOUT_A_RANGE: [&str; 4] = [spec::DRUM, spec::KIT, spec::GLITCH_DRUM, spec::SPEECH];
/// The most energy that may fold back under a note, against the whole, in decibels, unless its aliasing is the
/// engine's own sound (3863 A).
const MOST_FOLDED_DECIBELS: f64 = -40.0;

/// The tests of this file, one for each engine.
pub(super) fn tests() -> Vec<Trial> {
    test_of_each(
        oscillators::REGISTRY.iter().collect(),
        |entry| entry.name.to_string(),
        every_engine_plays_every_note_of_its_suggested_range_evenly_and_in_tune,
    )
}

/// What one note of an engine reads: its number, its level in decibels of full scale, how far it stands from where it
/// belongs in cents, the energy folded under it, and its strongest frequency.
struct NoteReading {
    pitch: u8,
    level: f64,
    cents: Option<f64>,
    folded: Option<f64>,
    strongest_hertz: f64,
}

impl NoteReading {
    /// A note of an engine at its defaults, played a quarter second and read over its end; the energy folded under it
    /// read from the engine with its Filter slot empty.
    fn of(engine: &str, pitch: u8) -> NoteReading {
        let played = played_note(&at_defaults(engine), f64::from(pitch));
        let read = &played[played.len() - READ_SAMPLES..];
        let spectrum = NoteSpectrum::new(read, RATE);
        let hertz = frequency_of(f64::from(pitch));
        let unfiltered = played_note(&folding_read_from(engine), f64::from(pitch));
        let unfiltered_spectrum =
            NoteSpectrum::new(&unfiltered[unfiltered.len() - READ_SAMPLES..], RATE);
        NoteReading {
            pitch,
            level: decibels(rms(read)),
            cents: TUNED_NOTES.contains(&pitch).then(|| spectrum.cents_from(hertz)).flatten(),
            folded: unfiltered_spectrum.folded_decibels(hertz),
            strongest_hertz: spectrum.strongest_hertz(),
        }
    }
}

/// An engine's sound at its defaults.
fn at_defaults(engine: &str) -> Data {
    sound(&[(OSCILLATORS, typed(engine))])
}

/// The sound the energy folded under an engine's notes is read from: the engine at its defaults with its Filter slot
/// empty, since the limit holds the engine's own aliasing, and a filter that saturates turns the beats of detuned
/// oscillators into difference tones of its own (8101 A), which the filters' tests hold.
fn folding_read_from(engine: &str) -> Data {
    sound(&[(OSCILLATORS, typed(engine)), (SoundWords::FILTER, typed(spec::NONE))])
}

/// An engine's sound playing one note, held, for a quarter second.
fn played_note(played: &Data, pitch: f64) -> Vec<f32> {
    let playing = instrument(played.clone());
    let spec = sent_spec(&playing);
    let mut patch = Patch::compiled(&spec, RATE);
    let marks = placed_marks(&playing, pitch, NoteMarks::default());
    let mut voice = Voice::new(NoteStart { pitch, marks, ..first_note() });
    patch.begin(&mut voice);
    let end = (NOTE_SECONDS * RATE) as i64;
    let mut out = Vec::with_capacity(end as usize);
    let mut start = 0;
    while start < end {
        let frames = CHUNK.min((end - start) as usize);
        patch.ready(frames);
        patch.buffer[..frames].fill(0.0);
        patch.play(&mut voice, start, frames);
        patch.finish(frames);
        out.extend_from_slice(&patch.buffer[..frames]);
        start += frames as i64;
    }
    out
}

/// What an engine's notes measure past the limits, each a line; none where it keeps to them all.
fn failures(entry: &OscillatorEntry) -> Vec<String> {
    let Some(range) = suggested_range(entry) else {
        return Vec::new();
    };
    let notes: Vec<NoteReading> = range.map(|pitch| NoteReading::of(entry.name, pitch)).collect();
    let name = entry.name;
    let mut failures: Vec<String> =
        level_jumps(&notes).into_iter().map(|line| format!("{name}: {line}")).collect();
    if is_tuning_held(entry) {
        failures.extend(middle_tuning(&notes).map(|line| format!("{name}: {line}")));
    }
    if is_folding_held(entry) {
        failures.extend(folded(&notes).into_iter().map(|line| format!("{name}: {line}")));
    }
    failures.extend(outside_pitch_limits(&notes).into_iter().map(|line| format!("{name}: {line}")));
    failures
}

/// The suggested range of an engine's oscillators at their defaults.
fn suggested_range(entry: &OscillatorEntry) -> Option<std::ops::RangeInclusive<u8>> {
    (entry.suggested_range)(&typed(entry.name))
}

/// Whether an engine's middle tuning is held: where its tracking is not its own sound.
fn is_tuning_held(entry: &OscillatorEntry) -> bool {
    entry.tracking == Tracking::Exact
}

/// Whether the energy folded under an engine's notes is held: where its aliasing is not its own sound.
fn is_folding_held(entry: &OscillatorEntry) -> bool {
    entry.aliasing == Aliasing::Avoided
}

/// Each pair of neighboring notes whose levels differ by more than 3 dB.
fn level_jumps(notes: &[NoteReading]) -> Vec<String> {
    notes
        .windows(NEIGHBORS)
        .filter(|pair| (pair[1].level - pair[0].level).abs() > MOST_LEVEL_JUMP_DECIBELS)
        .map(|pair| {
            format!(
                "notes {} to {}: level {:.1} to {:.1} dB",
                pair[0].pitch, pair[1].pitch, pair[0].level, pair[1].level
            )
        })
        .collect()
}

/// The middle of how far the notes stand from where they belong, in cents, where it strays more than 5 cents.
fn middle_tuning(notes: &[NoteReading]) -> Option<String> {
    let mut strayed: Vec<f64> = notes.iter().filter_map(|note| note.cents.map(f64::abs)).collect();
    strayed.sort_by(f64::total_cmp);
    let middle = *strayed.get(strayed.len() / 2)?;
    (middle > MOST_MIDDLE_CENTS).then(|| format!("middle tuning {middle:.1} cents"))
}

/// Each note with more energy folded under it than -40 dB of the whole.
fn folded(notes: &[NoteReading]) -> Vec<String> {
    notes
        .iter()
        .filter_map(|note| {
            note.folded
                .filter(|folded| *folded > MOST_FOLDED_DECIBELS)
                .map(|folded| (note.pitch, folded))
        })
        .map(|(pitch, folded)| format!("note {pitch}: {folded:.1} dB folded under it"))
        .collect()
}

/// Each note whose strongest frequency lies outside the pitch limits every oscillator is held to, about 8 Hz and
/// 20 kHz.
fn outside_pitch_limits(notes: &[NoteReading]) -> Vec<String> {
    let (lowest, highest) = (frequency_of(f64::MIN), frequency_of(f64::MAX));
    notes
        .iter()
        .filter(|note| note.strongest_hertz < lowest || note.strongest_hertz > highest)
        .map(|note| format!("note {}: strongest at {:.1} Hz", note.pitch, note.strongest_hertz))
        .collect()
}

/// Every engine, walked from its registry, at its defaults, plays every note of its suggested range a quarter second
/// each: no two neighboring notes more than 3 dB apart in level, its middle tuning within 5 cents over C2 to C8 unless
/// its tracking is its own sound, nothing folded back under a note louder than -40 dB of the whole, read with its
/// Filter slot empty, unless its aliasing is its own sound, and every note's strongest frequency within the pitch
/// limits.
fn every_engine_plays_every_note_of_its_suggested_range_evenly_and_in_tune(
    entry: &&'static OscillatorEntry,
) {
    let has_range = suggested_range(entry).is_some();
    assert_ne!(has_range, WITHOUT_A_RANGE.contains(&entry.name), "whether it has a range to walk");
    let failures = failures(entry);
    assert!(failures.is_empty(), "{} failures: {failures:#?}", failures.len());
}
