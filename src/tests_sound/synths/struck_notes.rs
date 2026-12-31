// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Notes struck while the last one sounds make no click, whatever they change at once: on every type of oscillators,
//! envelope and filter, in the one voice of a synth, in the oldest of its busy voices and through a filter its notes
//! share.

use libtest_mimic::Trial;
use llamatron_backend::constants::wire::event::NOTE_OFF;
use llamatron_backend::engine::EngineEvent;
use llamatron_core::data::Data;
use llamatron_synthesis::constants::file_format::{FilterSharingWords, SoundWords};
use llamatron_synthesis::constants::spec::{self, ENVELOPES, MATRIX, OSCILLATORS};
use llamatron_synthesis::synth::matrix::Source;
use llamatron_synthesis::synth::note_details::NoteMarks;
use llamatron_synthesis::synth::oscillators::REGISTRY;
use llamatron_synthesis::synth::sound::offered_types;
use llamatron_tests_sound::item_test::{test, test_of_each};
use llamatron_tests_sound::sounds::{list, source_word};
use llamatron_tests_sound::synth_playing::{
    engine_of, instrument, rendered, route, sent_details, sound, struck, text, typed, whole, CHUNK,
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

/// The tests of this file, that of a note struck over another one for each sound.
pub(super) fn tests() -> Vec<Trial> {
    let mut tests =
        test_of_each(struck_sounds(), StruckSound::name, a_note_struck_over_another_makes_no_click);
    tests.push(test(a_gate_struck_again_opens_the_amp_with_no_click));
    tests
}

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

/// The types a tried sound is made of and the route of its Mod Matrix, by its Source and Destination, or none.
#[derive(Clone, Copy)]
struct StruckSound {
    oscillators: &'static str,
    envelope: &'static str,
    filter: &'static str,
    route: Option<(&'static str, &'static str)>,
}

/// One saw through an ADSR and a Ladder, with no route.
const PLAIN: StruckSound = StruckSound {
    oscillators: spec::BASIC,
    envelope: spec::ADSR,
    filter: spec::LADDER,
    route: None,
};

impl StruckSound {
    fn name(&self) -> String {
        let StruckSound { oscillators, envelope, filter, route } = self;
        let routed = route.map(|(source, destination)| format!(" {source} to {destination}"));
        format!("{oscillators} {envelope} {filter}{}", routed.unwrap_or_default())
    }

    /// The sound's data, with the voices and the filter that what a note is struck over needs.
    fn data(&self, over: StruckOver) -> Data {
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
        let routed = |(source, destination)| route(source, destination, ROUTED_AMOUNT);
        sound(&[
            (spec::VOLUME, whole(UNDER_THE_LIMITER)),
            (spec::VOICES, whole(over.voices())),
            (spec::FILTER_SHARING, text(over.sharing())),
            (OSCILLATORS, oscillators),
            (ENVELOPES, list(vec![typed(self.envelope); ENVELOPES_TRIED])),
            (SoundWords::FILTER, filter),
            (MATRIX, list(self.route.map(routed).into_iter().collect())),
        ])
    }
}

/// What a sound plays of a first note at a velocity and, struck over it at a sample, a second at another; the first
/// alone where none is struck.
fn played(made: &Data, over: StruckOver, first: f64, second: Option<(usize, f64)>) -> Vec<f64> {
    let played = instrument(made.clone());
    let mut engine = engine_of(&played);
    let note = |pitch: f64, velocity: f64, sample: usize| EngineEvent {
        velocity,
        sample: sample as i64,
        details: sent_details(&played, pitch, NoteMarks::default()),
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

/// Every sound tried, each once: each type of oscillators that plays voices, each type of envelope and of filter, and
/// each route from what a struck note changes at once to the filter or the level.
fn struck_sounds() -> Vec<StruckSound> {
    let types = REGISTRY.iter().filter(|entry| entry.plays.has_voices());
    let of_oscillators = types.map(|entry| StruckSound { oscillators: entry.name, ..PLAIN });
    let envelopes = offered_types(spec::ENV1).into_iter().map(|(envelope, _)| envelope);
    let of_envelopes = envelopes
        .filter(|envelope| *envelope != PLAIN.envelope)
        .map(|envelope| StruckSound { envelope, ..PLAIN });
    let filters = offered_types(SoundWords::FILTER).into_iter().map(|(filter, _)| filter);
    let of_filters = filters
        .filter(|filter| *filter != PLAIN.filter)
        .map(|filter| StruckSound { filter, ..PLAIN });
    let sources = [Source::Velocity, Source::Random, Source::Lfo(0)].map(source_word);
    let destinations = [spec::CUTOFF, spec::RESONANCE, spec::AMP];
    let routes = sources.into_iter().flat_map(|from| destinations.map(|to| (from, to)));
    let of_routes = routes.map(|route| StruckSound { route: Some(route), ..PLAIN });
    of_oscillators.chain(of_envelopes).chain(of_filters).chain(of_routes).collect()
}

/// What clicks where a sound's second note is struck over something, louder than the first, softer or alike.
fn clicks(tried: &StruckSound, over: StruckOver) -> Vec<String> {
    let made = tried.data(over);
    let alone = played(&made, over, SOFT, None);
    let loudest = alone.iter().fold(0.0, |most: f64, sample| most.max(sample.abs()));
    assert!(loudest > LEAST_HEARD, "{over:?}: the first note is not heard: {loudest}");
    PAIRS
        .iter()
        .map(|pair| (pair, most_at_once(&made, over, *pair)))
        .filter(|(_, share)| *share > over.most_at_once())
        .map(|(pair, share)| format!("{over:?} {pair:?}: {share:.3}"))
        .collect()
}

/// A note struck while another sounds, at another velocity or the same, makes no click.
fn a_note_struck_over_another_makes_no_click(tried: &StruckSound) {
    let clicks: Vec<String> =
        StruckOver::ALL.into_iter().flat_map(|over| clicks(tried, over)).collect();
    assert!(clicks.is_empty(), "{clicks:#?}");
}

/// Where the note's gate opens the Amp, To Amp being off, a note struck in a sounding voice opens it from where the last
/// note's was.
fn a_gate_struck_again_opens_the_amp_with_no_click() {
    for over in [StruckOver::OneVoice, StruckOver::OldestVoice] {
        let mut made = PLAIN.data(over);
        made.set(spec::DISCONNECT_AMP, Data::Bool(true));
        let share = most_at_once(&made, over, ALIKE);
        assert!(share < MOST_AT_ONCE, "{over:?}: {share:.3}");
    }
}
