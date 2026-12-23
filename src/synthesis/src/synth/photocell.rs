// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The photoresistor cell: a lamp lighting a cadmium-sulfide cell, its light rising in two parts as the lamp is lit and
//! falling in two parts after, the slow one an exact hyperbola under an exponential, lengthened by how long the cell
//! was lit and by its memory of the notes before, slowed by its age, every strike a little its own: the vactrol
//! envelope's cell.
//!
//! The law (`../llamatron_designs/notes/synthesis/QUALITY_RESEARCH.md` 8.3): the rise and the fall each in a quick part and a slow
//! one, after the vactrol of Mutable Instruments' Streams (streams/vactrol.cc, Emilie Gillet, 2014, MIT license), whose
//! cell moves ten times faster at first; the fall's quick part, about a twelfth of the fall, and the dose, which fills
//! as the traps of the cell's material do, after Najnudel, Müller, Hélie and Roze, "Power-balanced dynamic modeling of
//! vactrols" (DAFx 2023, CC BY 4.0), whose cell's traps fill and empty in about 8 ms; the slow part the exact solution
//! of `ds/dt = -s / Td - h s^2`, pairs of carriers meeting under a slow leak. The implementation is our own, in closed
//! form, so that every sample is a function of the note's time alone.

use std::f64::consts::{LN_2, TAU};

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;

use crate::constants::spec;
use crate::dsp::{GOLDEN_GAMMA, SPLITMIX_MULTIPLIERS, SPLITMIX_SHIFTS};
use crate::synth::envelopes::{EnvelopeMemory, EnvelopeState, NoteTime, SHORTEST_ATTACK, SILENT};

/// How much of Drift's warmth a cell's rise takes, against its fall's whole.
const RISE_WARMTH_SHARE: f64 = 0.5;
/// A vactrol's shortest fall: its hyperbola falls fastest at its very start, so it needs a little longer than an
/// exponential not to click, still far quicker than any real cell.
const SHORTEST_CELL_FALL: f64 = 0.004;
const RISE_POWER: f64 = 0.7;
/// The rise's quick part's share, and how many times slower its slow part is.
const QUICK_RISE_SHARE: f64 = 0.75;
const SLOW_RISE_TIMES: f64 = 8.0;
/// How many of the quick part's time constants the two-part rise takes to reach 63% of its way, so that a cell's rise
/// time stays the time to 63% its data sheet gives (worked out by bisection: `0.75 e^-x + 0.25 e^(-x/8) = e^-1`).
const QUICK_RISES_TO_63: f64 = 1.535_346;
/// How far a vactrol's cell has fallen at its Fall time, held lit: to a tenth, quick at first and then lingering, its
/// strike a pluck with a body rather than a click.
const FALL_TO: f64 = 0.1;
/// How far a strike's tail remembers how bright it was, the hyperbola's rate times the leak's time at full light: at
/// 1 a full and a half strike stay about 1.5 apart all the way down, where a pure hyperbola would bring them together.
const TAIL_MEMORY: f64 = 1.0;
/// The fall's quick part's time, as a share of the fall.
const QUICK_FALL_SHARE: f64 = 1.0 / 12.0;
/// The slow part's least share of a strike, left by a flash too short to fill the cell's traps, at full Memory.
const UNDOSED_SLOW_SHARE: f64 = 0.5;
/// How long the cell takes to fill its traps at full light, as a share of its rise.
const DOSE_PER_RISE: f64 = 1.25;
/// The lamp's light with no drive: its foot, a soft knee into the straight line above it.
const WEAKEST_DRIVE: f64 = 0.05;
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
pub(crate) const SLOW_RESPONSE: f64 = 0.67;

/// The pairs of uniform draws a hit takes; Box and Muller's -2 under the root; and the two places past the ends by which a
/// draw's whole range is divided, so that it never reaches 0 or 1.
const PAIRS_A_HIT: u64 = 2;
const BOX_MULLER_SCALE: f64 = 2.0;
const PAST_BOTH_ENDS: f64 = 2.0;

/// How a cell is lit: while the key is held, or by a flash as long as its time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CellLighting {
    WhileHeld,
    ByFlash,
}

/// A Trigger's choices: a flash, or the key held as a gate.
impl ClosedSet for CellLighting {
    const ALL: &'static [CellLighting] = &[CellLighting::ByFlash, CellLighting::WhileHeld];
    const WORDS: &'static [&'static str] = &[spec::TRIGGER, spec::GATE];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// What a cell is set to: its rise and fall in seconds as a rested, new cell's, its age and stability from 0 to 1, its
/// memory's share, how it is lit, and a flash's length in seconds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PhotocellSettings {
    pub(crate) rise: f64,
    pub(crate) fall: f64,
    pub(crate) age: f64,
    pub(crate) stability: f64,
    pub(crate) memory: f64,
    pub(crate) lit: CellLighting,
    pub(crate) flash: f64,
}

/// A cell as a note's light plays it.
#[derive(Clone, Copy, Debug)]
pub struct Photocell {
    rise: f64,
    fall: f64,
    gated: bool,
    width: f64,
    memory: f64,
    light: f64,
    unstable: (f64, f64, f64),
    drift: f64,
    full: f64,
    tail: f64,
}

/// A strike's light as its lamp goes off, as heard, in its two parts: the quick one, which goes in a few percent of the
/// fall, and the slow one, which the cell's traps hold.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Strike {
    quick: f64,
    slow: f64,
}

/// A new, rested cell's rise and fall in seconds at a Response from 0 (fast) to 1 (lazy), each moving evenly in its
/// logarithm between the two cells it lies between.
pub(crate) fn rested_times(response: f64) -> (f64, f64) {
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
pub(crate) fn aged_times(rise: f64, fall: f64, age: f64) -> (f64, f64) {
    let rise = rise.max(SHORTEST_ATTACK) * (1.0 + AGE_SLOWER_RISE * age);
    let fall = fall.max(SHORTEST_CELL_FALL) * (1.0 + AGE_LONGER_FALL * age);
    (rise, fall)
}

impl Photocell {
    /// A cell from its settings: its rise and fall slowed by its Age, its light dimmed by it, its memory, and how far
    /// from steady each strike and the room's warmth move it.
    pub(crate) fn of(settings: &PhotocellSettings) -> Photocell {
        let age = settings.age;
        let light = 1.0 - AGE_DIMMING * age;
        let (rise, fall) = aged_times(settings.rise, settings.fall, age);
        let unstable = 1.0 - settings.stability;
        let (gated, width) = match settings.lit {
            CellLighting::WhileHeld => (true, settings.flash),
            CellLighting::ByFlash => (false, settings.flash),
        };
        let brightest_rise = rise * lamp(light).powf(-RISE_POWER);
        let full = if gated { 1.0 } else { 1.0 - unrisen(width / brightest_rise) };
        Photocell {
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
            tail: tail_share(),
        }
    }

    /// Start a note's light, from what the instrument's cell remembers, seconds being the note's start on the voice
    /// clock: the cell's light as this note strikes it, its rise and fall moved by the strike, the room and the cell's
    /// tiredness, its fall lengthened by that tiredness as far as its Memory reaches.
    pub(crate) fn start(
        &self,
        memory: &mut EnvelopeMemory,
        velocity: f64,
        seconds: f64,
    ) -> EnvelopeState {
        let mut state = EnvelopeState {
            start_level: self.light_left(memory, seconds),
            ..EnvelopeState::default()
        };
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
        state.drive = lamp(velocity * light);
        state.rise = rise * state.drive.powf(-RISE_POWER);
        state.fall = fall * (1.0 + self.memory * memory.history);
        memory.last_note = Some((state, seconds));
        memory.released_at = None;
        state
    }

    /// The cell's light as a note strikes it, in its own scale, seconds being the note's start on the voice clock: the
    /// last note's, risen and fallen to now, a gated note still held taken as lit until now; the cell's tiredness
    /// charged by how long the last note lit it and rested since.
    fn light_left(&self, memory: &mut EnvelopeMemory, seconds: f64) -> f64 {
        let mut left = 0.0;
        if let Some((mut last, began)) = memory.last_note {
            let age = (seconds - began).max(0.0);
            // A gated note was held until its release, or until now if it is still held.
            let held =
                memory.released_at.map_or(age, |released| (released - began).clamp(0.0, age));
            let note = NoteTime { age, released: self.gated.then_some(held) };
            left = self.level(&mut last, note) * self.full;
            // The last note lit the cell while held, or for its strike, and on through its fall.
            let lit = if self.gated { held } else { self.width };
            let active = age.min(lit + self.fall);
            memory.history *= (-(began - memory.history_at).max(0.0) / RESTING_SECONDS).exp();
            memory.history += (1.0 - memory.history) * (1.0 - (-active / TIRING_SECONDS).exp());
            memory.history_at = began + active;
        }
        memory.history *= (-(seconds - memory.history_at).max(0.0) / RESTING_SECONDS).exp();
        memory.history_at = seconds;
        left
    }

    /// Start a restruck note's light from the level the old note was heard at, a share of full, in the cell's own
    /// scale, the instrument's memory of the note starting from it too.
    pub(crate) fn restart_from(
        &self,
        state: &mut EnvelopeState,
        memory: &mut EnvelopeMemory,
        reached: f64,
    ) {
        state.start_level = reached * self.full;
        if let Some((remembered, _)) = memory.last_note.as_mut() {
            remembered.start_level = state.start_level;
        }
    }

    /// The cell's light at a time into its note, as a share of full; marks the state done once it has fallen silent.
    #[inline]
    pub(crate) fn level(&self, state: &mut EnvelopeState, note: NoteTime) -> f64 {
        let lit = if self.gated { note.released.unwrap_or(f64::INFINITY) } else { self.width };
        let level = if note.age < lit {
            risen(state, note.age) / self.full
        } else {
            let strike = match state.strike {
                Some(strike) => strike,
                None => *state.strike.insert(self.struck(state, lit)),
            };
            let out = self.fallen(strike, note.age - lit, state.fall);
            if out < SILENT {
                state.done = true;
            }
            out
        };
        level.min(MOST_LIGHT)
    }

    /// A note's light as its lamp goes off after lighting the cell for a time, as heard, parted between the quick and
    /// the slow fall: the slow part's share grows with the dose, how long and how bright the cell was lit, as far as
    /// its Memory reaches, all of it slow at Memory 0.
    fn struck(&self, state: &EnvelopeState, lit: f64) -> Strike {
        let peak = risen(state, lit) / self.full;
        let dose = 1.0 - (-lit * state.drive / (DOSE_PER_RISE * self.rise)).exp();
        let slow = 1.0 - self.memory * (1.0 - UNDOSED_SLOW_SHARE) * (1.0 - dose);
        Strike { quick: peak * (1.0 - slow), slow: peak * slow }
    }

    /// A strike's light, as heard, a time after its lamp went off, over a fall in seconds: the quick part's exponential,
    /// and the slow part's exact hyperbola under its leak, so that the brighter strike's tail stays the brighter.
    fn fallen(&self, strike: Strike, since: f64, fall: f64) -> f64 {
        let leak = (-since / (self.tail * fall)).exp();
        let quick = strike.quick * (-since / (QUICK_FALL_SHARE * fall)).exp();
        quick + strike.slow * leak / (1.0 + TAIL_MEMORY * strike.slow * (1.0 - leak))
    }
}

/// A note's light, in the cell's own scale, a time into its rise: from where it started toward its drive, in a quick
/// part and a slow one.
fn risen(state: &EnvelopeState, age: f64) -> f64 {
    state.drive + (state.start_level - state.drive) * unrisen(age / state.rise)
}

/// The share of a rise's way still to go a number of rise times into it, the rise time being its time to 63%.
fn unrisen(rises: f64) -> f64 {
    let quick = rises * QUICK_RISES_TO_63;
    QUICK_RISE_SHARE * (-quick).exp() + (1.0 - QUICK_RISE_SHARE) * (-quick / SLOW_RISE_TIMES).exp()
}

/// The lamp's light for a drive: no light leaves a foot of WEAKEST_DRIVE, and the knee above it bends softly into
/// the straight line, as a lamp's current does above its threshold.
fn lamp(drive: f64) -> f64 {
    let knee = WEAKEST_DRIVE / LN_2;
    knee * (drive / knee).exp().ln_1p()
}

/// The slow part's leak time, as a share of the fall, that brings a held cell to FALL_TO at its Fall time under
/// TAIL_MEMORY: the slow part `e / (1 + M (1 - e))` at the Fall time, `e` the leak there, solved for `e`.
fn tail_share() -> f64 {
    let leaked = FALL_TO * (1.0 + TAIL_MEMORY) / (1.0 + TAIL_MEMORY * FALL_TO);
    -1.0 / leaked.ln()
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A flash's length, and how long a gated note is held, in seconds.
    const FLASH: f64 = 0.002;
    const HELD: f64 = 1.0;
    const FULL_VELOCITY: f64 = 1.0;
    const HALF_VELOCITY: f64 = 0.5;
    /// How finely a time is searched for, in seconds.
    const SEARCH_STEP: f64 = 1e-5;

    /// A slow, new, steady cell at a Memory, lit while held or by a flash.
    fn cell(memory: f64, lit: CellLighting) -> Photocell {
        let (rise, fall) = rested_times(SLOW_RESPONSE);
        let steady = 1.0;
        Photocell::of(&PhotocellSettings {
            rise,
            fall,
            age: 0.0,
            stability: steady,
            memory,
            lit,
            flash: FLASH,
        })
    }

    /// A cell's heard light, a note struck at a velocity on a rested cell, at a time into it, held for HELD.
    fn heard_at(cell: &Photocell, velocity: f64, age: f64) -> f64 {
        let mut state = cell.start(&mut EnvelopeMemory::default(), velocity, 0.0);
        cell.level(&mut state, NoteTime { age, released: Some(HELD) })
    }

    /// When a note's light, struck at a velocity, first goes past a level after a time, upward or downward.
    fn time_past(cell: &Photocell, velocity: f64, from: f64, level: f64) -> f64 {
        let rising = heard_at(cell, velocity, from) < level;
        let mut age = from;
        while (heard_at(cell, velocity, age) < level) == rising {
            age += SEARCH_STEP;
        }
        age
    }

    /// A cell's fall in seconds.
    fn fall_of(cell: &Photocell) -> f64 {
        cell.start(&mut EnvelopeMemory::default(), FULL_VELOCITY, 0.0).fall
    }

    /// A hard and a soft held note stay about 1.5 apart all the way down their tails: at the Fall time and at twice it.
    #[test]
    fn a_soft_strike_stays_quieter_than_a_hard_one_all_the_way_down() {
        let gated = cell(0.0, CellLighting::WhileHeld);
        let fall = fall_of(&gated);
        let (least, most) = (1.4, 1.7);
        let (one_fall, two_falls) = (1.0, 2.0);
        for falls in [one_fall, two_falls] {
            let age = HELD + falls * fall;
            let apart = heard_at(&gated, FULL_VELOCITY, age) / heard_at(&gated, HALF_VELOCITY, age);
            assert!(apart > least && apart < most, "{falls} falls on: {apart}");
        }
        let at_fall = heard_at(&gated, FULL_VELOCITY, HELD + fall);
        let near = 1e-3;
        assert!(
            (at_fall - FALL_TO).abs() < near,
            "a held note is at a tenth at its Fall time: {at_fall}"
        );
    }

    /// At full Memory a note held a second is brighter at its Fall time, against its peak, than a 2 ms flash, the cell's
    /// traps full; at Memory 0 both are alike there.
    #[test]
    fn a_long_lit_cell_falls_more_slowly_than_a_flash_as_far_as_its_memory_reaches() {
        let left_at_fall = |memory: f64, lit: CellLighting| {
            let cell = cell(memory, lit);
            let off = if lit == CellLighting::WhileHeld { HELD } else { FLASH };
            heard_at(&cell, FULL_VELOCITY, off + fall_of(&cell))
                / heard_at(&cell, FULL_VELOCITY, off)
        };
        let brighter = 1.3;
        let held = left_at_fall(1.0, CellLighting::WhileHeld);
        let flashed = left_at_fall(1.0, CellLighting::ByFlash);
        assert!(held > brighter * flashed, "held {held}, flashed {flashed}");
        let held = left_at_fall(0.0, CellLighting::WhileHeld);
        let flashed = left_at_fall(0.0, CellLighting::ByFlash);
        let alike = 0.01;
        assert!((held / flashed - 1.0).abs() < alike, "held {held}, flashed {flashed}");
    }

    /// A held cell reaches 63% of its light at its rise time, a quarter as bright at least twice as late, and its last
    /// tenth takes longer than its first nine tenths.
    #[test]
    fn a_cell_rises_quickly_then_slowly_and_dimmer_cells_rise_more_slowly() {
        let gated = cell(0.0, CellLighting::WhileHeld);
        let (rise, _) = rested_times(SLOW_RESPONSE);
        let reached = 1.0 - (-1.0_f64).exp();
        let bright = time_past(&gated, FULL_VELOCITY, 0.0, reached * lamp(FULL_VELOCITY));
        let near = 0.02;
        assert!((bright / rise - 1.0).abs() < near, "63% at {bright}, its rise {rise}");
        let quarter = 0.25;
        let dim = time_past(&gated, quarter, 0.0, reached * lamp(quarter));
        let twice = 2.0;
        assert!(dim > twice * bright, "a quarter as bright at {dim}, full at {bright}");
        let (most_of_it, nearly_all) = (0.9, 0.99);
        let nine_tenths = time_past(&gated, FULL_VELOCITY, 0.0, most_of_it * lamp(FULL_VELOCITY));
        let all = time_past(&gated, FULL_VELOCITY, 0.0, nearly_all * lamp(FULL_VELOCITY));
        assert!(
            all - nine_tenths > nine_tenths,
            "nine tenths at {nine_tenths}, all but a hundredth at {all}"
        );
    }

    /// The slow fall's closed form is the law's own solution: stepped finely from the same start, `ds/dt = -s / Td - h
    /// s^2` lands within 1% of it all the way down.
    #[test]
    fn the_slow_fall_is_the_exact_solution_of_its_law() {
        let gated = cell(0.0, CellLighting::WhileHeld);
        let fall = fall_of(&gated);
        let leak = gated.tail * fall;
        let hyperbola = TAIL_MEMORY / leak;
        let (start, step) = (0.8, 1e-6);
        let mut stepped = start;
        let mut since = 0.0;
        while since < 2.0 * fall {
            stepped -= step * (stepped / leak + hyperbola * stepped * stepped);
            since += step;
            let exact = gated.fallen(Strike { quick: 0.0, slow: start }, since, fall);
            let within = 0.01;
            assert!((stepped / exact - 1.0).abs() < within, "{since}: {stepped} against {exact}");
        }
    }

    /// A note struck while the last still glows starts from the light the last left, at any Memory.
    #[test]
    fn a_new_strike_starts_from_the_light_the_last_left() {
        for memory in [0.0, 1.0] {
            let gated = cell(memory, CellLighting::WhileHeld);
            let mut cell_memory = EnvelopeMemory::default();
            let mut first = gated.start(&mut cell_memory, FULL_VELOCITY, 0.0);
            let (held, later) = (0.1, 0.12);
            cell_memory.note_released(0.0, held);
            let left = gated.level(&mut first, NoteTime { age: later, released: Some(held) });
            let second = gated.start(&mut cell_memory, FULL_VELOCITY, later);
            assert!(
                (second.start_level - left).abs() < f64::EPSILON,
                "{memory}: {} against {left}",
                second.start_level
            );
        }
    }

    /// A cell played hard falls more slowly at full Memory, and as fast as rested at Memory 0.
    #[test]
    fn a_tired_cell_falls_more_slowly_as_far_as_its_memory_reaches() {
        let tired_fall = |memory: f64| {
            let gated = cell(memory, CellLighting::WhileHeld);
            let mut cell_memory = EnvelopeMemory::default();
            let (notes, apart) = (8, 1.5);
            for note in 0..notes {
                let began = note as f64 * apart;
                gated.start(&mut cell_memory, FULL_VELOCITY, began);
                cell_memory.note_released(began, began + HELD);
            }
            (
                gated.start(&mut cell_memory, FULL_VELOCITY, notes as f64 * apart).fall,
                fall_of(&gated),
            )
        };
        let (tired, rested) = tired_fall(1.0);
        let slower = 1.5;
        assert!(tired > slower * rested, "tired {tired}, rested {rested}");
        let (tired, rested) = tired_fall(0.0);
        assert!((tired - rested).abs() < f64::EPSILON, "tired {tired}, rested {rested}");
    }
}
