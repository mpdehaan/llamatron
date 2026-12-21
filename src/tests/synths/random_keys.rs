// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Keys pressed at random on a MIDI keyboard, fast, overlapping, repeated and at every velocity, as the engine plays
//! them on every oscillator, filter and amp type: the sound plays the same in chunks as one sample at a time, and never
//! jumps from one sample to the next by a click.

use llamatron_backend::constants::wire::event::{
    CONTROL, NOTE_OFF, NOTE_ON, TEMPO_COARSE, TEMPO_FINE,
};
use llamatron_backend::constants::wire::{TEMPO_TENTHS, VALUE_PART};
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_math::constants::units::PAIR;
use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_synthesis::constants::file_format::{FilterSharingWords, SoundWords};
use llamatron_synthesis::constants::spec::{self, ENVELOPES, FILTER_SHARING, LFOS, OSCILLATORS};
use llamatron_synthesis::synth::oscillators::{self, Suitability};
use llamatron_synthesis::synth::{amp, filters};
use llamatron_tests::sounds::{list, sent_spec};

use crate::synths::testing::{instrument, route, sound, text, typed, whole, CHUNK, RATE};

/// How long the keys are played, in chunks, how many keys are pressed, and in how many chunks from the start, so that
/// the last rings out.
const CHUNKS: usize = 200;
const KEYS: usize = 32;
const PRESSED_CHUNKS: usize = 150;

/// The keys' pitches, how long each is held, in samples, and their velocities.
const LOWEST_PITCH: i128 = 36;
const HIGHEST_PITCH: i128 = 84;
const SHORTEST_HELD: i128 = 48;
const LONGEST_HELD: i128 = 24000;
const SOFTEST: i128 = 1;
const LOUDEST: i128 = 127;

/// The seed of the keys pressed.
const KEYS_SEED: i128 = 7;

/// The seed of the mod wheel's and the tempo's moves, how many of each, the mod wheel's place among the CCs and a
/// CC's highest value, and the tempos moved between, in quarter notes a minute.
const MOVES_SEED: i128 = 11;
const MOVES: usize = 24;
const MOD_WHEEL: f64 = 1.0;
const MAX_CC: i128 = 127;
const SLOWEST_TEMPO: i128 = 60;
const FASTEST_TEMPO: i128 = 180;

/// The envelopes' count, every one of which is a Vactrol in the patches that use them.
const ENVELOPE_COUNT: usize = 3;

/// The instruments' Volume, in percent, low enough that the output's limiter, which looks a chunk ahead and so
/// plays a chunk's peaks as the chunk's size has them, never acts.
const UNDER_THE_LIMITER: i128 = 25;

/// How far apart the keys played in chunks and one sample at a time may be, sample by sample: the rounding of the
/// float arithmetic, a millionth of full scale.
const SAME_WITHIN: f32 = 1e-6;

/// A click: a jump from one sample to the next larger, by a thousandth of full scale (-60 dB), than any jump the same
/// keys make played one sample at a time, which never cuts a voice short at a chunk's edge.
const CLICK_ABOVE: f32 = 1e-3;

/// One patch of the walk: its name for a failure's message, its sound, and whether its keys sound from one tone source
/// they share, which plays in spans of its own.
struct WalkedPatch {
    name: String,
    sound: Data,
    shares_source: bool,
}

/// The types a walked patch is made of: its oscillators', its filter's and its amp's.
#[derive(Clone, Copy)]
struct PatchTypes {
    engine: &'static str,
    filter: &'static str,
    amp: &'static str,
}

/// Every oscillator type an instrument offers, with every filter type and every amp type, each at its defaults, and
/// again with every envelope a Vactrol.
fn every_patch() -> Vec<WalkedPatch> {
    let offered = |name: &&str| oscillators::is_taken(name, Suitability::Any);
    let mut patches = Vec::new();
    for engine in oscillators::REGISTRY.iter().map(|entry| entry.name).filter(offered) {
        for filter in filters::REGISTRY.iter().map(|entry| entry.name) {
            for amp in amp::REGISTRY.iter().map(|entry| entry.name) {
                patches.extend(with_and_without_vactrols(PatchTypes { engine, filter, amp }));
            }
        }
    }
    patches
}

/// A patch of three types at their defaults, and the same with every envelope a Vactrol.
fn with_and_without_vactrols(types: PatchTypes) -> Vec<WalkedPatch> {
    let PatchTypes { engine, filter, amp } = types;
    let shares_source = shares_source(engine);
    let patch = |vactrols: Option<Data>| {
        let mut pairs = vec![
            (OSCILLATORS, typed(engine)),
            (SoundWords::FILTER, typed(filter)),
            (spec::AMP, typed(amp)),
            (spec::VOLUME, whole(UNDER_THE_LIMITER)),
        ];
        let name = format!("{engine}, {filter}, {amp}, Vactrols {}", vactrols.is_some());
        pairs.extend(vactrols.map(|envelopes| (ENVELOPES, envelopes)));
        WalkedPatch { name, sound: sound(&pairs), shares_source }
    };
    let vactrols = list(vec![typed(spec::VACTROL); ENVELOPE_COUNT]);
    vec![patch(None), patch(Some(vactrols))]
}

/// An event for the first instrument at a sample: its kind, and its pitch and velocity, or a CC's number and value.
fn event(sample: i128, kind: i64, pitch: f64, velocity: f64) -> EngineEvent {
    EngineEvent { sample: sample as i64, order: 0, kind, instrument: 0, pitch, velocity, hit: None }
}

/// The keys pressed, each a note's start and end, in the order they come.
fn keys() -> Vec<EngineEvent> {
    let mut random = MersenneTwister::new(Seed::Whole(KEYS_SEED));
    let pressed = (PRESSED_CHUNKS * CHUNK) as i128;
    let mut events = Vec::new();
    for _ in 0..KEYS {
        let pitch = random.randint(LOWEST_PITCH, HIGHEST_PITCH) as f64;
        let start = random.randint(0, pressed);
        let held = random.randint(SHORTEST_HELD, LONGEST_HELD);
        let velocity = random.randint(SOFTEST, LOUDEST) as f64;
        events.push(event(start, NOTE_ON, pitch, velocity));
        events.push(event(start + held, NOTE_OFF, pitch, 0.0));
    }
    events.sort_by_key(|event| event.sample);
    events
}

/// The keys pressed with the mod wheel moved and the tempo changed between them at random samples.
fn keys_and_moves() -> Vec<EngineEvent> {
    let mut random = MersenneTwister::new(Seed::Whole(MOVES_SEED));
    let pressed = (PRESSED_CHUNKS * CHUNK) as i128;
    let mut events = keys();
    for _ in 0..MOVES {
        let wheel = random.randint(0, MAX_CC);
        events.push(event(random.randint(0, pressed), CONTROL, MOD_WHEEL, wheel as f64));
        let tenths = random.randint(SLOWEST_TEMPO, FASTEST_TEMPO) * TEMPO_TENTHS as i128;
        let at = random.randint(0, pressed);
        let (coarse, fine) = (tenths / VALUE_PART as i128, tenths % VALUE_PART as i128);
        events.push(event(at, TEMPO_COARSE, 0.0, coarse as f64));
        events.push(event(at, TEMPO_FINE, 0.0, fine as f64));
    }
    // Sorted stably and numbered in that order, so that a tempo's fine part comes after its coarse part.
    events.sort_by_key(|event| event.sample);
    for (order, event) in events.iter_mut().enumerate() {
        event.order = order as u64;
    }
    events
}

/// The left channel of events played on a sound by the engine in chunks of a size.
fn played(sound: &Data, events: Vec<EngineEvent>, size: usize) -> Vec<f32> {
    let mut engine = AudioEngine::new(RATE, None);
    let spec = sent_spec(&instrument(sound.clone()));
    engine.set_instrument(0, Box::new(Patch::compiled(&spec, RATE)));
    for event in events {
        engine.schedule(event);
    }
    let (mut left, mut right) = (vec![0.0; size], vec![0.0; size]);
    let mut out = Vec::with_capacity(CHUNKS * CHUNK);
    for chunk in 0..CHUNKS * CHUNK / size {
        engine.render((chunk * size) as i64, &mut left, &mut right);
        out.extend_from_slice(&left);
    }
    out
}

/// The keys played on a sound in the tests' chunks, and one sample at a time.
fn chunked_and_exact(sound: &Data) -> (Vec<f32>, Vec<f32>) {
    chunked_and_exact_of(sound, keys)
}

/// Events played on a sound in the tests' chunks, and one sample at a time.
fn chunked_and_exact_of(sound: &Data, events: fn() -> Vec<EngineEvent>) -> (Vec<f32>, Vec<f32>) {
    let one_sample = 1;
    (played(sound, events(), CHUNK), played(sound, events(), one_sample))
}

/// Whether an engine's keys sound from one tone source they share.
fn shares_source(engine: &str) -> bool {
    oscillators::compiled(&typed(engine), RATE).has_shared_source()
}

/// An engine's sound that every move reaches: a free LFO, one following the tempo and the mod wheel, each on the
/// cutoff of a ladder of each note's own.
fn moved_sound(engine: &str) -> Data {
    let (sweep, wheel) = (30, 30);
    let (free_lfo, synced_lfo, wheel_source) = ("lfo1", "lfo2", "cc1");
    let free = sound(&[(spec::ON, Data::Bool(true))]);
    let synced = sound(&[(spec::ON, Data::Bool(true)), (spec::SYNC, Data::Bool(true))]);
    sound(&[
        (OSCILLATORS, typed(engine)),
        (SoundWords::FILTER, typed(spec::LADDER)),
        (FILTER_SHARING, text(FilterSharingWords::PER_NOTE)),
        (spec::VOLUME, whole(UNDER_THE_LIMITER)),
        (LFOS, list(vec![free, synced])),
        (
            spec::MATRIX,
            list(vec![
                route(free_lfo, spec::CUTOFF, sweep),
                route(synced_lfo, spec::CUTOFF, sweep),
                route(wheel_source, spec::CUTOFF, wheel),
            ]),
        ),
    ])
}

/// Keys, the mod wheel and the tempo moved at random samples play the same in chunks as one sample at a time on every
/// engine a track takes whose keys do not share one tone source: a note let go, a CC and a tempo each take effect at
/// their own sample, as a note starting does, never from the start of the chunk they fall in.
#[test]
fn every_event_takes_effect_at_its_own_sample() {
    let taken = |name: &&str| oscillators::is_taken(name, Suitability::Any) && !shares_source(name);
    let mut failures = Vec::new();
    for engine in oscillators::REGISTRY.iter().map(|entry| entry.name).filter(taken) {
        let (chunked, exact) = chunked_and_exact_of(&moved_sound(engine), keys_and_moves);
        let difference = largest_difference(&chunked, &exact);
        if difference > SAME_WITHIN {
            failures.push(format!("{engine}: apart by {difference}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The largest difference between two playings, sample by sample.
fn largest_difference(one: &[f32], other: &[f32]) -> f32 {
    one.iter().zip(other).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max)
}

/// The largest jump of a playing from one sample to the next.
fn largest_jump(playing: &[f32]) -> f32 {
    playing.windows(PAIR).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f32::max)
}

/// What a test finds wrong with each patch it walks, the patches shared among threads: every failure, by the patch's
/// name.
fn failures_of(
    patches: &[WalkedPatch],
    wrong: impl Fn(&Data) -> Option<String> + Sync,
) -> Vec<String> {
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let share = patches.len().div_ceil(threads).max(1);
    let wrong = &wrong;
    std::thread::scope(|scope| {
        let workers: Vec<_> = patches
            .chunks(share)
            .map(|part| scope.spawn(move || failures_in(part, wrong)))
            .collect();
        workers.into_iter().flat_map(|worker| worker.join().expect("a walk's thread")).collect()
    })
}

/// What a test finds wrong with each patch of a share of the walk, by the patch's name.
fn failures_in(part: &[WalkedPatch], wrong: &impl Fn(&Data) -> Option<String>) -> Vec<String> {
    let found =
        |patch: &WalkedPatch| wrong(&patch.sound).map(|why| format!("{}: {why}", patch.name));
    part.iter().filter_map(found).collect()
}

/// Keys played in chunks sound exactly as the same keys played one sample at a time, a note that restrikes a voice or
/// takes one over included: the old voice sounds up to the note's sample, and the new one goes on from it there. An
/// engine whose keys share one tone source is held by the next test alone, since its sound depends on the chunk's size
/// from a fresh note's start on, whatever the keys do.
#[test]
fn random_keys_play_the_same_in_chunks_as_one_sample_at_a_time() {
    let patches: Vec<WalkedPatch> =
        every_patch().into_iter().filter(|patch| !patch.shares_source).collect();
    let failures = failures_of(&patches, |sound| {
        let (chunked, exact) = chunked_and_exact(sound);
        let difference = largest_difference(&chunked, &exact);
        (difference > SAME_WITHIN).then(|| format!("apart by {difference}"))
    });
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Keys played at random in chunks never click on any oscillator, filter and amp type, with any envelope: no jump from
/// one sample to the next is larger than the same keys make played one sample at a time, by more than CLICK_ABOVE.
#[test]
fn random_keys_never_click() {
    let failures = failures_of(&every_patch(), |sound| {
        let (chunked, exact) = chunked_and_exact(sound);
        let (jump, most) = (largest_jump(&chunked), largest_jump(&exact));
        (jump > most + CLICK_ABOVE)
            .then(|| format!("a jump of {jump} where one sample at a time {most}"))
    });
    assert!(failures.is_empty(), "{failures:#?}");
}
