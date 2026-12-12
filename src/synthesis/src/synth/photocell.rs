// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The photoresistor cell: a lamp lighting a cadmium-sulfide cell, its light rising as the lamp is lit and falling
//! along a hyperbola after, slowed by the cell's memory of the notes before and by its age, every strike a little its
//! own. A part several kinds share: the vactrol envelope is one cell, and the low-pass gate's loudness and cutoff are
//! another's.

use std::f64::consts::TAU;

use llamatron_core::editing::word::Word;

use crate::constants::spec;
use crate::dsp::{GOLDEN_GAMMA, SPLITMIX_MULTIPLIERS, SPLITMIX_SHIFTS};
use crate::synth::envelopes::drawing::{drawn, lasting, NotePart, Stage, FADED};
use crate::synth::envelopes::{EnvelopeMemory, EnvelopeState, NoteTime, SHORTEST_ATTACK, SILENT};

/// How much of Drift's warmth a cell's rise takes, against its fall's whole.
const RISE_WARMTH_SHARE: f64 = 0.5;
/// A vactrol's shortest fall: its hyperbola falls fastest at its very start, so it needs a little longer than an
/// exponential not to click, still far quicker than any real cell.
const SHORTEST_CELL_FALL: f64 = 0.004;
const RISE_POWER: f64 = 0.7;
/// How far a vactrol's cell has fallen at its Fall time: to a tenth, so that it halves about a ninth of the way there,
/// quick at first and then lingering, its strike a pluck with a body rather than a click.
const FALL_TO: f64 = 0.1;
const WEAKEST_DRIVE: f64 = 0.05;
const LEAK_SECONDS: f64 = 2.0;
const MOST_LIGHT: f64 = 1.5;
const AGE_DIMMING: f64 = 0.25;
const AGE_SLOWER_RISE: f64 = 0.5;
const AGE_LONGER_FALL: f64 = 0.6;
const AGE_MORE_MEMORY: f64 = 2.0;
const AGE_SPREAD: f64 = 0.05;
const AGE_RISE_SPREAD: f64 = 0.03;
const FALL_SPREAD: f64 = 0.15;
const RISE_SPREAD: f64 = 0.10;
const LIGHT_SPREAD: f64 = 0.08;
const DRIFT: f64 = 0.10;
const MOST_LIGHT_SPREAD: f64 = 1.05;
const WARMTH: [(f64, f64, f64); 3] = [(17.3, 0.5, 0.7), (29.1, 0.3, 2.1), (7.9, 0.2, 4.4)];
// The light history of a cadmium-sulfide cell, after the vactrol of Mutable Instruments' Streams (streams/vactrol.cc,
// Emilie Gillet, 2014, MIT license): a cell kept lit grows less sensitive within about a second and recovers over about a
// minute in the dark, so a cell played hard answers more slowly than a rested one. The implementation is our own: the
// history is charged by how long each note kept the cell lit, and slows the next note's rise.
/// How fast the cell tires under light, and how slowly it rests in the dark, in seconds.
const TIRING_SECONDS: f64 = 1.0;
const RESTING_SECONDS: f64 = 60.0;
/// How much slower a fully tired cell rises than a rested one: twice as slow (Streams goes as far as five times, which
/// blurs a pluck; this keeps the effect a character, not a change of sound).
const TIRED_SLOWER: f64 = 1.0;
/// The cells the Response passes through, from fast to lazy, each its place along the gauge, its rise and its fall in
/// seconds: the fast, classic, slow and lazy cells of the vactrol's datasheets.
const RESPONSE_CELLS: [(f64, f64, f64); 4] =
    [(0.0, 0.0025, 0.035), (0.33, 0.005, 0.08), (SLOW_RESPONSE, 0.012, 0.25), (1.0, 0.02, 0.6)];
/// The Response of a slow cell, the vactrol's default: two thirds of the way from fast to lazy.
pub const SLOW_RESPONSE: f64 = 0.67;

/// The pairs of uniform draws a hit takes; Box and Muller's -2 under the root; and the two places past the ends by which a
/// draw's whole range is divided, so that it never reaches 0 or 1.
const PAIRS_A_HIT: u64 = 2;
const BOX_MULLER_SCALE: f64 = 2.0;
const PAST_BOTH_ENDS: f64 = 2.0;

/// How a cell is lit: while the key is held, or by a flash as long as its time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lit {
    WhileHeld,
    ByFlash,
}

/// A Trigger's choices: a flash, or the key held as a gate.
impl Word for Lit {
    const ALL: &'static [Lit] = &[Lit::ByFlash, Lit::WhileHeld];
    const WORDS: &'static [&'static str] = &[spec::TRIGGER, spec::GATE];
}

/// What a cell is set to: its rise and fall in seconds as a rested, new cell's, its age and stability from 0 to 1, its
/// memory's share, how it is lit, and a flash's length in seconds.
#[derive(Clone, Copy, Debug)]
pub struct CellSettings {
    pub rise: f64,
    pub fall: f64,
    pub age: f64,
    pub stability: f64,
    pub memory: f64,
    pub lit: Lit,
    pub flash: f64,
}

/// A cell as a note's light plays it.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    rise: f64,
    fall: f64,
    gated: bool,
    width: f64,
    memory: f64,
    light: f64,
    unstable: (f64, f64, f64),
    drift: f64,
    full: f64,
}

/// A cell's rise and fall in seconds at a Response from 0 (fast) to 1 (lazy), slowed by its Age, as an old cell is.
pub fn cell_times(response: f64, age: f64) -> (f64, f64) {
    let (rise, fall) = rested_times(response);
    aged_times(rise, fall, age)
}

/// A new, rested cell's rise and fall in seconds at a Response from 0 (fast) to 1 (lazy), each moving evenly in its
/// logarithm between the two cells it lies between.
pub fn rested_times(response: f64) -> (f64, f64) {
    let response = response.clamp(0.0, 1.0);
    let after = RESPONSE_CELLS
        .iter()
        .position(|cell| cell.0 >= response)
        .unwrap_or(RESPONSE_CELLS.len() - 1)
        .max(1);
    let (from, to) = (RESPONSE_CELLS[after - 1], RESPONSE_CELLS[after]);
    let along = (response - from.0) / (to.0 - from.0);
    let between = |low: f64, high: f64| low * (high / low).powf(along);
    (between(from.1, to.1), between(from.2, to.2))
}

/// A rise and a fall in seconds, kept from clicking and slowed by an Age, as an old cell is.
pub fn aged_times(rise: f64, fall: f64, age: f64) -> (f64, f64) {
    let rise = rise.max(SHORTEST_ATTACK) * (1.0 + AGE_SLOWER_RISE * age);
    let fall = fall.max(SHORTEST_CELL_FALL) * (1.0 + AGE_LONGER_FALL * age);
    (rise, fall)
}

impl Cell {
    /// A cell from its settings: its rise and fall slowed by its Age, its light dimmed by it, its memory, and how far
    /// from steady each strike and the room's warmth move it.
    pub fn of(settings: &CellSettings) -> Cell {
        let age = settings.age;
        let light = 1.0 - AGE_DIMMING * age;
        let (rise, fall) = aged_times(settings.rise, settings.fall, age);
        let unstable = 1.0 - settings.stability;
        let (gated, width) = match settings.lit {
            Lit::WhileHeld => (true, settings.flash),
            Lit::ByFlash => (false, settings.flash),
        };
        let full =
            if gated { 1.0 } else { 1.0 - (-width / (rise * light.powf(-RISE_POWER))).exp() };
        Cell {
            rise,
            fall,
            gated,
            width,
            memory: (settings.memory * (1.0 + AGE_MORE_MEMORY * age)).min(1.0),
            light,
            unstable: (
                FALL_SPREAD * unstable + AGE_SPREAD * age,
                RISE_SPREAD * unstable + AGE_RISE_SPREAD * age,
                LIGHT_SPREAD * unstable + AGE_SPREAD * age,
            ),
            drift: DRIFT * unstable,
            full,
        }
    }

    /// Start a note's light, from what the instrument's cell remembers, seconds being the note's start on the voice
    /// clock: the cell's light as this note strikes it, its rise and fall moved by the strike, the room and the cell's
    /// tiredness.
    pub fn start(&self, memory: &mut EnvelopeMemory, velocity: f64, seconds: f64) -> EnvelopeState {
        let mut state = EnvelopeState::default();
        // The cell's light as this note strikes it: the last note's, risen and fallen to now. A gated note still
        // held is taken as lit until now.
        if let Some((mut last, began)) = memory.last_note {
            let age = (seconds - began).max(0.0);
            // A gated note was held until its release, or until now if it is still held.
            let held =
                memory.released_at.map_or(age, |released| (released - began).clamp(0.0, age));
            let note = NoteTime { age, released: self.gated.then_some(held) };
            memory.left = self.level(&mut last, note) * self.full;
            memory.left_at = seconds;
            // The last note lit the cell while held, or for its strike, and on through its fall.
            let lit = if self.gated { held } else { self.width };
            let active = age.min(lit + self.fall);
            memory.history *= (-(began - memory.history_at).max(0.0) / RESTING_SECONDS).exp();
            memory.history += (1.0 - memory.history) * (1.0 - (-active / TIRING_SECONDS).exp());
            memory.history_at = began + active;
        }
        memory.history *= (-(seconds - memory.history_at).max(0.0) / RESTING_SECONDS).exp();
        memory.history_at = seconds;
        let since = (seconds - memory.left_at).max(0.0);
        let hyperbola = (1.0 / FALL_TO - 1.0) / self.fall;
        state.start_level = self.memory * fallen_scaled(memory.left, since, hyperbola, self.full);
        let (mut rise, mut fall, mut light) = (self.rise, self.fall, self.light);
        let (unstable, drift) = (self.unstable, self.drift);
        if unstable.0 > 0.0 || unstable.1 > 0.0 || unstable.2 > 0.0 {
            let (first, second, third) = hit_normals(memory.hits);
            let warmth = room_warmth(seconds);
            fall *= (unstable.0 * first).exp() * (1.0 + drift * warmth);
            rise *= (unstable.1 * second).exp() * (1.0 + RISE_WARMTH_SHARE * drift * warmth);
            light = (light * (unstable.2 * third).exp()).min(MOST_LIGHT_SPREAD);
        }
        memory.hits += 1;
        rise *= 1.0 + TIRED_SLOWER * memory.history;
        state.drive = (velocity * light).max(WEAKEST_DRIVE);
        state.rise = rise * state.drive.powf(-RISE_POWER);
        state.hyperbola = (1.0 / FALL_TO - 1.0) / fall;
        memory.last_note = Some((state, seconds));
        memory.released_at = None;
        state
    }

    /// A note's light drawn, struck from a rested cell at full velocity: a flash's rise for its length and the fall
    /// after; or, lit while the key is held, the rise until the light has settled, the light held, and the fall once the
    /// key is let go; each fall lasting until -60 dB.
    pub fn drawn(&self) -> Vec<Stage> {
        let state = self.start(&mut EnvelopeMemory::default(), 1.0, 0.0);
        let light_at = |age: f64, released: Option<f64>| {
            let mut probe = state;
            self.level(&mut probe, NoteTime { age, released })
        };
        let lengths = if self.gated {
            let settled = light_at(f64::INFINITY, None);
            let rise = lasting(0.0, |age| settled - light_at(age, None) < FADED * settled);
            let fall = lasting(rise, |age| light_at(age, Some(rise)) < FADED);
            vec![(NotePart::Held, rise), (NotePart::Sustained, 0.0), (NotePart::Released, fall)]
        } else {
            let fall = lasting(self.width, |age| light_at(age, None) < FADED);
            vec![(NotePart::Held, self.width), (NotePart::Held, fall)]
        };
        let mut playing = state;
        drawn(&lengths, |note| self.level(&mut playing, note))
    }

    /// The cell's light at a time into its note, as a share of full; marks the state done once it has fallen silent.
    #[inline]
    pub fn level(&self, state: &mut EnvelopeState, note: NoteTime) -> f64 {
        let lit = if self.gated { note.released.unwrap_or(f64::INFINITY) } else { self.width };
        let rising = |age: f64| {
            state.drive + (state.start_level - state.drive) * (-age.min(lit) / state.rise).exp()
        };
        let level = if note.age < lit {
            rising(note.age)
        } else {
            let peak = rising(lit);
            let out = fallen_scaled(peak, note.age - lit, state.hyperbola, self.full);
            if out < SILENT {
                state.done = true;
            }
            out
        };
        (level / self.full).min(MOST_LIGHT)
    }
}

/// The cell's conductance a time after its light went off: the hyperbolic fall, and a slow leak under its tail.
pub(crate) fn fallen(level: f64, seconds: f64, hyperbola: f64) -> f64 {
    level / (1.0 + hyperbola * level * seconds) * (-seconds / LEAK_SECONDS).exp()
}

/// The fall of a light that a strike lit only to a share of full (full, 1 when held), worked out on the light as it is
/// heard, scaled up to full: the hyperbola falls faster the brighter the cell, so a strike's small real light must fall at
/// the speed its heard level gives, reaching a tenth at its Fall time whatever its Trigger time.
pub(crate) fn fallen_scaled(level: f64, seconds: f64, hyperbola: f64, full: f64) -> f64 {
    fallen(level / full, seconds, hyperbola) * full
}

/// Three standard normals for a vactrol's hit by its number, the same every playing: splitmix64 through Box-Muller.
pub(crate) fn hit_normals(hit: u64) -> (f64, f64, f64) {
    let pairs = hit * PAIRS_A_HIT;
    let (first, second) = uniforms(pairs + 1);
    let (third, fourth) = uniforms(pairs + PAIRS_A_HIT);
    let radius = (-BOX_MULLER_SCALE * first.ln()).sqrt();
    let angle = TAU * second;
    (
        radius * angle.cos(),
        radius * angle.sin(),
        (-BOX_MULLER_SCALE * third.ln()).sqrt() * (TAU * fourth).cos(),
    )
}

pub(crate) fn uniforms(number: u64) -> (f64, f64) {
    let mix = |step: u64| {
        let [first_shift, second_shift, last_shift] = SPLITMIX_SHIFTS;
        let [first_multiplier, second_multiplier] = SPLITMIX_MULTIPLIERS;
        let mut value = step.wrapping_mul(GOLDEN_GAMMA);
        value = (value ^ (value >> first_shift)).wrapping_mul(first_multiplier);
        value = (value ^ (value >> second_shift)).wrapping_mul(second_multiplier);
        value ^= value >> last_shift;
        (value as f64 + 1.0) / (u64::MAX as f64 + PAST_BOTH_ENDS)
    };
    (mix(number), mix(number.wrapping_add(GOLDEN_GAMMA)))
}

/// The room's warmth from -1 to 1 at a time: slow, smooth and the same every playing.
pub(crate) fn room_warmth(seconds: f64) -> f64 {
    WARMTH
        .iter()
        .map(|(period, weight, phase)| weight * (TAU * seconds / period + phase).sin())
        .sum()
}
