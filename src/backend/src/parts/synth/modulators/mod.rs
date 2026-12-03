// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The LFOs: an instrument has four, each a shape, a rate in hertz, whether a note starts its cycle again and whether each
//! scene does; their values over a chunk are worked out once before the voices read them. An LFO+ may also fade in after
//! each note, which each voice applies by its own age, and may follow the song's tempo, its cycle a division of the beat.
//! A Mod Matrix slot may move an LFO's rate by an LFO, another or itself: those routes are the bank's, read a sample at a
//! time as the LFOs advance. A slot may hold a Snail in place of an LFO (`snail`), its nine outputs worked out over the
//! chunk as the LFOs' are, its weightings moved by the bank's own sources.

pub mod lfo;
pub mod names;
pub mod snail;
#[cfg(test)]
mod tests;
pub mod texts;

use std::f64::consts::PI;

use llamatron_names::{characters, spec};
use rmpv::Value;

use self::snail::{Snail, OUTPUT_COUNT, WEIGHTED_COUNT};
use crate::dsp::blep::{blep, naive_triangle, sine, JUMP};
use crate::dsp::{Random, SECONDS_A_MINUTE};
use crate::engine::{FIRST_TEMPO, MOST_FRAMES};
use crate::parts::synth::matrix::{BankRoute, BankSource, RateRoute, WeightRoute};
use crate::parts::synth::speeds as speed;
use crate::parts::{Part, Setting};
use crate::protocol::values::{is_on, number, word};
use crate::registry::{self, Named};

/// Smoothstep's coefficients, 3x² - 2x³; and half a cycle, where the square falls.
const SMOOTHSTEP_THREE: f64 = 3.0;
const SMOOTHSTEP_TWO: f64 = 2.0;
const HALF_CYCLE: f64 = 0.5;

pub const LFO_COUNT: usize = 4;
const HELD_VALUES: usize = 4096;
/// The most of a cycle a Key LFO moves a sample: just under half, the highest frequency a sample rate can hold.
const MOST_KEY_STEP: f64 = 0.45;
const HELD_SEED: u64 = 224;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Sine,
    Triangle,
    SawUp,
    SawDown,
    Square,
    SampleAndHold,
    /// A random value each cycle, glided to along a cosine rather than stepped.
    SmoothRandom,
}

/// When an LFO's cycle starts again: at each note, at each scene, when playback starts from silence, or never, standing
/// still while playback is stopped and going on from there when it starts again.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Restart {
    EachNote,
    EachScene,
    OnPlay,
    Never,
}

struct Lfo {
    shape: Shape,
    step: f64,
    /// The multiple of the note's frequency it runs at where it follows the key, as an FM modulator does.
    ratio: Option<f64>,
    restart: Restart,
    cycles: f64,
    /// How long its depth takes to rise after a note starts, in seconds; 0 for no fade.
    fade: f64,
    /// Where it follows the song's tempo, how many quarter notes a cycle lasts.
    quarters: Option<f64>,
}

/// Every LFO shape a spec may name, and what it is.
pub static SHAPES: &[Named<Shape>] = &[
    Named {
        name: spec::SINE,
        value: Shape::Sine,
    },
    Named {
        name: spec::TRIANGLE,
        value: Shape::Triangle,
    },
    Named {
        name: spec::SAW_UP,
        value: Shape::SawUp,
    },
    Named {
        name: spec::SAW_DOWN,
        value: Shape::SawDown,
    },
    Named {
        name: spec::SQUARE,
        value: Shape::Square,
    },
    Named {
        name: spec::SAMPLE_AND_HOLD,
        value: Shape::SampleAndHold,
    },
    Named {
        name: spec::SMOOTH_RANDOM,
        value: Shape::SmoothRandom,
    },
];

/// An instrument's four LFOs, None for one that is off, and what each gave the chunk now playing.
pub struct LfoBank {
    lfos: Vec<Option<Lfo>>,
    /// The Snails, in the slots that hold one, each with its seed by its slot, and the outputs it gave each sample of
    /// the chunk now playing.
    snails: Vec<Option<Snail>>,
    pub snail_now: Vec<Vec<[f64; OUTPUT_COUNT]>>,
    /// The Mod Matrix's routes that move a Snail's weighting, and what each Snail gave the sample before, which those
    /// routes read.
    weight_routes: Vec<WeightRoute>,
    snail_last: [[f64; OUTPUT_COUNT]; LFO_COUNT],
    held: Vec<f64>,
    pub now: Vec<Vec<f64>>,
    /// The Mod Matrix's routes that move an LFO's rate by other LFOs, or by itself, and what each LFO gave the sample
    /// before, which those routes read.
    rate_routes: Vec<RateRoute>,
    last: [f64; LFO_COUNT],
    /// How far each LFO moved on at each sample of the chunk now playing, where a route moves its rate.
    moved_steps: Vec<Vec<f64>>,
    /// The sample rate, from which a tempo LFO's step is worked out whenever the tempo changes.
    rate: f64,
    /// How many players play the instrument now, and whether all have stopped, so that its LFOs stand still, costing
    /// nothing, until playback starts again.
    players: u32,
    stopped: bool,
}

/// A slot's switch, which every type has, standing last under the settings it turns on; each slot starts on.
pub static ON: Setting = Setting {
    shown: Some(texts::MSG_SHORT_ON),
    ..Setting::on(spec::ON, texts::MSG_ON)
};

/// Every type a Modulators slot may hold, the one list of them, in the order its picker offers them.
pub static REGISTRY: &[&Part] = &[&lfo::LFO, &snail::SNAIL];

/// The description of the slot type of a name, where one is registered.
pub fn modulator(name: &str) -> Option<&'static Part> {
    REGISTRY.iter().copied().find(|part| part.name == name)
}

/// The names a slot type gives the Mod Matrix in a slot, by its number from 1, each after the slot's own name: `lfo1`
/// and `lfo1_rate` for an LFO in Mod 1.
pub fn in_slot(names: &[&str], number: usize) -> Vec<String> {
    names
        .iter()
        .map(|name| format!("{}{number}{name}", spec::LFO))
        .collect()
}

/// The number from 1 of the Modulators slot a Mod Matrix name reads, such as 1 for `lfo1` or `lfo1_slow_x`, where it
/// reads one.
pub fn slot_read(name: &str) -> Option<usize> {
    let rest = name.strip_prefix(spec::LFO)?;
    let number = rest.split(characters::WORD_JOINER).next()?;
    number.parse::<usize>().ok()
}

/// The hertz an LFO's settings run it at, free: its Rate across its Speed's span.
pub fn hertz_of(spec: &Value) -> f64 {
    let speed = word(spec, spec::SPEED, speed::DEFAULT_SPEED);
    speed::hertz(speed, number(spec, spec::RATE_PERCENT, 0.0))
}

/// Where a slot's Snail leaves its outputs for a chunk, empty with no Snail.
fn snail_outputs(snail: &Option<Snail>) -> Vec<[f64; OUTPUT_COUNT]> {
    match snail {
        Some(_) => vec![[0.0; OUTPUT_COUNT]; MOST_FRAMES],
        None => Vec::new(),
    }
}

/// A slot's LFO, if its spec names one.
fn lfo_of(spec: &Value, rate: f64) -> Option<Lfo> {
    if spec.is_nil() || word(spec, spec::TYPE, spec::LFO) == spec::SNAIL {
        return None;
    }
    let shape = registry::named(SHAPES, word(spec, spec::SHAPE, spec::SINE)).unwrap_or(Shape::Sine);
    // Synced, the LFO's cycle is a division of the beat, timed by the song's tempo.
    let quarters = is_on(spec, spec::SYNC)
        .then(|| speed::quarters_of(word(spec, spec::DIVISION, speed::DEFAULT_DIVISION)));
    let step = match quarters {
        Some(quarters) => tempo_step(FIRST_TEMPO, quarters, rate),
        None => hertz_of(spec) / rate,
    };
    // At audio rate an LFO may follow the key, running at its ratio times each note's frequency.
    let at_audio_rate = word(spec, spec::SPEED, speed::DEFAULT_SPEED) == speed::AUDIO_SPEED;
    let ratio = (at_audio_rate && is_on(spec, spec::KEY))
        .then(|| speed::ratio_multiple(word(spec, spec::RATIO, speed::DEFAULT_RATIO)));
    Some(Lfo {
        shape,
        step,
        fade: number(spec, spec::FADE_IN, 0.0).max(0.0),
        quarters,
        ratio,
        restart: match word(spec, spec::RESTART, spec::ON_PLAY) {
            spec::EACH_NOTE => Restart::EachNote,
            spec::EACH_SCENE => Restart::EachScene,
            spec::NEVER => Restart::Never,
            _ => Restart::OnPlay,
        },
        cycles: 0.0,
    })
}

/// The settings of a Snail's weightings, Slow's and Slower's, each a fraction from -1 to 1.
const WEIGHTINGS: [&str; WEIGHTED_COUNT] = [spec::SLOW, spec::SLOWER];

/// The seed of a slot's Snail, from its instrument's number and its slot's place, so that two Snails differ.
fn snail_seed(instrument: u64, place: usize) -> u64 {
    instrument
        .wrapping_mul(LFO_COUNT as u64)
        .wrapping_add(place as u64)
}

/// A slot's Snail where its spec names one, seeded by an instrument's number.
fn snail_of(spec: &Value, instrument: u64, place: usize) -> Option<Snail> {
    if spec.is_nil() || word(spec, spec::TYPE, spec::LFO) != spec::SNAIL {
        return None;
    }
    let weightings =
        std::array::from_fn(|circuit| number(spec, WEIGHTINGS[circuit], 0.0).clamp(-1.0, 1.0));
    let trips = std::array::from_fn(|lane| Some(snail::lane_seconds(spec, lane)));
    Some(Snail::seeded(
        snail_seed(instrument, place),
        weightings,
        trips,
    ))
}

impl LfoBank {
    /// The bank a spec's list of slots describes, at a sample rate.
    pub fn compiled(specs: &[Value], rate: f64) -> LfoBank {
        let mut random = Random::new(HELD_SEED);
        let held = (0..HELD_VALUES)
            .map(|_| random.between(-1.0, 1.0))
            .collect();
        let lfos = (0..LFO_COUNT)
            .map(|place| lfo_of(specs.get(place)?, rate))
            .collect();
        let no_spec = Value::Nil;
        let snails: Vec<Option<Snail>> = (0..LFO_COUNT)
            .map(|place| snail_of(specs.get(place).unwrap_or(&no_spec), 0, place))
            .collect();
        let snail_now = snails.iter().map(snail_outputs).collect();
        LfoBank {
            lfos,
            snails,
            snail_now,
            weight_routes: Vec::new(),
            snail_last: [[0.0; OUTPUT_COUNT]; LFO_COUNT],
            held,
            now: (0..LFO_COUNT).map(|_| vec![0.0; MOST_FRAMES]).collect(),
            rate_routes: Vec::new(),
            last: [0.0; LFO_COUNT],
            moved_steps: vec![Vec::new(); LFO_COUNT],
            rate,
            players: 0,
            stopped: false,
        }
    }

    /// Playback of the instrument started: from silence, every On play LFO starts its cycle from zero; while something
    /// already plays it, nothing restarts. A Snail never starts again: it goes on from where it stood.
    pub fn play_started(&mut self) {
        if self.players == 0 {
            for lfo in self.lfos.iter_mut().flatten() {
                if lfo.restart == Restart::OnPlay {
                    lfo.cycles = 0.0;
                }
            }
        }
        self.players += 1;
        self.stopped = false;
    }

    /// A playback of the instrument stopped; once none plays it, its LFOs stand still.
    pub fn play_stopped(&mut self) {
        self.players = self.players.saturating_sub(1);
        if self.players == 0 {
            self.stopped = true;
        }
    }

    /// The song's tempo now, in quarter notes a minute, which every LFO following it takes its step from.
    pub fn set_tempo(&mut self, tempo: f64) {
        let rate = self.rate;
        for lfo in self.lfos.iter_mut().flatten() {
            if let Some(quarters) = lfo.quarters {
                lfo.step = tempo_step(tempo, quarters, rate);
            }
        }
    }

    /// How long each LFO's depth takes to rise after a note starts, in seconds, 0 for those that do not fade in.
    pub fn fades(&self) -> [f64; LFO_COUNT] {
        std::array::from_fn(|place| {
            self.lfos
                .get(place)
                .and_then(Option::as_ref)
                .map_or(0.0, |lfo| lfo.fade)
        })
    }

    /// Whether any LFO is on and moving: none stands still while playback is stopped.
    pub fn is_on(&self) -> bool {
        !self.stopped
            && (self.lfos.iter().any(Option::is_some) || self.snails.iter().any(Option::is_some))
    }

    /// Seed every Snail by its instrument's number, so that two instruments' Snails wander differently.
    pub fn seed(&mut self, instrument: u64) {
        for (place, snail) in self.snails.iter_mut().enumerate() {
            if let Some(snail) = snail.as_mut() {
                *snail = snail.reseeded(snail_seed(instrument, place));
            }
        }
    }

    /// The bank with the Mod Matrix's routes that move its Snails' weightings.
    pub fn with_weight_routes(mut self, routes: Vec<WeightRoute>) -> LfoBank {
        self.weight_routes = routes;
        self
    }

    /// The bank with each Snail working out only the outputs something reads: those the voices' routes read, by slot
    /// and place, and those its own routes to the Snails' weightings read.
    pub fn hearing_only(mut self, voices_read: &[(usize, usize)]) -> LfoBank {
        let mut read: Vec<(usize, usize)> = voices_read.to_vec();
        for route in &self.weight_routes {
            read.extend(route.route.snail_outputs_read());
        }
        for (place, snail) in self.snails.iter_mut().enumerate() {
            if let Some(snail) = snail.as_mut() {
                let outputs: Vec<usize> = read
                    .iter()
                    .filter(|(slot, _)| *slot == place)
                    .map(|(_, output)| *output)
                    .collect();
                snail.hear_only(&outputs);
            }
        }
        self
    }

    /// What a route of the whole instrument's sources moves its destination by, as the chunk ahead begins.
    pub fn moved_by(&self, route: &BankRoute, controls: &[f64]) -> f64 {
        let value = self.value_of(route.source, controls) * route.reach + route.offset;
        match route.via {
            Some(via) => value * self.value_of(via, controls),
            None => value,
        }
    }

    fn value_of(&self, source: BankSource, controls: &[f64]) -> f64 {
        match source {
            BankSource::Lfo(place) => self.now[place][0],
            BankSource::Snail(slot, output) => self.snail_last[slot][output],
            BankSource::Control(number) => controls.get(number as usize).copied().unwrap_or(0.0),
        }
    }

    /// The bank with the Mod Matrix's routes that move its LFOs' rates.
    pub fn with_rate_routes(mut self, routes: Vec<RateRoute>) -> LfoBank {
        if !routes.is_empty() {
            self.moved_steps = vec![vec![0.0; MOST_FRAMES]; LFO_COUNT];
        }
        self.rate_routes = routes;
        self
    }

    /// Work out what the LFOs and Snails give the chunk ahead, the Snails' weightings moved by the instrument's CCs, as
    /// their last messages left them from 0 to 1, and by what the newest note's routes move them by.
    pub fn advance(
        &mut self,
        frames: usize,
        controls: &[f64],
        noted: &[[f64; WEIGHTED_COUNT]; LFO_COUNT],
    ) {
        let frames = frames.min(MOST_FRAMES);
        if self.rate_routes.is_empty() {
            self.advance_lfos(frames);
        } else {
            self.advance_moving_rates(frames);
        }
        if self.snails.iter().any(Option::is_some) {
            self.advance_snails(frames, controls, noted);
        }
    }

    /// Work out the chunk ahead of the LFOs whose rates nothing moves.
    fn advance_lfos(&mut self, frames: usize) {
        for (lfo, values) in self.lfos.iter_mut().zip(self.now.iter_mut()) {
            // A Key LFO follows each note's own pitch, so each voice works out its own (voice_value).
            let Some(lfo) = lfo.as_mut().filter(|lfo| lfo.ratio.is_none()) else {
                continue;
            };
            for value in values.iter_mut().take(frames) {
                *value = shaped(lfo.shape, lfo.cycles, lfo.step, &self.held);
                lfo.cycles = (lfo.cycles + lfo.step) % HELD_VALUES as f64;
            }
        }
    }

    /// Work out the chunk ahead where LFOs move each other's rates: a sample at a time, every LFO together, each rate
    /// moved by octaves from what its sources gave the sample before, so that the order of the LFOs never matters.
    // Each sample is written into every LFO's own buffer at once, so the sample's index is the plain way to reach them.
    fn advance_moving_rates(&mut self, frames: usize) {
        let LfoBank {
            lfos,
            held,
            now,
            rate_routes,
            last,
            moved_steps,
            ..
        } = self;
        for sample in 0..frames {
            let mut octaves = [0.0; LFO_COUNT];
            for route in rate_routes.iter() {
                let mut value = last[route.source] * route.reach + route.offset;
                if let Some(via) = route.via {
                    value *= last[via];
                }
                octaves[route.target] += value;
            }
            for (place, lfo) in lfos.iter_mut().enumerate() {
                // A Key LFO follows each note's own pitch, so each voice works out its own (voice_value).
                let Some(lfo) = lfo.as_mut().filter(|lfo| lfo.ratio.is_none()) else {
                    continue;
                };
                let step = lfo.step * octaves[place].exp2();
                let value = shaped(lfo.shape, lfo.cycles, step, held);
                now[place][sample] = value;
                moved_steps[place][sample] = step;
                last[place] = value;
                lfo.cycles = (lfo.cycles + step) % HELD_VALUES as f64;
            }
        }
    }

    /// Work out the chunk ahead of the Snails, a sample at a time, every Snail together: each weighting moved by what
    /// its routes read, an LFO's value at the sample or a Snail's output at the sample before, so that the order of the
    /// slots never matters.
    fn advance_snails(
        &mut self,
        frames: usize,
        controls: &[f64],
        noted: &[[f64; WEIGHTED_COUNT]; LFO_COUNT],
    ) {
        let seconds = 1.0 / self.rate;
        let LfoBank {
            snails,
            snail_now,
            weight_routes,
            snail_last,
            now,
            ..
        } = self;
        let read = |source: BankSource, sample: usize, last: &[[f64; OUTPUT_COUNT]; LFO_COUNT]| {
            match source {
                BankSource::Lfo(place) => now[place][sample],
                BankSource::Snail(slot, output) => last[slot][output],
                BankSource::Control(number) => {
                    controls.get(number as usize).copied().unwrap_or(0.0)
                }
            }
        };
        for sample in 0..frames {
            let mut moved = *noted;
            for route in weight_routes.iter() {
                let WeightRoute {
                    route,
                    slot,
                    circuit,
                } = route;
                let mut value = read(route.source, sample, snail_last) * route.reach + route.offset;
                if let Some(via) = route.via {
                    value *= read(via, sample, snail_last);
                }
                moved[*slot][*circuit] += value;
            }
            for (place, snail) in snails.iter_mut().enumerate() {
                let Some(snail) = snail.as_mut() else {
                    continue;
                };
                snail.advance(seconds, moved[place], &mut snail_now[place][sample]);
            }
            for (place, outputs) in snail_now.iter().enumerate() {
                if let Some(outputs) = outputs.get(sample) {
                    snail_last[place] = *outputs;
                }
            }
        }
    }

    /// How far an LFO moves on a sample in a voice of its own, for a note of a frequency: one that follows the key, or one
    /// that each note restarts. None for one that every voice shares.
    pub fn voice_step(&self, place: usize, frequency: f64) -> Option<f64> {
        let lfo = self.lfos.get(place)?.as_ref()?;
        match lfo.ratio {
            Some(ratio) => Some((ratio * frequency / self.rate).min(MOST_KEY_STEP)),
            None => (lfo.restart == Restart::EachNote).then_some(lfo.step),
        }
    }

    /// How far an LFO whose rate a route moves goes on at a sample of the chunk now playing.
    #[inline]
    pub fn moved_step(&self, place: usize, sample: usize) -> Option<f64> {
        let follows_key = self.lfos.get(place)?.as_ref()?.ratio.is_some();
        if follows_key {
            return None;
        }
        self.moved_steps[place].get(sample).copied()
    }

    /// Start again, in a voice, every LFO that each note restarts.
    pub fn restart_in(&self, cycles: &mut [f64; LFO_COUNT]) {
        for (lfo, place) in self.lfos.iter().zip(cycles.iter_mut()) {
            let restarts = lfo
                .as_ref()
                .is_some_and(|lfo| lfo.restart == Restart::EachNote && lfo.ratio.is_none());
            if restarts {
                *place = 0.0;
            }
        }
    }

    /// The value of an LFO that a voice runs at its own phase, moved on by a step.
    pub fn voice_value(&self, place: usize, cycles: &mut f64, step: f64) -> f64 {
        let Some(Some(lfo)) = self.lfos.get(place) else {
            return 0.0;
        };
        let value = shaped(lfo.shape, *cycles, step, &self.held);
        *cycles = (*cycles + step) % HELD_VALUES as f64;
        value
    }

    /// Start again every LFO that retriggers, as a note begins.
    pub fn note_on(&mut self) {
        for lfo in self.lfos.iter_mut().flatten() {
            if lfo.restart == Restart::EachNote {
                lfo.cycles = 0.0;
            }
        }
    }

    /// Start again every LFO that restarts each scene.
    pub fn scene_started(&mut self) {
        for lfo in self.lfos.iter_mut().flatten() {
            if lfo.restart == Restart::EachScene {
                lfo.cycles = 0.0;
            }
        }
    }
}

/// The cycles a sample of an LFO lasting some quarter notes a cycle moves on at a tempo.
fn tempo_step(tempo: f64, quarters: f64, rate: f64) -> f64 {
    tempo.max(1.0) / SECONDS_A_MINUTE / quarters.max(f64::MIN_POSITIVE) / rate
}

/// How far an LFO fading in over some seconds has risen at an age into its note, from 0 to 1 along an S curve, so that
/// the depth eases in and settles without a corner.
#[inline]
pub fn faded_in(age: f64, fade: f64) -> f64 {
    if fade <= 0.0 || age >= fade {
        return 1.0;
    }
    let x = (age / fade).max(0.0);
    x * x * (SMOOTHSTEP_THREE - SMOOTHSTEP_TWO * x)
}

/// A shape's value at a place in its cycles, its steps of step cycles a sample. The saws' and the square's jumps are
/// smoothed by a two-sample polyBLEP, so that at audio rate they do not alias; at an LFO's slow rates the smoothing spans
/// a vanishing share of a cycle and changes nothing heard.
// The polyBLEP of voice/blep.rs, after stmlib's (Emilie Gillet, MIT).
#[inline]
fn shaped(shape: Shape, cycles: f64, step: f64, held: &[f64]) -> f64 {
    let place = cycles.fract();
    match shape {
        Shape::Sine => sine(place),
        Shape::Triangle => naive_triangle(place),
        Shape::SawUp => JUMP * place - 1.0 - blep(place, step),
        Shape::SawDown => 1.0 - JUMP * place + blep(place, step),
        Shape::Square => {
            let level = if place < HALF_CYCLE { 1.0 } else { -1.0 };
            level + blep(place, step) - blep((place + HALF_CYCLE).fract(), step)
        }
        Shape::SampleAndHold => held[cycles as usize % HELD_VALUES],
        Shape::SmoothRandom => {
            let from = held[cycles as usize % HELD_VALUES];
            let to = held[(cycles as usize + 1) % HELD_VALUES];
            from + (to - from) * (1.0 - (PI * place).cos()) / JUMP
        }
    }
}
