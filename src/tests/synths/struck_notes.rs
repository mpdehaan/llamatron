// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Notes struck while the last one sounds make no click, whatever they change at once: on every type of oscillators,
//! envelope and filter, in the one voice of a synth, in the oldest of its busy voices and through a filter its notes
//! share.

use llamatron_backend::constants::wire::event::NOTE_OFF;
use llamatron_backend::engine::EngineEvent;
use llamatron_core::data::Data;
use llamatron_math::Rational;
use llamatron_synthesis::constants::file_format::{FilterSharingWords, SoundWords};
use llamatron_synthesis::constants::spec::{self, ENVELOPES, MATRIX, OSCILLATORS};
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_synthesis::synth::matrix::Source;
use llamatron_synthesis::synth::note_details::{NoteDetails, NoteMarks};
use llamatron_synthesis::synth::oscillators::speech::{LineFit, SaidLine};
use llamatron_synthesis::synth::oscillators::{Suitability, REGISTRY};
use llamatron_synthesis::synth::sound::offered_types;
use llamatron_tests::sounds::{list, source_word};

use crate::synths::testing::{
    engine_of, instrument, placed_marks, rendered, route, sound, struck, text, typed, whole, CHUNK,
    PITCH, UNDER_THE_LIMITER,
};

/// The sample the second note is first struck at, how many moments it is tried at and how far apart they are, so that
/// one falls where the wave stands away from its middle; and how long after it the sounds are compared.
const FIRST_STRIKE: usize = 9600;
const MOMENTS: usize = 8;
const MOMENTS_APART: usize = 53;
const AFTER_STRIKE: usize = 480;
/// The samples from the first a struck note changes that a jump falls in.
const JUMP_SAMPLES: usize = 4;
/// The most of what a struck note changes in 10 ms that it may change from one sample to the next as it is struck: a
/// change at once makes a tenth to a half of it, and through a filter the notes share, which rounds it, a fortieth.
const MOST_AT_ONCE: f64 = 0.06;
const MOST_AT_ONCE_SHARED: f64 = 0.02;
/// The least a struck note must change to be compared, as a share of full scale.
const LEAST_CHANGED: f64 = 1e-5;
/// A difference smaller than this is the rounding of the samples.
const ROUNDING: f64 = 1e-7;
/// A soft and a loud note's velocities, and how far over the first of two notes the second stands, in half steps.
const SOFT: f64 = 67.0;
const LOUD: f64 = 97.0;
const FIFTH: f64 = 7.0;
const CUTOFF_HERTZ: i128 = 900;
const RESONANCE_PERCENT: i128 = 40;
const ROUTED_AMOUNT: i128 = 40;
const ENVELOPES_TRIED: usize = 3;
const BUSY_VOICES: i128 = 2;
/// The least the loudest sample of a first note must reach, so that no trial compares silence.
const LEAST_HEARD: f64 = 1e-3;

/// What a second note is struck over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StruckOver {
    /// The one voice, whose note ends as the next starts.
    OneVoice,
    /// The older of two busy voices.
    OldestVoice,
    /// A held note, through the filter the two share.
    SharedFilter,
}

impl StruckOver {
    const ALL: [StruckOver; 3] =
        [StruckOver::OneVoice, StruckOver::OldestVoice, StruckOver::SharedFilter];

    fn voices(self) -> i128 {
        if self == StruckOver::OneVoice {
            1
        } else {
            BUSY_VOICES
        }
    }

    fn sharing(self) -> &'static str {
        if self == StruckOver::SharedFilter {
            FilterSharingWords::SHARED
        } else {
            FilterSharingWords::PER_NOTE
        }
    }

    fn most_at_once(self) -> f64 {
        if self == StruckOver::SharedFilter {
            MOST_AT_ONCE_SHARED
        } else {
            MOST_AT_ONCE
        }
    }
}

/// Two notes of a trial, a second struck over a first, and what the sound is compared with: the same with a second
/// note of another velocity, or, with none, the first note alone.
#[derive(Clone, Copy, Debug)]
struct StruckPair {
    first: f64,
    second: f64,
    against: Option<f64>,
}

/// A second note louder than the first and one softer, each against one alike; and one alike, against none struck.
const PAIRS: [StruckPair; 3] = [
    StruckPair { first: SOFT, second: LOUD, against: Some(SOFT) },
    StruckPair { first: LOUD, second: SOFT, against: Some(LOUD) },
    ALIKE,
];
const ALIKE: StruckPair = StruckPair { first: SOFT, second: SOFT, against: None };

/// The types a trial's sound is made of, the routes of its Mod Matrix and what its second note is struck over.
#[derive(Clone)]
struct StruckTrial {
    oscillators: &'static str,
    envelope: &'static str,
    filter: &'static str,
    routes: Vec<Data>,
    over: StruckOver,
}

impl StruckTrial {
    /// One saw through an ADSR and a Ladder, with no route.
    fn plain(over: StruckOver) -> StruckTrial {
        StruckTrial {
            oscillators: spec::BASIC,
            envelope: spec::ADSR,
            filter: spec::LADDER,
            routes: Vec::new(),
            over,
        }
    }

    fn name(&self) -> String {
        let StruckTrial { oscillators, envelope, filter, routes, over } = self;
        format!("{oscillators}, {envelope}, {filter}, {routes:?}, {over:?}")
    }

    fn sound(&self) -> Data {
        let mut oscillators = typed(self.oscillators);
        if self.oscillators == spec::SPEECH {
            oscillators.set(spec::NOTE_TRIGGER, Data::Bool(true));
        }
        let filter = sound(&[
            (spec::TYPE, text(self.filter)),
            (spec::CUTOFF, whole(CUTOFF_HERTZ)),
            (spec::RESONANCE, whole(RESONANCE_PERCENT)),
            (spec::ENV_AMOUNT, whole(0)),
        ]);
        sound(&[
            (spec::VOLUME, whole(UNDER_THE_LIMITER)),
            (spec::VOICES, whole(self.over.voices())),
            (spec::FILTER_SHARING, text(self.over.sharing())),
            (OSCILLATORS, oscillators),
            (ENVELOPES, list(vec![typed(self.envelope); ENVELOPES_TRIED])),
            (SoundWords::FILTER, filter),
            (MATRIX, list(self.routes.clone())),
        ])
    }
}

/// What a note of a pitch carries to a sound: the word it says to a speech synth, and its place on a sound that plays
/// in lanes.
fn details_for(made: &Data, pitch: f64) -> NoteDetails {
    let is_speech =
        made.get(OSCILLATORS).and_then(|part| part.get(spec::TYPE)) == Some(&text(spec::SPEECH));
    let word = SaidLine { line: 0, length: Rational::from(1), fit: LineFit::Natural };
    let marks = placed_marks(&instrument(made.clone()), pitch, NoteMarks::default());
    NoteDetails { words_line: is_speech.then_some(word), marks }
}

/// What a sound plays of a first note at a velocity and, struck over it at a sample, a second at another; the first
/// alone where none is struck.
fn played(made: &Data, over: StruckOver, first: f64, second: Option<(usize, f64)>) -> Vec<f64> {
    let mut engine = engine_of(&instrument(made.clone()));
    let note = |pitch: f64, velocity: f64, sample: usize| EngineEvent {
        velocity,
        sample: sample as i64,
        details: details_for(made, pitch),
        ..struck(pitch)
    };
    engine.schedule(note(PITCH, first, 0));
    if over == StruckOver::OldestVoice {
        engine.schedule(note(PITCH + FIFTH, first, 1));
    }
    if let Some((sample, velocity)) = second {
        if over == StruckOver::OneVoice {
            engine.schedule(EngineEvent { kind: NOTE_OFF, ..note(PITCH, first, sample) });
        }
        engine.schedule(note(PITCH, velocity, sample));
    }
    let end = FIRST_STRIKE + MOMENTS * MOMENTS_APART + AFTER_STRIKE + CHUNK;
    rendered(&mut engine, end as i64).0.into_iter().map(f64::from).collect()
}

/// How much of what sets two playings apart in 10 ms comes from one sample to the next as they part, or None where they
/// are as good as alike.
fn share_at_once(one: &[f64], other: &[f64]) -> Option<f64> {
    let apart: Vec<f64> = one.iter().zip(other).map(|(a, b)| a - b).collect();
    let parted = apart.iter().position(|sample| sample.abs() > ROUNDING)?.max(1);
    let steps = (parted..parted + JUMP_SAMPLES).map(|at| (apart[at] - apart[at - 1]).abs());
    let after = &apart[parted..apart.len().min(parted + AFTER_STRIKE)];
    let grown = after.iter().fold(0.0, |most: f64, sample| most.max(sample.abs()));
    (grown > LEAST_CHANGED).then(|| steps.fold(0.0, f64::max) / grown)
}

/// The most a pair's second note changes at once over the moments it is tried at, the first note alone, which is the same
/// at every moment, played once.
fn most_at_once(made: &Data, over: StruckOver, pair: StruckPair) -> f64 {
    let alone = pair.against.is_none().then(|| played(made, over, pair.first, None));
    let moments = (0..MOMENTS).map(|moment| FIRST_STRIKE + moment * MOMENTS_APART);
    let shares = moments.filter_map(|sample| {
        let playing = |velocity: f64| played(made, over, pair.first, Some((sample, velocity)));
        let compared = pair.against.map(playing).or_else(|| alone.clone())?;
        share_at_once(&playing(pair.second), &compared)
    });
    shares.fold(0.0, f64::max)
}

/// No trial's second note makes a jump, louder than the first, softer or alike, and every trial's first is heard.
fn assert_no_click(trials: &[StruckTrial]) {
    let failures = map_on_threads(trials, |trial| {
        let made = trial.sound();
        let alone = played(&made, trial.over, SOFT, None);
        let loudest = alone.iter().fold(0.0, |most: f64, sample| most.max(sample.abs()));
        assert!(loudest > LEAST_HEARD, "{} is not heard: {loudest}", trial.name());
        PAIRS
            .iter()
            .map(|pair| (pair, most_at_once(&made, trial.over, *pair)))
            .filter(|(_, share)| *share > trial.over.most_at_once())
            .map(|(pair, share)| format!("{} {pair:?}: {share:.3}", trial.name()))
            .collect()
    });
    let failures: Vec<String> = failures.into_iter().flat_map(|each: Vec<String>| each).collect();
    assert!(failures.is_empty(), "{} click: {failures:#?}", failures.len());
}

/// A trial of each change over each thing a note is struck over.
fn over_each(change: impl Fn(StruckTrial) -> StruckTrial) -> impl Iterator<Item = StruckTrial> {
    StruckOver::ALL.map(|over| change(StruckTrial::plain(over))).into_iter()
}

/// On every type of oscillators that plays voices, a note struck while another sounds, at another velocity or the same,
/// makes no click.
#[test]
fn a_note_struck_over_another_makes_no_click_on_any_oscillators() {
    let types = REGISTRY.iter().filter(|entry| entry.plays.has_voices());
    let trials: Vec<StruckTrial> = types
        .flat_map(|entry| over_each(|plain| StruckTrial { oscillators: entry.name, ..plain }))
        .collect();
    assert_no_click(&trials);
}

/// Nor through any type of envelope or of filter.
#[test]
fn a_note_struck_over_another_makes_no_click_through_any_envelope_or_filter() {
    let envelopes = offered_types(spec::ENV1, Suitability::Any);
    let filters = offered_types(SoundWords::FILTER, Suitability::Any);
    let mut trials: Vec<StruckTrial> = Vec::new();
    for (envelope, _) in envelopes {
        trials.extend(over_each(|plain| StruckTrial { envelope, ..plain }));
    }
    for (filter, _) in filters {
        trials.extend(over_each(|plain| StruckTrial { filter, ..plain }));
    }
    assert_no_click(&trials);
}

/// Nor through a route from what a struck note changes at once to the filter or the level.
#[test]
fn what_a_struck_note_changes_in_the_mod_matrix_makes_no_click() {
    let sources = [Source::Velocity, Source::Random, Source::Lfo(0)];
    let destinations = [spec::CUTOFF, spec::RESONANCE, spec::AMP];
    let trials: Vec<StruckTrial> = sources
        .into_iter()
        .flat_map(|source| destinations.map(|to| route(source_word(source), to, ROUTED_AMOUNT)))
        .flat_map(|routed| {
            over_each(move |plain| StruckTrial { routes: vec![routed.clone()], ..plain })
        })
        .collect();
    assert_no_click(&trials);
}

/// Where the note's gate opens the Amp, To Amp being off, a note struck in a sounding voice opens it from where the last
/// note's stood.
#[test]
fn a_gate_struck_again_opens_the_amp_with_no_click() {
    for over in [StruckOver::OneVoice, StruckOver::OldestVoice] {
        let mut made = StruckTrial::plain(over).sound();
        made.set(spec::DISCONNECT_AMP, Data::Bool(true));
        let share = most_at_once(&made, over, ALIKE);
        assert!(share < MOST_AT_ONCE, "{over:?}: {share:.3}");
    }
}
