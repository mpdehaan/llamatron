// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Keys pressed at random on a MIDI keyboard, fast, overlapping, repeated and at every velocity, as the engine plays
//! them on each oscillator, filter and amp type: the sound plays the same worked out in spans as one sample at a time,
//! and never jumps from one sample to the next by a click.

use libtest_mimic::Trial;
use llamatron_backend::constants::wire::event::{
    CONTROL, NOTE_OFF, NOTE_ON, TEMPO_COARSE, TEMPO_FINE,
};
use llamatron_backend::constants::wire::{TEMPO_TENTHS, VALUE_PART};
use llamatron_backend::engine::EngineEvent;
use llamatron_core::data::Data;
use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_synthesis::constants::file_format::{FilterSharingWords, SoundWords};
use llamatron_synthesis::constants::spec::{self, ENVELOPES, FILTER_SHARING, LFOS, OSCILLATORS};
use llamatron_synthesis::dsp::testing::{largest_jump, CLICK_ABOVE};
use llamatron_synthesis::synth::note_details::NoteDetails;
use llamatron_synthesis::synth::oscillators::{self, Suitability};
use llamatron_synthesis::synth::{amp, filters};
use llamatron_tests_sound::item_test::test_of_each;
use llamatron_tests_sound::sounds::list;
use llamatron_tests_sound::synth_playing::{
    largest_difference, played_in_spans, route, shares_source, sound, text, typed, whole, CHUNK,
    ONE_SAMPLE, SAME_WITHIN, UNDER_THE_LIMITER,
};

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

/// How far the largest jump of an engine whose keys share one tone source may be over the one sample at a time's,
/// as a share of it, besides a click's margin: its waveform in spans is another, a little higher or lower at its edges.
/// Set from Stringy through the Growl filter at its starts, which needs 0.14 beside the margin.
const SHARED_SOURCE_APART: f32 = 0.15;

/// How many envelopes a sound has.
const ENVELOPE_COUNT: usize = 3;

/// The tests of this file, one for each engine that the moves are played on and one for each patch.
pub(super) fn tests() -> Vec<Trial> {
    let taken = |name: &&str| oscillators::is_taken(name, Suitability::Any) && !shares_source(name);
    let engines = oscillators::REGISTRY.iter().map(|entry| entry.name).filter(taken);
    let mut tests = test_of_each(
        engines.collect(),
        |engine| engine.to_string(),
        every_event_takes_effect_at_its_own_sample,
    );
    tests.extend(test_of_each(
        every_patch(),
        |patch| patch.name.clone(),
        random_keys_play_the_same_in_spans_as_one_sample_at_a_time_and_never_click,
    ));
    tests
}

/// One patch of the walk: its name, its sound, and whether its keys sound from one tone source they share, which plays
/// in spans of its own.
struct WalkedPatch {
    name: String,
    sound: Data,
    shares_source: bool,
}

/// The types a walked patch is made of: its oscillators', its filter's, its amp's, and the one that all its envelopes
/// are, or none where they are its oscillators' own.
#[derive(Clone, Copy)]
struct PatchTypes {
    engine: &'static str,
    filter: &'static str,
    amp: &'static str,
    envelopes: Option<&'static str>,
}

/// The types of the parts not tried in a patch: Basic with no filter through the Clean amp.
const PLAIN: PatchTypes = PatchTypes {
    engine: spec::BASIC,
    filter: filters::NO_FILTER,
    amp: spec::CLEAN,
    envelopes: None,
};

impl PatchTypes {
    /// The types' names, those of its envelopes where the patch gives them.
    fn name(self) -> String {
        let PatchTypes { engine, filter, amp, envelopes } = self;
        let given = [Some(engine), Some(filter), Some(amp), envelopes].into_iter().flatten();
        given.collect::<Vec<_>>().join(" ")
    }
}

impl WalkedPatch {
    /// The patch of some types, each at its defaults.
    fn from_types(types: PatchTypes) -> WalkedPatch {
        let mut pairs = vec![
            (OSCILLATORS, typed(types.engine)),
            (SoundWords::FILTER, typed(types.filter)),
            (spec::AMP, typed(types.amp)),
            (spec::VOLUME, whole(UNDER_THE_LIMITER)),
        ];
        let all_of = |kind| list(vec![typed(kind); ENVELOPE_COUNT]);
        pairs.extend(types.envelopes.map(|kind| (ENVELOPES, all_of(kind))));
        WalkedPatch {
            name: types.name(),
            sound: sound(&pairs),
            shares_source: shares_source(types.engine),
        }
    }
}

/// Every oscillator type an instrument offers, every filter type, every amp type and the envelopes as Vactrols, each
/// tried once with the plain types of the other parts; the plain types together are tried once, as Basic's patch.
fn every_patch() -> Vec<WalkedPatch> {
    let offered = |name: &&str| oscillators::is_taken(name, Suitability::Any);
    let engines = oscillators::REGISTRY.iter().map(|entry| entry.name).filter(offered);
    let filters = filters::REGISTRY.iter().map(|entry| entry.name);
    let amps = amp::REGISTRY.iter().map(|entry| entry.name);
    let of_engines = engines.map(|engine| PatchTypes { engine, ..PLAIN });
    let of_filters = filters
        .filter(|filter| *filter != PLAIN.filter)
        .map(|filter| PatchTypes { filter, ..PLAIN });
    let of_amps = amps.filter(|amp| *amp != PLAIN.amp).map(|amp| PatchTypes { amp, ..PLAIN });
    let of_vactrols = [PatchTypes { envelopes: Some(spec::VACTROL), ..PLAIN }];
    let types = of_engines.chain(of_filters).chain(of_amps).chain(of_vactrols);
    types.map(WalkedPatch::from_types).collect()
}

/// An event for the first instrument at a sample: its kind, and its pitch and velocity, or a CC's number and value.
fn event(sample: i128, kind: i64, pitch: f64, velocity: f64) -> EngineEvent {
    EngineEvent {
        sample: sample as i64,
        order: 0,
        kind,
        instrument: 0,
        pitch,
        velocity,
        hit: None,
        lands_before: 0,
        details: NoteDetails::default(),
    }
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

/// Events played on a sound worked out in spans as long as the tests' chunks, and one sample at a time.
fn in_spans_and_exact(sound: &Data, events: fn() -> Vec<EngineEvent>) -> (Vec<f32>, Vec<f32>) {
    let samples = CHUNKS * CHUNK;
    (
        played_in_spans(sound, events(), CHUNK, samples),
        played_in_spans(sound, events(), ONE_SAMPLE, samples),
    )
}

/// An engine's sound that every move reaches: a free LFO, one following the tempo and the mod wheel, each on the
/// cutoff of a ladder each note has of its own or the notes share; a shared ladder is resonant, so that it rings on
/// after the notes, and the free LFO also moves the pitch, so that the table's band moves with it.
fn moved_sound(engine: &str, sharing: &str) -> Data {
    let (sweep, wheel, vibrato, resonance) = (30, 30, 30, 90);
    let (free_lfo, synced_lfo, wheel_source) = ("lfo1", "lfo2", "cc1");
    let free = sound(&[(spec::ON, Data::Bool(true))]);
    let synced = sound(&[(spec::ON, Data::Bool(true)), (spec::SYNC, Data::Bool(true))]);
    let mut routes = vec![
        route(free_lfo, spec::CUTOFF, sweep),
        route(synced_lfo, spec::CUTOFF, sweep),
        route(wheel_source, spec::CUTOFF, wheel),
    ];
    let mut ladder = typed(spec::LADDER);
    if sharing == FilterSharingWords::SHARED {
        routes.push(route(free_lfo, spec::PITCH, vibrato));
        ladder = sound(&[(spec::TYPE, text(spec::LADDER)), (spec::RESONANCE, whole(resonance))]);
    }
    sound(&[
        (OSCILLATORS, typed(engine)),
        (SoundWords::FILTER, ladder),
        (FILTER_SHARING, text(sharing)),
        (spec::VOLUME, whole(UNDER_THE_LIMITER)),
        (LFOS, list(vec![free, synced])),
        (spec::MATRIX, list(routes)),
    ])
}

/// Keys, the mod wheel and the tempo moved at random samples play the same in spans as one sample at a time on every
/// engine a track takes whose keys do not share one tone source, through a ladder of each note's own and through one
/// the notes share with an LFO on the pitch: a note let go, a CC and a tempo each take effect at their own sample, as a
/// note starting does, never from the start of the span they fall in; a shared filter rings on through spans where
/// no voice sounds; and the table's band moves at the same samples however the spans are cut.
fn every_event_takes_effect_at_its_own_sample(engine: &&'static str) {
    for sharing in [FilterSharingWords::PER_NOTE, FilterSharingWords::SHARED] {
        let (in_spans, exact) = in_spans_and_exact(&moved_sound(engine, sharing), keys_and_moves);
        let difference = largest_difference(&in_spans, &exact);
        assert!(difference <= SAME_WITHIN, "{engine}, {sharing}: apart by {difference}");
    }
}

/// How far a patch's keys sound apart in spans from one sample at a time, where that is further than SAME_WITHIN. An
/// engine whose keys share one tone source is never compared, since its sound depends on the span's length from a fresh
/// note's start on, whatever the keys do.
fn difference_in_spans(patch: &WalkedPatch, in_spans: &[f32], exact: &[f32]) -> Option<String> {
    let difference = largest_difference(in_spans, exact);
    (!patch.shares_source && difference > SAME_WITHIN)
        .then(|| format!("not the same in spans: apart by {difference}"))
}

/// A patch's largest jump from one sample to the next in spans, where it is a click: larger than the same keys make
/// worked out one sample at a time, by more than CLICK_ABOVE. An engine whose keys share one tone source plays a
/// different waveform in spans, so that an absolute margin cannot tell a click from it: its jump in spans may also stand
/// a share over the one sample at a time's (7862 A).
fn click_in_spans(patch: &WalkedPatch, in_spans: &[f32], exact: &[f32]) -> Option<String> {
    let (jump, most) = (largest_jump(in_spans), largest_jump(exact));
    let waveform_apart = if patch.shares_source { SHARED_SOURCE_APART * most } else { 0.0 };
    (jump > most + waveform_apart + CLICK_ABOVE)
        .then(|| format!("a click: a jump of {jump} where one sample at a time {most}"))
}

/// Keys played at random in spans sound exactly as the same keys worked out one sample at a time, a note that restrikes a
/// voice or takes one over included (the old voice sounds up to the note's sample, and the new one goes on from it
/// there), and never click, on each oscillator, filter and amp type and with the envelopes as Vactrols, each tried once
/// with plain types for the other parts; an engine whose keys share one tone source is checked for clicks alone. Each
/// patch is played once for both, and a failure names which of the two it is.
fn random_keys_play_the_same_in_spans_as_one_sample_at_a_time_and_never_click(patch: &WalkedPatch) {
    let (in_spans, exact) = in_spans_and_exact(&patch.sound, keys);
    let difference = difference_in_spans(patch, &in_spans, &exact);
    let click = click_in_spans(patch, &in_spans, &exact);
    let failures: Vec<String> = [difference, click].into_iter().flatten().collect();
    assert!(failures.is_empty(), "{}: {failures:#?}", patch.name);
}
