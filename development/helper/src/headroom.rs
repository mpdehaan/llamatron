// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How much of the audio thread's time the built-in synths take: every engine, filter, LFO shape, the Snail, the Mod
//! Matrix with every slot routed and every effect, each alone on a plain sound, and then the costliest of each kind
//! together. Each sound is built as the Instrument page writes it and played by the engine the audio thread runs, in
//! blocks of a fixed size, every block timed; a block's budget is how long its frames last at the rate. The report
//! gives each sound's share of a block for one voice, and how many instruments of it, each playing all its voices, fit
//! before all but a hundredth of the blocks pass the budget.

use std::time::Instant;

use llamatron_backend::constants::wire::event::{NOTE_OFF, NOTE_ON};
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_engine::units;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::{
    FileLayout, InstrumentWords, SoundEngineWords,
};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::file_format::{LfoWords, SoundWords};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{EFFECT, LFOS, OSCILLATORS};
use llamatron_synthesis::dsp::{MILLISECONDS_A_SECOND, PERCENT};
use llamatron_synthesis::effects::EFFECT_BLOCKS;
use llamatron_synthesis::synth::matrix::offered::offered;
use llamatron_synthesis::synth::matrix::{Source, MATRIX_SLOTS};
use llamatron_synthesis::synth::modulators::LFO_COUNT;
use llamatron_synthesis::synth::note_details::NoteDetails;
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::oscillators::speech::{LineFit, SaidLine};
use llamatron_synthesis::synth::sound::settings::{MAX_VOICES, VOICES};

use crate::constants::commands::SAID_LINE;
use crate::constants::subcommands::{EFFECTS_TABLE, OSCILLATORS_TABLE};

/// The rates tried: CD audio's and the usual sound card's.
const RATES: [f64; 2] = [44_100.0, 48_000.0];
/// The frames of one block, as the audio thread asks for them.
const BLOCK_FRAMES: usize = 128;
/// Each voice's scale run: the major scale's half steps above its first note, each note's length, and how many runs.
const MAJOR_STEPS: [f64; 8] = [0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0, 12.0];
const NOTE_SECONDS: f64 = 0.04;
const RUNS: usize = 1;
/// The step by which the count of instruments grows until one does not fit, and the halving after.
const DOUBLING: usize = 2;
/// The share of blocks faster than the one the count is decided by.
const NEARLY_SLOWEST_SHARE: f64 = 0.99;
/// The most instruments tried, past which a sound is reported as fitting more.
const MOST_INSTRUMENTS: usize = 256;
/// How many runs a cost is the middle of, and how many come first, untimed, while the processor speeds up.
const REPEATS: usize = 5;
const WARMING_RUNS: usize = 20;
const NANOSECONDS: f64 = 1_000_000_000.0;
/// The first note's pitch and the step between the voices' pitches, so that no two voices play one note.
const LOWEST_PITCH: f64 = 36.0;
const PITCH_STEP: f64 = 5.0;
const VELOCITY: f64 = 0.8;
const MICROSECONDS: f64 = 1_000_000.0;
/// The drums' first note, which a sound of a normal role ignores.
const DRUMS_FROM: i64 = 36;
const LFO_RATE: i128 = 5;
/// The destinations every slot of the matrix moves, which work a voice harder each sample than a level does.
const ROUTED_DESTINATIONS: [&str; 6] = [
    spec::CUTOFF,
    spec::PITCH,
    spec::RESONANCE,
    spec::PULSE_WIDTH,
    spec::DETUNE,
    spec::AMP,
];

/// One sound tried: what it is, and its settings as the Instrument page writes them.
struct Trial {
    name: String,
    sound: Data,
}

/// A trial's block times: the mean, the time only a hundredth of the blocks passed, and the slowest, in seconds.
struct Timing {
    mean: f64,
    nearly_slowest: f64,
    slowest: f64,
}

/// What a trial measured at a rate: its block times with one instrument, how many instruments fit, and how many voices
/// each played.
struct TrialMeasurement {
    one: Timing,
    fitting: usize,
    voices: usize,
}

/// A map of settings.
fn settings(pairs: &[(&str, Data)]) -> Data {
    Data::Map(
        pairs
            .iter()
            .map(|(key, value)| (Data::text(key), value.clone()))
            .collect(),
    )
}

/// A plain sound of a type of oscillators, every voice playable.
fn plain(kind: &str) -> Vec<(&'static str, Data)> {
    vec![
        (OSCILLATORS, settings(&[(spec::TYPE, Data::text(kind))])),
        (SoundWords::VOICES, Data::Whole(MAX_VOICES.into())),
    ]
}

/// A filter of a type at full Resonance and Drive.
fn filter(kind: &str) -> Data {
    settings(&[
        (spec::TYPE, Data::text(kind)),
        (spec::RESONANCE, Data::Whole(units::PERCENT)),
        (spec::DRIVE, Data::Whole(units::PERCENT)),
    ])
}

/// An LFO slot running a shape, or the Snail.
fn lfo(shape: &str) -> Data {
    if shape == spec::SNAIL {
        return settings(&[(spec::TYPE, Data::text(spec::SNAIL))]);
    }
    settings(&[
        (LfoWords::ON, Data::Bool(true)),
        (spec::SHAPE, Data::text(shape)),
        (spec::RATE, Data::Whole(LFO_RATE)),
    ])
}

/// Every slot of the matrix routed at full amount, each LFO slot a source and every destination moved.
fn every_route() -> Data {
    let lfos = offered()
        .sources
        .iter()
        .filter(|offer| matches!(offer.what, Source::Lfo(_)));
    let sources: Vec<&str> = lfos
        .map(|offer| offer.word.as_str())
        .chain([spec::ENV2, spec::ENV3])
        .collect();
    let routes = (0..MATRIX_SLOTS as usize)
        .map(|slot| {
            settings(&[
                (spec::SOURCE, Data::text(sources[slot % sources.len()])),
                (spec::VIA, Data::text(spec::NONE)),
                (
                    spec::DESTINATION,
                    Data::text(ROUTED_DESTINATIONS[slot % ROUTED_DESTINATIONS.len()]),
                ),
                (spec::AMOUNT, Data::Whole(units::PERCENT)),
            ])
        })
        .collect();
    Data::List(routes)
}

/// Every LFO slot running a shape, each routed by every_route.
fn every_lfo(shape: &str) -> Data {
    Data::List((0..LFO_COUNT).map(|_| lfo(shape)).collect())
}

/// An effect in every block.
fn every_effect(effect: &str) -> Data {
    let block = settings(&[(EFFECT, Data::text(effect))]);
    Data::List((0..EFFECT_BLOCKS).map(|_| block.clone()).collect())
}

/// The trials of each kind alone: every engine, every filter, every LFO shape and the Snail with the matrix routed, the
/// matrix routed alone, and every effect.
fn component_trials() -> Vec<(&'static str, Trial)> {
    let mut trials = Vec::new();
    let normal = oscillators::REGISTRY
        .iter()
        .map(|entry| entry.name)
        .filter(|name| oscillators::is_taken(name, oscillators::Suitability::Any));
    for engine in normal {
        let sound = settings(&plain(engine));
        trials.push((
            OSCILLATORS,
            Trial {
                name: engine.to_string(),
                sound,
            },
        ));
    }
    let filters = llamatron_synthesis::synth::filters::REGISTRY
        .iter()
        .map(|entry| entry.name);
    for kind in filters {
        let mut pairs = plain(spec::BASIC);
        pairs.push((SoundWords::FILTER, filter(kind)));
        trials.push((
            SoundWords::FILTER,
            Trial {
                name: kind.to_string(),
                sound: settings(&pairs),
            },
        ));
    }
    let shapes = llamatron_synthesis::synth::modulators::SHAPES
        .iter()
        .map(|shape| shape.name);
    for shape in shapes.chain([spec::SNAIL]) {
        let mut pairs = plain(spec::BASIC);
        pairs.push((LFOS, every_lfo(shape)));
        pairs.push((spec::MATRIX, every_route()));
        trials.push((
            LFOS,
            Trial {
                name: shape.to_string(),
                sound: settings(&pairs),
            },
        ));
    }
    let mut routed = plain(spec::BASIC);
    routed.push((spec::MATRIX, every_route()));
    trials.push((
        spec::MATRIX,
        Trial {
            name: spec::MATRIX.to_string(),
            sound: settings(&routed),
        },
    ));
    let effects = llamatron_synthesis::effects::REGISTRY
        .iter()
        .map(|entry| entry.name);
    for effect in effects {
        let mut pairs = plain(spec::BASIC);
        pairs.push((spec::EFFECTS, every_effect(effect)));
        trials.push((
            spec::EFFECTS,
            Trial {
                name: effect.to_string(),
                sound: settings(&pairs),
            },
        ));
    }
    trials
}

/// The instrument a sound is played by, as the Instrument page makes it, or why the sound is no instrument.
fn instrument_of(sound: &Data) -> Result<Instrument, String> {
    let instrument = settings(&[
        (FileLayout::NAME, Data::text(crate::constants::edits::TRIED)),
        (
            InstrumentWords::SOUND_ENGINE,
            Data::text(SoundEngineWords::BUILT_IN),
        ),
        (InstrumentWords::SOUND, sound.clone()),
    ]);
    Instrument::from_data(&instrument).map_err(|problem| problem.error.into_message())
}

/// The place of the line every measured note says among the lines its sound holds: the first.
const SAID_LINE_PLACE: u16 = 0;

/// The compiled patch of a sound, as playback sends it to the backend, or why the sound is no instrument.
fn patch_of(sound: &Data, rate: f64) -> Result<Patch, String> {
    let words = vec![SAID_LINE.to_string()];
    let given = llamatron_playback::sound_spec::SetGiven {
        drums_from: DRUMS_FROM,
        words,
        effect_blocks: None,
    };
    let spec = llamatron_playback::sound_spec::synth_spec(&instrument_of(sound)?, given)
        .map_err(ValueError::into_message)?;
    Ok(Patch::compiled(&spec, rate))
}

/// How many voices a sound plays at once: its Voices, its oscillators' own where it sets none, and one for a type that
/// plays only one.
fn voices_of(sound: &Data) -> Result<usize, String> {
    let played = Sound::of(&instrument_of(sound)?);
    let kind = played.part_type(OSCILLATORS);
    if oscillators::plays(&kind) == oscillators::Polyphony::OneVoice {
        return Ok(1);
    }
    let voices = played.synth().get(&VOICES);
    Ok(voices.clamp(1, MAX_VOICES) as usize)
}

/// The notes one voice of an instrument plays, on and off, up and down the scale from the voice's own pitch, each
/// note a given number of samples long, in the order they sound and not yet numbered.
fn voice_events(instrument: usize, voice: usize, note_samples: i64) -> Vec<EngineEvent> {
    let base = LOWEST_PITCH + PITCH_STEP * voice as f64;
    let mut events = Vec::new();
    for (place, step) in run().enumerate() {
        let start = place as i64 * note_samples;
        for (sample, kind) in [(start, NOTE_ON), (start + note_samples - 1, NOTE_OFF)] {
            let note = |words_line: Option<SaidLine>| EngineEvent {
                sample,
                order: 0,
                kind,
                instrument,
                pitch: base + step,
                velocity: VELOCITY,
                hit: None,
                details: NoteDetails {
                    words_line,
                    ..NoteDetails::default()
                },
            };
            // Each note also starts the line, which only a speech synth says, the note then steering its pitch.
            if kind == NOTE_ON {
                let length = Rational::whole(1);
                events.push(note(Some(SaidLine {
                    line: SAID_LINE_PLACE,
                    length,
                    fit: LineFit::Squeezed,
                })));
            }
            events.push(note(None));
        }
    }
    events
}

/// Play instruments of a sound, each voice running up and down a scale, every voice sounding at once, and return a
/// block's mean, nearly slowest and slowest time, in seconds.
fn played(sound: &Data, instruments: usize, rate: f64) -> Result<Timing, String> {
    let mut engine = AudioEngine::new(rate, None);
    let note_samples = (NOTE_SECONDS * rate) as i64;
    let voices = voices_of(sound)?;
    let mut order = 0;
    for instrument in 0..instruments {
        engine.set_instrument(instrument, Box::new(patch_of(sound, rate)?));
        for voice in 0..voices {
            for event in voice_events(instrument, voice, note_samples) {
                order += 1;
                engine.schedule(EngineEvent { order, ..event });
            }
        }
    }
    let blocks = (run().count() as i64 * note_samples) as usize / BLOCK_FRAMES;
    let (mut left, mut right) = (vec![0.0; BLOCK_FRAMES], vec![0.0; BLOCK_FRAMES]);
    let mut times = Vec::with_capacity(blocks);
    for block in 0..blocks {
        let began = Instant::now();
        engine.render((block * BLOCK_FRAMES) as i64, &mut left, &mut right);
        times.push(began.elapsed().as_secs_f64());
    }
    let mean = times.iter().sum::<f64>() / blocks.max(1) as f64;
    times.sort_by(f64::total_cmp);
    let nearly_slowest = times
        .get(
            ((times.len() as f64 * NEARLY_SLOWEST_SHARE) as usize)
                .min(times.len().saturating_sub(1)),
        )
        .copied()
        .unwrap_or(0.0);
    let slowest = times.last().copied().unwrap_or(0.0);
    Ok(Timing {
        mean,
        nearly_slowest,
        slowest,
    })
}

/// The half steps of the scale run each voice plays: up an octave of the major scale and back down, twice.
fn run() -> impl Iterator<Item = f64> {
    let mut once = MAJOR_STEPS.to_vec();
    once.extend(MAJOR_STEPS.iter().rev());
    std::iter::repeat_n(once, RUNS).flatten()
}

/// How many instruments of a sound fit before the block slower than all but a hundredth passes the budget, so that one
/// interruption of the operating system does not decide it, found by doubling and then halving, and its times with
/// one instrument.
fn measured(sound: &Data, rate: f64) -> Result<TrialMeasurement, String> {
    let budget = BLOCK_FRAMES as f64 / rate;
    let one = played(sound, 1, rate)?;
    let fits = |instruments: usize| -> Result<bool, String> {
        Ok(played(sound, instruments, rate)?.nearly_slowest <= budget)
    };
    let (mut fitting, mut failing) = (0, MOST_INSTRUMENTS + 1);
    let mut tried = 1;
    while tried <= MOST_INSTRUMENTS {
        if !fits(tried)? {
            failing = tried;
            break;
        }
        fitting = tried;
        tried *= DOUBLING;
    }
    while failing - fitting > 1 {
        let middle = (fitting + failing) / DOUBLING;
        if fits(middle)? {
            fitting = middle;
        } else {
            failing = middle;
        }
    }
    Ok(TrialMeasurement {
        one,
        fitting: fitting.min(MOST_INSTRUMENTS),
        voices: voices_of(sound)?,
    })
}

/// The report's line for one sound.
fn line(name: &str, held: &TrialMeasurement, rate: f64) -> String {
    let budget = BLOCK_FRAMES as f64 / rate;
    let per_voice = held.one.mean / held.voices as f64;
    let more = if held.fitting >= MOST_INSTRUMENTS {
        "+"
    } else {
        ""
    };
    format!(
        "  {name:<34} {:>7.1} µs a voice  {:>5.2}% of a block a voice  blocks of {} voices: 99th {:>6.1} µs, slowest {:>6.1} µs  fits {:>3}{more} instruments ({:>4}{more} voices)",
        per_voice * MICROSECONDS,
        per_voice / budget * PERCENT,
        held.voices,
        held.one.nearly_slowest * MICROSECONDS,
        held.one.slowest * MICROSECONDS,
        held.fitting,
        held.fitting * held.voices,
    )
}

/// The costliest sound of each kind, by its mean time with one instrument.
fn costliest<'a>(costs: &'a [(&'static str, String, f64)], kind: &str) -> Option<&'a str> {
    costs
        .iter()
        .filter(|(found, _, _)| *found == kind)
        .max_by(|one, other| one.2.total_cmp(&other.2))
        .map(|(_, name, _)| name.as_str())
}

/// How much a report measures: the costliest of each kind found from one instrument of every component, or every
/// component's count too, which takes minutes rather than seconds.
#[derive(Clone, Copy, PartialEq)]
enum Breadth {
    CostliestOnly,
    EveryComponent,
}

/// The first argument that is no word of the report's and no rate, which would have been passed over.
pub(crate) fn unknown_argument(arguments: &[String]) -> Option<&String> {
    let words = [EFFECTS_TABLE, OSCILLATORS_TABLE, generators::ALL];
    let is_known = |argument: &str| words.contains(&argument) || Rational::parse(argument).is_ok();
    arguments.iter().find(|argument| !is_known(argument))
}

/// Print the report at each rate asked for, or both: the costliest of each kind found from one instrument of every
/// component, then the worst combination's count; with everything asked for, every component's count too.
pub(crate) fn report(arguments: &[String]) {
    let breadth = if arguments.iter().any(|argument| argument == generators::ALL) {
        Breadth::EveryComponent
    } else {
        Breadth::CostliestOnly
    };
    let asked: Vec<f64> = arguments
        .iter()
        .filter_map(|argument| Rational::parse(argument).ok().map(|rate| rate.to_float()))
        .collect();
    let rates = if asked.is_empty() {
        RATES.to_vec()
    } else {
        asked
    };
    let is_asked = |word: &str| arguments.iter().any(|argument| argument == word);
    if is_asked(EFFECTS_TABLE) || is_asked(OSCILLATORS_TABLE) {
        for rate in rates {
            println!(
                "at {} Hz, a block of {BLOCK_FRAMES} frames lasts {:.2} ms",
                rate,
                BLOCK_FRAMES as f64 / rate * MILLISECONDS_A_SECOND
            );
            if is_asked(EFFECTS_TABLE) {
                report_effect_costs(rate);
            }
            if is_asked(OSCILLATORS_TABLE) {
                report_oscillator_costs(rate);
            }
        }
        return;
    }
    for rate in rates {
        println!(
            "at {} Hz, a block of {BLOCK_FRAMES} frames lasts {:.2} ms",
            rate,
            BLOCK_FRAMES as f64 / rate * MILLISECONDS_A_SECOND
        );
        let costs = component_costs(rate, breadth);
        report_worst(&costs, rate);
        report_oscillators(&costs, rate);
    }
}

/// One instrument's mean block time, the middle of several runs, so that one run's interruptions do not decide it.
fn steady_mean(sound: &Data, rate: f64) -> Result<f64, String> {
    let mut means = Vec::with_capacity(REPEATS);
    for _ in 0..REPEATS {
        means.push(played(sound, 1, rate)?.mean);
    }
    means.sort_by(f64::total_cmp);
    Ok(means[REPEATS / DOUBLING])
}

/// How much longer one sound's block takes than another's: the middle of the differences of runs taken in turn, so that
/// the processor's speed, which rises as it warms and falls as it tires, weighs on both alike.
fn steady_difference(base: &Data, with: &Data, rate: f64) -> Result<f64, String> {
    let mut differences = Vec::with_capacity(REPEATS);
    for _ in 0..REPEATS {
        let without = played(base, 1, rate)?.mean;
        differences.push(played(with, 1, rate)?.mean - without);
    }
    differences.sort_by(f64::total_cmp);
    Ok(differences[REPEATS / DOUBLING])
}

/// Run a sound long enough for the processor to reach its working speed before anything is timed.
fn warm_up(sound: &Data, rate: f64) -> Result<(), String> {
    for _ in 0..WARMING_RUNS {
        played(sound, 1, rate)?;
    }
    Ok(())
}

/// One line of a cost table: a sound's own cost of a block, a sample's share of it, the block's share, and how many
/// such costs one core works out in a block.
fn cost_line(name: &str, seconds: f64, rate: f64) -> String {
    let budget = BLOCK_FRAMES as f64 / rate;
    let on_one_core = if seconds > 0.0 {
        (budget / seconds) as usize
    } else {
        0
    };
    format!(
        "  {name:<30} {:>8.1} µs a block {:>8.1} ns a sample {:>6.2}% of a block  {:>5} on one core",
        seconds * MICROSECONDS,
        seconds / BLOCK_FRAMES as f64 * NANOSECONDS,
        seconds / budget * PERCENT,
        on_one_core,
    )
}

/// Print every effect's own cost, alone in one block of a one-voice Basic instrument, less the instrument without it,
/// costliest first: how effects compare and how many may stack.
fn report_effect_costs(rate: f64) {
    let plain_voice = vec![
        (SoundWords::VOICES, Data::Whole(1)),
        (
            SoundWords::FILTER,
            settings(&[(spec::TYPE, Data::text(spec::NONE))]),
        ),
    ];
    let base_sound = settings(&plain_voice);
    let base = warm_up(&base_sound, rate).and_then(|()| steady_mean(&base_sound, rate));
    match base {
        Ok(base) => println!("{}", cost_line("(Basic, one voice, no filter)", base, rate)),
        Err(problem) => {
            println!("  {problem}");
            return;
        }
    }
    let mut costs = Vec::new();
    for entry in llamatron_synthesis::effects::REGISTRY {
        let mut pairs = plain_voice.clone();
        let block = settings(&[(EFFECT, Data::text(entry.name))]);
        pairs.push((spec::EFFECTS, Data::List(vec![block])));
        match steady_difference(&base_sound, &settings(&pairs), rate) {
            Ok(cost) => costs.push((entry.name.to_string(), cost)),
            Err(problem) => println!("  {}: {problem}", entry.name),
        }
    }
    print_costs(
        costs,
        llamatron_synthesis::effects::reverb1::constants::NAME,
        rate,
    );
}

/// Print a table of costs, costliest first, each also as a multiple of a reference's, which holds far better from run
/// to run than the times themselves, since the processor's speed moves them all together.
fn print_costs(mut costs: Vec<(String, f64)>, reference: &str, rate: f64) {
    costs.sort_by(|one, other| other.1.total_cmp(&one.1));
    let measure = costs
        .iter()
        .find(|(name, _)| *name == reference)
        .map_or(0.0, |(_, cost)| *cost);
    for (name, cost) in &costs {
        let times = if measure > 0.0 { cost / measure } else { 0.0 };
        println!(
            "{}  {times:>5.2} × {reference}",
            cost_line(name, *cost, rate)
        );
    }
}

/// A sound at one voice with no filter and no effect.
fn one_plain_voice(mut sound: Data) -> Data {
    sound.set(SoundWords::VOICES, Data::Whole(1));
    sound.set(
        SoundWords::FILTER,
        settings(&[(spec::TYPE, Data::text(spec::NONE))]),
    );
    sound.set(spec::EFFECTS, Data::List(Vec::new()));
    sound
}

/// Print every type of oscillators' cost at one voice, with no filter and no effect, costliest first: a voice's whole
/// cost, its envelopes and Amp included, which is mostly its oscillators; each type at its defaults, and at each of
/// its presets after its plain sound, as a mode or a setting a preset chooses may cost more.
fn report_oscillator_costs(rate: f64) {
    let warming = settings(&[]);
    if let Err(problem) = warm_up(&warming, rate) {
        println!("  {problem}");
        return;
    }
    let mut costs = Vec::new();
    let kinds = oscillators::REGISTRY
        .iter()
        .filter(|entry| entry.plays.has_voices())
        .map(|entry| entry.name);
    for kind in kinds {
        let defaults = settings(&[(OSCILLATORS, settings(&[(spec::TYPE, Data::text(kind))]))]);
        let presets = oscillators::presets(kind).iter().skip(1);
        let named = presets.map(|preset| (format!("{kind}: {}", preset.name()), preset.to_data()));
        for (name, sound) in std::iter::once((kind.to_string(), defaults)).chain(named) {
            match steady_mean(&one_plain_voice(sound), rate) {
                Ok(mean) => costs.push((name, mean)),
                Err(problem) => println!("  {name}: {problem}"),
            }
        }
    }
    print_costs(costs, spec::BASIC, rate);
}

/// Print the count of every type of oscillators that plays voices, each at its own Voices, with the costliest effect in
/// every block: how many instruments fit as people start them, at the effects' worst.
fn report_oscillators(costs: &[(&'static str, String, f64)], rate: f64) {
    let effect = costliest(costs, spec::EFFECTS).unwrap_or(spec::NONE);
    let kinds = oscillators::REGISTRY
        .iter()
        .filter(|entry| entry.plays.has_voices())
        .map(|entry| entry.name);
    for kind in kinds {
        let pairs = [
            (OSCILLATORS, settings(&[(spec::TYPE, Data::text(kind))])),
            (spec::EFFECTS, every_effect(effect)),
        ];
        let name = format!("oscillators: {kind}+{effect}");
        match measured(&settings(&pairs), rate) {
            Ok(held) => println!("{}", line(&name, &held, rate)),
            Err(problem) => println!("  {name}: {problem}"),
        }
    }
}

/// Each component's mean time with one instrument at a rate, printing every component's count where asked.
fn component_costs(rate: f64, breadth: Breadth) -> Vec<(&'static str, String, f64)> {
    let mut costs = Vec::new();
    for (kind, trial) in component_trials() {
        let name = format!("{kind}: {}", trial.name);
        if breadth == Breadth::EveryComponent {
            match measured(&trial.sound, rate) {
                Ok(held) => {
                    println!("{}", line(&name, &held, rate));
                    costs.push((kind, trial.name, held.one.mean));
                }
                Err(problem) => println!("  {name}: {problem}"),
            }
            continue;
        }
        match played(&trial.sound, 1, rate) {
            Ok(one) => costs.push((kind, trial.name, one.mean)),
            Err(problem) => println!("  {name}: {problem}"),
        }
    }
    costs
}

/// Print the count of the worst combination: the costliest engine, filter, LFO shape and effect together, with every
/// Mod Matrix route.
fn report_worst(costs: &[(&'static str, String, f64)], rate: f64) {
    let worst_of = |kind: &str, otherwise: &'static str| {
        costliest(costs, kind).unwrap_or(otherwise).to_string()
    };
    let engine = worst_of(OSCILLATORS, spec::BASIC);
    let filter_kind = worst_of(SoundWords::FILTER, spec::NONE);
    let shape = worst_of(LFOS, spec::SNAIL);
    let effect = worst_of(spec::EFFECTS, spec::NONE);
    let mut pairs = plain(&engine);
    pairs.push((SoundWords::FILTER, filter(&filter_kind)));
    pairs.push((LFOS, every_lfo(&shape)));
    pairs.push((spec::MATRIX, every_route()));
    pairs.push((spec::EFFECTS, every_effect(&effect)));
    let name = format!("worst: {engine}+{filter_kind}+{shape}+{effect}");
    match measured(&settings(&pairs), rate) {
        Ok(worst) => println!("{}", line(&name, &worst, rate)),
        Err(problem) => println!("  {name}: {problem}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mistyped_word_is_told_apart_from_the_reports_words_and_a_rate() {
        let given = |words: &[&str]| {
            words
                .iter()
                .map(|word| word.to_string())
                .collect::<Vec<_>>()
        };
        let (mistyped, rate) = ("efects", 48000);
        let rate = rate.to_string();
        assert_eq!(
            unknown_argument(&given(&[EFFECTS_TABLE, generators::ALL, &rate])),
            None
        );
        let found = unknown_argument(&given(&[&rate, mistyped])).cloned();
        assert_eq!(found.as_deref(), Some(mistyped));
    }
}
