// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The envelope parts a voice's three slots hold (.claude/notes/synthesis/ENVELOPES.md, CHIP_ENVELOPES.md): the snappy
//! ADSR, AR and ASR, the SID chip's own ADSR from its rate table, the vactrol with its hyperbolic fall, age and stability,
//! the acid bass's gate with its accent and charging capacitor, and the handheld chip's sixteen steps.
//!
//! Each answers a level from 0 to about 1 at a time into its note, in closed form, so that no sample ever depends on the
//! chunk it falls in. Env1 is the amp, Env2 the filter's sweep and Env3 the pitch envelope.

pub mod acid_gate;
pub mod adsr;
pub mod ar;
pub mod asr;
pub mod chip_fall;
pub mod chip_steps;
pub mod sid_adsr;
#[cfg(test)]
mod tests;
pub mod texts;
pub mod vactrol;

/// The envelopes a voice has, Env 1 to Env 3, and each one's place among them.
pub const ENVELOPE_COUNT: usize = 3;
pub const ENV1_PLACE: usize = 0;
pub const ENV2_PLACE: usize = 1;
pub const ENV3_PLACE: usize = 2;

use llamatron_names::spec;
use llamatron_strings::marks;
use rmpv::Value;

use crate::dsp::MAX_VELOCITY;
use crate::parts::synth::photocell::Cell;
use crate::parts::{Control, Part, Preset, Setting};
use crate::protocol::values::{number, word};
use crate::registry::{self, Registered};

/// A level too quiet to hear, below which an envelope is done.
pub(crate) const SILENT: f64 = 1e-4;
const T60: f64 = 6.908;
/// The shortest rise that does not click, half a millisecond, about 24 samples: as snappy as the quickest analog
/// envelopes, with no step at a note's start sharp enough to be heard as a tick.
pub(crate) const SHORTEST_ATTACK: f64 = 0.0005;
/// The shortest decay or release to -60 dB that does not click, 2 ms: its first sample falls by under a twelfth.
const SHORTEST_TIME: f64 = 0.002;
const CURVE_POWER: f64 = 5.64;
const TIMER_CURVE: f64 = 50.0;
const STRAIGHT: f64 = 1.0;
const SWELL_BEND: f64 = 5.0;
const SNAP_SPEED: f64 = 8.0;
const ACCENT_ATTACK: f64 = 0.001;
const END_FADE: f64 = 0.008;
const ACCENT_LOUDER: f64 = 0.7;
const ACCENT_DEEPER: f64 = 0.25;
const ENV_MOD_SHARE: f64 = 0.75;
const CHARGE_STEP: f64 = 0.35;
const CHARGE_SECONDS: f64 = 0.5;
const CHIP_TICKS: f64 = 64.0;
const CHIP_LEVELS: f64 = 15.0;
const CHIP_FADE: f64 = 0.005;
const SID_CLOCK: f64 = 985248.0;
const SID_PERIODS: [f64; 16] = [
    9.0, 32.0, 63.0, 95.0, 149.0, 220.0, 267.0, 313.0, 392.0, 977.0, 1954.0, 3126.0, 3907.0,
    11720.0, 19532.0, 31251.0,
];
const SID_TOP: f64 = 255.0;
const SID_SUSTAIN_STEP: f64 = 17.0;
const SID_DIVISIONS: [(f64, f64); 6] = [
    (93.0, 1.0),
    (54.0, 2.0),
    (26.0, 4.0),
    (14.0, 8.0),
    (6.0, 16.0),
    (0.0, 30.0),
];

/// What a note tells its envelope: its age and, once it has ended, its age then, in seconds.
#[derive(Clone, Copy)]
pub struct NoteTime {
    pub age: f64,
    pub released: Option<f64>,
}

/// What one voice's envelope keeps: its level where its note ended, a vactrol's start and drive, its rise and fall, an acid
/// accent, and whether it has fallen silent.
#[derive(Clone, Copy, Default)]
pub struct EnvelopeState {
    pub released_from: Option<f64>,
    /// Where the note's envelope starts from: 0 for a fresh note, or the level a restruck voice's envelope had reached,
    /// so that striking a note again never jumps to silence and clicks.
    pub start_level: f64,
    /// The level it gave last, which a restruck voice's envelope starts from.
    pub last: f64,
    pub drive: f64,
    pub rise: f64,
    pub hyperbola: f64,
    pub accented: bool,
    pub done: bool,
}

pub enum EnvelopePart {
    Adsr {
        attack: f64,
        hold: f64,
        decay: f64,
        sustain: f64,
        release: f64,
        snap: f64,
        target: Option<f64>,
        bend: Option<f64>,
        struck: bool,
    },
    SidAdsr {
        held: Vec<(f64, f64)>,
        release_step: f64,
    },
    /// A photoresistor cell, the vactrol's.
    Photocell(Cell),
    AcidGate {
        accent: f64,
        threshold: f64,
        sweep: f64,
        accent_decay: f64,
        amp_decay: f64,
        soft_attack: f64,
        resonance: f64,
    },
    ChipSteps {
        start_level: f64,
        pace: f64,
        up: bool,
    },
    ChipFall(chip_fall::ChipFall),
    /// No envelope: a level of nothing throughout, so that Env2 sweeps no filter and Env3 bends no pitch. Env1, the
    /// loudness, never holds it.
    Off,
}

/// What the acid gate and the vactrol remember across the notes of their instrument: the capacitor's charge, the cell's
/// light, and when each was left, in seconds on the voice's clock, with how many hits the vactrol has had.
#[derive(Clone, Copy, Default)]
pub struct EnvelopeMemory {
    pub charge: f64,
    pub charged_at: f64,
    pub left: f64,
    pub left_at: f64,
    pub hits: u64,
    /// The vactrol's last note: its state as it started, and when, from which its light at any later moment is worked out.
    pub last_note: Option<(EnvelopeState, f64)>,
    /// The vactrol cell's light history, 0 when rested to 1 when long lit, and when it was last worked out.
    pub history: f64,
    pub history_at: f64,
    /// When the vactrol's last note was released, once it has been, in seconds on the voice's clock.
    pub released_at: Option<f64>,
}

impl EnvelopeMemory {
    /// A note that began at a time was released at another: kept when it is the last note, so that a gated vactrol
    /// knows how long its light was held.
    pub fn note_released(&mut self, began: f64, released: f64) {
        if self
            .last_note
            .is_some_and(|(_, last_began)| last_began == began)
        {
            self.released_at = Some(released);
        }
    }
}

/// The envelope type that is no envelope, which Env2 and Env3 may hold.
pub const OFF: &str = spec::NONE;

/// An envelope part from its spec, built by its registry's entry; resonance is the filter's, which the acid gate's
/// capacitor is fed through. A type no entry holds is no envelope.
pub fn compiled(spec: &Value, resonance: f64) -> EnvelopePart {
    let named = word(spec, spec::TYPE, spec::ADSR);
    match registry::entry(REGISTRY, named) {
        Some(entry) => (entry.build)(spec, resonance),
        None => EnvelopePart::Off,
    }
}

/// How an envelope type is built: from its spec and the filter's resonance.
pub type Build = fn(&Value, f64) -> EnvelopePart;

pub static ATTACK_CURVE: Setting = Setting::new(
    spec::ATTACK_CURVE,
    texts::MSG_ATTACK_CURVE,
    Control::bounded(-100, 100, marks::MSG_SIGNED_NUMBER_SHOWN),
    Preset::Whole(50),
);

/// One envelope type as the program knows it: its name, its description beside its sound (none for Off), and how
/// it is built.
pub struct Entry {
    pub name: &'static str,
    pub part: Option<&'static Part>,
    pub build: Build,
}

impl Registered for Entry {
    fn name(&self) -> &'static str {
        self.name
    }

    fn part(&self) -> Option<&'static Part> {
        self.part
    }

    fn shown_name(&self) -> &'static str {
        self.part
            .map_or(texts::MSG_OFF_NAME, |part| part.shown_name)
    }
}

/// Every envelope type, the one list of them.
pub static REGISTRY: &[Entry] = &[
    Entry {
        name: acid_gate::ACID_GATE.name,
        part: Some(&acid_gate::ACID_GATE),
        build: acid_gate::compiled,
    },
    Entry {
        name: adsr::ADSR.name,
        part: Some(&adsr::ADSR),
        build: |spec, _resonance| adsr::compiled(spec, adsr::Shape::EveryStage),
    },
    Entry {
        name: ar::AR.name,
        part: Some(&ar::AR),
        build: |spec, _resonance| adsr::compiled(spec, adsr::Shape::Struck),
    },
    Entry {
        name: asr::ASR.name,
        part: Some(&asr::ASR),
        build: |spec, _resonance| adsr::compiled(spec, adsr::Shape::Held),
    },
    Entry {
        name: chip_fall::CHIP_FALL.name,
        part: Some(&chip_fall::CHIP_FALL),
        build: |spec, _resonance| chip_fall::compiled(spec),
    },
    Entry {
        name: chip_steps::CHIP_STEPS.name,
        part: Some(&chip_steps::CHIP_STEPS),
        build: |spec, _resonance| chip_steps::compiled(spec),
    },
    Entry {
        name: OFF,
        part: None,
        build: |_spec, _resonance| EnvelopePart::Off,
    },
    Entry {
        name: sid_adsr::SID_ADSR.name,
        part: Some(&sid_adsr::SID_ADSR),
        build: |spec, _resonance| sid_adsr::sid_adsr(spec),
    },
    Entry {
        name: vactrol::VACTROL.name,
        part: Some(&vactrol::VACTROL),
        build: |spec, _resonance| vactrol::vactrol(spec),
    },
];

/// Every envelope type a slot offers, each its name and its name on the picker, Off among them, which only Env 2 and
/// Env 3 may be.
pub fn offered() -> Vec<(&'static str, &'static str)> {
    registry::offered(REGISTRY)
}

/// The description of the envelope type of a name, where one is registered.
pub fn envelope(name: &str) -> Option<&'static Part> {
    registry::part(REGISTRY, name)
}

/// A number the spec holds, or None where it holds none.
fn spec_number(spec: &Value, key: &str) -> Option<f64> {
    spec.as_map()?
        .iter()
        .find(|(name, _)| name.as_str() == Some(key))
        .and_then(|(_, value)| {
            value
                .as_f64()
                .or_else(|| value.as_i64().map(|whole| whole as f64))
        })
}

impl EnvelopePart {
    /// Whether the envelope's accent adds a sweep of its own to the filter through Env 2, as the acid gate's does.
    pub fn accents(&self) -> bool {
        matches!(self, EnvelopePart::AcidGate { .. })
    }

    /// Whether the note's velocity is how hard the envelope is struck, rather than a level applied after it.
    pub fn takes_velocity(&self) -> bool {
        matches!(self, EnvelopePart::Photocell(_))
    }

    /// Start a note's envelope, from what its instrument remembers, seconds being the note's start on the voice clock; the
    /// acid gate returns its accent's extra filter depth and its short decay.
    pub fn start(
        &self,
        memory: &mut EnvelopeMemory,
        velocity: f64,
        seconds: f64,
    ) -> (EnvelopeState, f64, Option<f64>) {
        let mut state = EnvelopeState::default();
        match self {
            EnvelopePart::Photocell(cell) => (cell.start(memory, velocity, seconds), 0.0, None),
            EnvelopePart::AcidGate {
                accent,
                threshold,
                sweep,
                accent_decay,
                resonance,
                ..
            } => {
                let accented = (velocity * MAX_VELOCITY).round() >= *threshold;
                memory.charge *= (-(seconds - memory.charged_at) / CHARGE_SECONDS).exp();
                memory.charged_at = seconds;
                state.accented = accented;
                if !accented {
                    return (state, 0.0, None);
                }
                memory.charge = (memory.charge + CHARGE_STEP * sweep * resonance).min(1.0);
                (
                    state,
                    ACCENT_DEEPER * accent + memory.charge * ENV_MOD_SHARE,
                    Some(*accent_decay),
                )
            }
            _ => (state, 0.0, None),
        }
    }

    /// The envelope's level at a time into its note; short, when given, is a decay an accent forces in place of the
    /// envelope's own. Marks the state done once the note has fallen silent.
    #[inline]
    pub fn level(&self, state: &mut EnvelopeState, note: NoteTime, short: Option<f64>) -> f64 {
        let level = self.level_now(state, note, short);
        state.last = level;
        level
    }

    fn level_now(&self, state: &mut EnvelopeState, note: NoteTime, short: Option<f64>) -> f64 {
        match self {
            EnvelopePart::Adsr { .. } => self.adsr_level(state, note, short),
            EnvelopePart::SidAdsr { held, release_step } => {
                sid_adsr::sid_level(held, *release_step, state, note)
            }
            EnvelopePart::Photocell(cell) => cell.level(state, note),
            EnvelopePart::AcidGate {
                accent,
                accent_decay,
                amp_decay,
                soft_attack,
                ..
            } => acid_gate::acid_level(
                state,
                note,
                *accent,
                *accent_decay,
                *amp_decay,
                *soft_attack,
            ),
            EnvelopePart::ChipSteps {
                start_level,
                pace,
                up,
            } => chip_steps::chip_level(state, note, *start_level, *pace, *up),
            EnvelopePart::ChipFall(fall) => fall.level(state, note),
            EnvelopePart::Off => 0.0,
        }
    }
}
