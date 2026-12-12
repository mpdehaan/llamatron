// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The low-pass gate: one photoresistor that sets both loudness and cutoff, lit by a lamp, so that a note closes and
//! darkens at once, as a struck or plucked thing fades. It stands in either of two places of a voice: the Filter's, where
//! the Amp still follows it, or the Amp's, where it is the note's last stage and always closes when the note ends.
//!
//! Every gate is the same module. Its Trigger chooses what lights it: a flash at each note (Trigger), the lamp held while
//! the key is (Gate), or an envelope's level (Env 1, and on the Filter tab Env 2 and Env 3). Its own cell, the vactrol of
//! the Envelopes tab with the same Response, Memory, Age and Stability, answers a flash or a held lamp; an envelope
//! plugged in is smoothed by the cell's rise and fall, as on the hardware, where the envelope only lights the lamp.
//! VCA is loudness alone; Lowpass the cutoff alone through a resonant two-pole, so that a falling cutoff rings a pitch that
//! drops as the gate closes; Both loudness and a one-pole's cutoff together, the classic pluck. The Signal is the sound
//! coming in, a Ping alone (a short pulse each note, rung through the gate), or both; key tracking moves the open cutoff
//! with the note, so that a pinged gate plays in tune.

use std::f64::consts::LN_10;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;

use super::settings::{GateInAmp, GateInFilter};
use crate::constants::spec;
use crate::dsp::cutoff::{octaves_ratio, prewarped};
use crate::dsp::{
    flushed, COEFFICIENT_STEP, HIGHEST_SHARE, LOWEST_CUTOFF, MIDDLE_C, SEMITONES_AN_OCTAVE,
};
use crate::synth::envelopes::drawing::Stage;
use crate::synth::envelopes::{
    EnvelopeMemory, EnvelopeState, NoteTime, ENV1_PLACE, ENV2_PLACE, ENV3_PLACE, ENVELOPE_COUNT,
};
use crate::synth::photocell::{self, Cell, CellSettings, Lit};
use crate::values::word;

/// The cell's light as conductance: how sharply it opens with the lamp's brightness, its resistance lit and dark, and the
/// divider it makes the loudness with.
const CELL_POWER: f64 = 1.4;
const LIT_OHMS: f64 = 5000.0;
const DARK_OHMS: f64 = 1.0e7;
const DIVIDER_OHMS: f64 = 10000.0;
/// The two-pole's least and most resonance, as Q.
const LEAST_GATE_Q: f64 = 0.5;
const MOST_GATE_Q: f64 = 25.0;
/// How loud a ping strikes the gate, at full velocity.
const PING_LEVEL: f64 = 0.45;
/// A light too faint to be heard through the gate, -80 dB, at which a gate lit by an envelope has closed.
const DARK_LIGHT: f64 = 1e-4;
/// The gate's filter's two stages, and the cells in series in its divider, two.
const STAGES: usize = 2;
const CELLS: f64 = 2.0;
/// The sample rate a gate is drawn at: its cell answers in seconds, the same at any rate.
const ANY_RATE: f64 = 1.0;

/// How the gate shapes the sound: loudness, cutoff, or both.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GateMode {
    Vca,
    Lowpass,
    Both,
}

/// What lights the gate: its own cell, struck or held, or an envelope's level by its place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GateTrigger {
    Cell,
    Envelope(usize),
}

/// How hard a note starts on the gate, from 0 to 1, and when, in seconds on the voice clock.
#[derive(Clone, Copy)]
pub struct GateStart {
    pub velocity: f64,
    pub seconds: f64,
}

/// What the gate reads of its note at one sample: how many samples into the note, its pitch and level, the cutoff
/// moved in octaves, and the gate's light from 0 to about 1.
#[derive(Clone, Copy)]
pub struct GateNote {
    pub place: f64,
    pub pitch: f64,
    pub level: f64,
    pub octaves: f64,
    pub light: f64,
}

/// What one voice's gate keeps: its filter's stages and coefficient, its cell, and the light an envelope has lit it to.
#[derive(Clone, Copy, Default)]
pub struct GateState {
    stages: [f64; STAGES],
    g: f64,
    countdown: usize,
    cell: EnvelopeState,
    light: f64,
}

/// A low-pass gate as a patch compiles it.
pub struct GatePart {
    pub mode: GateMode,
    pub trigger: GateTrigger,
    damping: f64,
    open: f64,
    key_track: f64,
    pub feeds_oscillator: bool,
    feeds_ping: bool,
    ping_samples: f64,
    rate: f64,
    /// The gate's own vactrol, answering a flash or a held lamp.
    cell: Cell,
    /// How far a sample moves the light toward a brighter or a dimmer envelope: the cell's rise and its fall.
    rise_share: f64,
    fall_share: f64,
}

/// What lights a gate, as its Trigger names it: a flash at each note, the key held, or an envelope's level.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GateLight {
    Flash,
    Key,
    Env1,
    Env2,
    Env3,
}

impl GateLight {
    /// What lights the gate as its sound reads it: its own cell, or an envelope by its place.
    fn trigger(self) -> GateTrigger {
        match self {
            GateLight::Flash | GateLight::Key => GateTrigger::Cell,
            GateLight::Env1 => GateTrigger::Envelope(ENV1_PLACE),
            GateLight::Env2 => GateTrigger::Envelope(ENV2_PLACE),
            GateLight::Env3 => GateTrigger::Envelope(ENV3_PLACE),
        }
    }

    /// How the gate's own cell is lit: held while the key is on Gate, else struck by a flash.
    fn lit(self) -> Lit {
        match self {
            GateLight::Key => Lit::WhileHeld,
            _ => Lit::ByFlash,
        }
    }
}

/// The sound a gate is fed: the oscillators, a ping at each note, or both.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GateSignal {
    Oscillator,
    Ping,
    Both,
}

/// A gate's settings as its sound reads them, from its object (`settings.rs`): what lights it and what it shapes, the
/// sound it is fed, its resonance, Response, Age, Stability and Memory as shares, its flash and ping in seconds, and
/// its open cutoff in hertz with its key tracking as a share.
#[derive(Clone, Copy, Debug)]
pub struct GateSettings {
    pub light: GateLight,
    pub mode: GateMode,
    pub signal: GateSignal,
    pub resonance: f64,
    pub response: f64,
    pub age: f64,
    pub stability: f64,
    pub memory: f64,
    pub flash: f64,
    pub ping: f64,
    pub open: f64,
    pub key_track: f64,
}

impl GatePart {
    /// A gate from its spec, as the place it stands in reads it, or None for a spec of another type.
    pub fn compiled(spec: &Data, rate: f64) -> Option<GatePart> {
        // The gate stands in the Filter's place under its own name, and in the Amp's under the Amp's.
        match word(spec, spec::TYPE, spec::NONE) {
            named if named == super::IN_FILTER.name => {
                Some(GateInFilter::from_data(spec).compiled(rate))
            }
            named if named == super::IN_AMP.name => Some(GateInAmp::from_data(spec).compiled(rate)),
            _ => None,
        }
    }

    /// A gate from its settings as its sound reads them, at a sample rate.
    pub fn of(settings: GateSettings, rate: f64) -> GatePart {
        let resonance = settings.resonance.clamp(0.0, 1.0);
        let (rise, fall) = photocell::cell_times(settings.response, settings.age);
        let (rested_rise, rested_fall) = photocell::rested_times(settings.response);
        // The gate's own cell is struck by a flash as long as its Trigger time, or held while the key is on Gate.
        let cell = Cell::of(&CellSettings {
            rise: rested_rise,
            fall: rested_fall,
            age: settings.age,
            stability: settings.stability,
            memory: settings.memory,
            lit: settings.light.lit(),
            flash: settings.flash,
        });
        GatePart {
            mode: settings.mode,
            trigger: settings.light.trigger(),
            damping: 1.0 / (LEAST_GATE_Q + resonance * (MOST_GATE_Q - LEAST_GATE_Q)),
            open: settings.open,
            key_track: settings.key_track,
            feeds_oscillator: settings.signal != GateSignal::Ping,
            feeds_ping: settings.signal != GateSignal::Oscillator,
            ping_samples: settings.ping * rate,
            rate,
            cell,
            rise_share: 1.0 - (-1.0 / (rise * rate)).exp(),
            fall_share: 1.0 - (-LN_10 / (fall * rate)).exp(),
        }
    }

    /// The gate's light through a note, which opens its loudness and its cutoff together, drawn from its spec where its
    /// own cell lights it; None where an envelope lights it (that envelope is drawn on its own tab) or the spec is no
    /// gate's.
    pub fn drawn(spec: &Data) -> Option<Vec<Stage>> {
        let gate = GatePart::compiled(spec, ANY_RATE)?;
        (gate.trigger == GateTrigger::Cell).then(|| gate.cell.drawn())
    }

    /// Whether an envelope, by its place, lights this gate, so that the voice works it out.
    pub fn reads_envelope(&self, place: usize) -> bool {
        self.trigger == GateTrigger::Envelope(place)
    }

    /// Start a note on the gate: its cell struck from what the instrument's gate remembers, its filter left as it was.
    pub fn start(&self, state: &mut GateState, memory: &mut EnvelopeMemory, start: GateStart) {
        if self.trigger == GateTrigger::Cell {
            state.cell = self.cell.start(memory, start.velocity, start.seconds);
        }
        state.light = 0.0;
    }

    /// The gate's light at a time into its note: its cell's, or the lighting envelope's level smoothed by the cell, the
    /// envelopes' levels given with velocity.
    #[inline]
    pub fn light(
        &self,
        state: &mut GateState,
        note: NoteTime,
        envelopes: &[f64; ENVELOPE_COUNT],
    ) -> f64 {
        match self.trigger {
            GateTrigger::Cell => {
                let level = self.cell.level(&mut state.cell, note);
                state.cell.last = level;
                level
            }
            GateTrigger::Envelope(place) => {
                let target = envelopes[place];
                let share = if target > state.light { self.rise_share } else { self.fall_share };
                state.light += (target - state.light) * share;
                state.light
            }
        }
    }

    /// Whether the gate has closed for good: its own cell gone dark, or its envelope done and its light faded after it.
    pub fn is_done(&self, state: &GateState, envelopes_done: &[bool; ENVELOPE_COUNT]) -> bool {
        match self.trigger {
            GateTrigger::Cell => state.cell.done,
            GateTrigger::Envelope(place) => envelopes_done[place] && state.light < DARK_LIGHT,
        }
    }

    /// One sample of the sound coming in through the gate, at its note.
    #[inline]
    pub fn process(&self, state: &mut GateState, input: f64, note: GateNote) -> f64 {
        let light = note.light;
        let mut source = if self.feeds_oscillator { input } else { 0.0 };
        if self.feeds_ping && note.place >= 0.0 && note.place < self.ping_samples {
            source += PING_LEVEL * note.level;
        }
        let conductance = light.max(0.0).powf(CELL_POWER) / LIT_OHMS + 1.0 / DARK_OHMS;
        if self.mode == GateMode::Vca {
            return source * gain(conductance);
        }
        if state.countdown == 0 {
            let opened = self.open
                * octaves_ratio(self.key_track * (note.pitch - MIDDLE_C) / SEMITONES_AN_OCTAVE);
            let cutoff = (opened * conductance * LIT_OHMS * octaves_ratio(note.octaves))
                .clamp(LOWEST_CUTOFF, HIGHEST_SHARE * self.rate);
            state.g = prewarped(cutoff / self.rate);
            state.countdown = COEFFICIENT_STEP;
        }
        state.countdown -= 1;
        let g = state.g;
        let out = if self.mode == GateMode::Both {
            let share = g / (1.0 + g);
            let moved = (source - state.stages[0]) * share;
            let out = moved + state.stages[0];
            state.stages[0] = out + moved;
            out * gain(conductance)
        } else {
            let [first, second] = state.stages;
            let high =
                (source - (self.damping + g) * first - second) / (1.0 + self.damping * g + g * g);
            let band = g * high + first;
            let low = g * band + second;
            state.stages[0] = g * high + band;
            state.stages[1] = g * band + low;
            low
        };
        for stage in state.stages.iter_mut() {
            *stage = flushed(*stage);
        }
        out
    }
}

/// The loudness a conductance gives through the divider, 1 at full light.
fn gain(conductance: f64) -> f64 {
    let full = DIVIDER_OHMS / (DIVIDER_OHMS + CELLS * LIT_OHMS);
    DIVIDER_OHMS / (DIVIDER_OHMS + CELLS / conductance) / full
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::cutoff::exactly;
    use crate::dsp::testing::{difference_decibels, saw, sine, QUARTER_SECOND, RATE, SECOND};
    use crate::synth::envelopes::{ENV1_PLACE, ENV2_PLACE};

    /// No envelope lit, and Env 1 alone at full; and the level a gate's light comes out at least at its brightest.
    const DARK: [f64; ENVELOPE_COUNT] = [0.0; ENVELOPE_COUNT];
    const ENV1_FULL: [f64; ENVELOPE_COUNT] = [1.0, 0.0, 0.0];
    const OPENED: f64 = 0.5;

    /// A gate in the Amp's place, which offers every Mode, written as a set holds it.
    fn gate(pairs: &[(&str, Data)]) -> GatePart {
        let mut all = vec![(spec::TYPE.into(), crate::synth::low_pass_gate::IN_AMP.name.into())];
        all.extend(pairs.iter().map(|(key, value)| (Data::from(*key), value.clone())));
        GatePart::compiled(&Data::Map(all), RATE).expect("a low-pass gate")
    }

    /// A gate on its own Trigger flashes its cell at the note, opens, then closes for good by itself, with no envelope.
    #[test]
    fn a_gate_on_its_own_trigger_opens_then_closes() {
        let struck =
            gate(&[(spec::TRIGGER, spec::TRIGGER.into()), (spec::GATE_MODE, spec::VCA.into())]);
        let (mut state, mut memory) = (GateState::default(), EnvelopeMemory::default());
        struck.start(&mut state, &mut memory, GateStart { velocity: 1.0, seconds: 0.0 });
        let mut loudest: f64 = 0.0;
        // A slow cell's hyperbolic fall takes several seconds to go fully dark.
        let seconds = 12.0;
        for sample in 0..(seconds * RATE) as usize {
            let note = NoteTime { age: sample as f64 / RATE, released: None };
            loudest = loudest.max(struck.light(&mut state, note, &DARK));
        }
        assert!(loudest > OPENED, "{loudest}");
        assert!(struck.is_done(&state, &[false; ENVELOPE_COUNT]), "closed by itself");
    }

    /// A gate lit by an envelope follows it smoothed by its cell: it lags a sudden rise, and closes only once the envelope
    /// is done and its light has faded after it.
    #[test]
    fn a_gate_lit_by_an_envelope_follows_it_smoothed() {
        let laziest = 100;
        let lit =
            gate(&[(spec::TRIGGER, spec::ENV1.into()), (spec::RESPONSE, Data::whole(laziest))]);
        let mut state = GateState::default();
        let note = NoteTime { age: 0.0, released: None };
        let lagging = 0.1;
        let first = lit.light(&mut state, note, &ENV1_FULL);
        assert!(first > 0.0 && first < lagging, "{first}");
        for _ in 0..SECOND {
            lit.light(&mut state, note, &ENV1_FULL);
        }
        let env1_ended = [true, false, false];
        assert!(!lit.is_done(&state, &env1_ended), "still lit as the envelope ends");
        let faded_seconds = 5;
        for _ in 0..faded_seconds * SECOND {
            lit.light(&mut state, note, &DARK);
        }
        assert!(lit.is_done(&state, &env1_ended));
        assert!(lit.reads_envelope(ENV1_PLACE) && !lit.reads_envelope(ENV2_PLACE));
    }

    /// In VCA mode the gate only sets loudness: a steady signal comes out in proportion, unfiltered, louder with more light.
    #[test]
    fn a_vca_gate_sets_loudness_alone() {
        let vca = gate(&[(spec::GATE_MODE, spec::VCA.into())]);
        let mut state = GateState::default();
        let (place, middle_c, near) = (1_000.0, 60.0, 1e-3);
        let (dim, bright, signal) = (0.2, 1.0, 0.5);
        let note = GateNote { place, pitch: middle_c, level: 1.0, octaves: 0.0, light: dim };
        let quiet = vca.process(&mut state, signal, note);
        let loud = vca.process(&mut state, signal, GateNote { light: bright, ..note });
        assert!((loud - signal).abs() < near, "{loud}");
        assert!(quiet > 0.0 && quiet < loud);
    }

    /// A gate's filter, in either mode, worked out by the quick prewarped tangent and exp2 rather than the library's
    /// tangent and general power, sounds the same: a saw through it, its light and its cutoff swept, strays from the
    /// library's by under -120 dB of its level.
    #[test]
    fn a_gate_with_the_quick_curves_sounds_the_same() {
        let (note_hertz, level, middle_c, unheard) = (110.0, 0.5, 60.0, -120.0);
        let (light_hertz, sweep_hertz, sweep_octaves) = (2.0, 220.0, 0.7);
        for mode in [spec::LOWPASS, spec::BOTH] {
            let filtering = gate(&[(spec::GATE_MODE, mode.into())]);
            let heard = || {
                let mut state = GateState::default();
                (0..QUARTER_SECOND)
                    .map(|place| {
                        let note = GateNote {
                            place: place as f64,
                            pitch: middle_c,
                            level: 1.0,
                            octaves: sweep_octaves * sine(sweep_hertz, 1.0, place),
                            light: OPENED + OPENED * sine(light_hertz, 1.0, place),
                        };
                        let input = saw(note_hertz, level, place);
                        filtering.process(&mut state, input, note)
                    })
                    .collect::<Vec<f64>>()
            };
            let moved = difference_decibels(&heard(), &exactly(heard));
            assert!(moved < unheard, "{mode}: {moved:.1} dB");
        }
    }
}
