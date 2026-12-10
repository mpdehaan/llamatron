// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The low-pass gate's settings as an object, written once for both places it stands in: what lights it and a flash's
//! length, what it shuts, the sound it is fed and a ping's length, its Resonance, Open cutoff and Key track, and its
//! cell's Response, Memory, Age and Stability. Each place says its type's name and its own choices of what lights the
//! gate and what it shuts.

use std::marker::PhantomData;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::Row;
use llamatron_core::editing::shown::Shown;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::Word;
use llamatron_strings::synths;

use super::{
    GateLight, GateMode, GatePart, GateSettings, GateSignal, AGE, GATE_KEY_TRACK, GATE_MODE,
    GATE_MODE_IN_AMP, GATE_RESONANCE, IN_AMP, IN_FILTER, MEMORY, OPEN, PING_TIME, RESPONSE, SIGNAL,
    STABILITY, TRIGGER, TRIGGER_IN_AMP, TRIGGER_TIME,
};
use crate::constants::spec;
use crate::settings::{part_data, Chosen, Whole, Written};
use crate::synth::one_column_tab;
use crate::Setting;

impl Word for GateLight {
    const ALL: &'static [GateLight] =
        &[GateLight::Flash, GateLight::Key, GateLight::Env1, GateLight::Env2, GateLight::Env3];
    const WORDS: &'static [&'static str] =
        &[spec::TRIGGER, spec::GATE, spec::ENV1, spec::ENV2, spec::ENV3];
}

impl Word for GateMode {
    const ALL: &'static [GateMode] = &[GateMode::Both, GateMode::Lowpass, GateMode::Vca];
    const WORDS: &'static [&'static str] = &[spec::BOTH, spec::LOWPASS, spec::VCA];
}

impl Word for GateSignal {
    const ALL: &'static [GateSignal] =
        &[GateSignal::Oscillator, GateSignal::Ping, GateSignal::Both];
    const WORDS: &'static [&'static str] = &[spec::OSCILLATOR, spec::PING, spec::BOTH];
}

/// The place a gate stands in: its type's name there, its choices of what lights it and what it shuts, and the tab its
/// settings are drawn on.
pub trait GatePlace: Clone + Copy + std::fmt::Debug + PartialEq + 'static {
    const NAME: &'static str;
    const TRIGGER: &'static Setting;
    const GATE_MODE: &'static Setting;
    const TAB: &'static str;
}

/// The Filter's place, where the gate is the filter and the Amp still follows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InFilter;

impl GatePlace for InFilter {
    const NAME: &'static str = IN_FILTER.name;
    const TRIGGER: &'static Setting = &TRIGGER;
    const GATE_MODE: &'static Setting = &GATE_MODE;
    const TAB: &'static str = synths::MSG_FILTER_TAB;
}

/// The Amp's place, where the gate is the note's last stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InAmp;

impl GatePlace for InAmp {
    const NAME: &'static str = IN_AMP.name;
    const TRIGGER: &'static Setting = &TRIGGER_IN_AMP;
    const GATE_MODE: &'static Setting = &GATE_MODE_IN_AMP;
    const TAB: &'static str = synths::MSG_AMP_TAB;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LowPassGate<P: GatePlace> {
    trigger: Chosen<GateLight>,
    trigger_time: Whole,
    gate_mode: Chosen<GateMode>,
    signal: Chosen<GateSignal>,
    ping_time: Whole,
    resonance: Whole,
    open: Whole,
    key_track: Whole,
    response: Whole,
    memory: Whole,
    age: Whole,
    stability: Whole,
    place: PhantomData<P>,
}

/// The gate in the Filter's place, and in the Amp's.
pub type GateInFilter = LowPassGate<InFilter>;
pub type GateInAmp = LowPassGate<InAmp>;

impl<P: GatePlace> LowPassGate<P> {
    /// What lights it: a flash, the key, or an envelope its place offers.
    pub fn trigger(&self) -> GateLight {
        self.trigger.played()
    }

    pub fn set_trigger(&mut self, light: Option<GateLight>) -> Result<(), Refusal> {
        self.trigger.set(light)
    }

    /// A flash's length, in tenths of a millisecond.
    pub fn trigger_time(&self) -> i64 {
        self.trigger_time.played()
    }

    pub fn set_trigger_time(&mut self, tenths: Option<i64>) -> Result<(), Refusal> {
        self.trigger_time.set(tenths)
    }

    /// What it shuts: loudness, cutoff, or both, as its place offers.
    pub fn gate_mode(&self) -> GateMode {
        self.gate_mode.played()
    }

    pub fn set_gate_mode(&mut self, mode: Option<GateMode>) -> Result<(), Refusal> {
        self.gate_mode.set(mode)
    }

    /// The sound it is fed.
    pub fn signal(&self) -> GateSignal {
        self.signal.played()
    }

    pub fn set_signal(&mut self, signal: Option<GateSignal>) -> Result<(), Refusal> {
        self.signal.set(signal)
    }

    /// A ping's length, in tenths of a millisecond.
    pub fn ping_time(&self) -> i64 {
        self.ping_time.played()
    }

    pub fn set_ping_time(&mut self, tenths: Option<i64>) -> Result<(), Refusal> {
        self.ping_time.set(tenths)
    }

    /// Its resonance, in percent.
    pub fn resonance(&self) -> i64 {
        self.resonance.played()
    }

    pub fn set_resonance(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.resonance.set(percent)
    }

    /// Its cutoff wide open, in hertz.
    pub fn open(&self) -> i64 {
        self.open.played()
    }

    pub fn set_open(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.open.set(hertz)
    }

    /// How far its open cutoff follows the note, in percent.
    pub fn key_track(&self) -> i64 {
        self.key_track.played()
    }

    pub fn set_key_track(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.key_track.set(percent)
    }

    /// How lazy its cell is, in percent, from fast to lazy.
    pub fn response(&self) -> i64 {
        self.response.played()
    }

    pub fn set_response(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.response.set(percent)
    }

    /// How much its cell remembers being lit, in percent.
    pub fn memory(&self) -> i64 {
        self.memory.played()
    }

    pub fn set_memory(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.memory.set(percent)
    }

    /// How worn its cell is, in percent.
    pub fn age(&self) -> i64 {
        self.age.played()
    }

    pub fn set_age(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.age.set(percent)
    }

    /// How steady its cell is from note to note, in percent.
    pub fn stability(&self) -> i64 {
        self.stability.played()
    }

    pub fn set_stability(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.stability.set(percent)
    }

    /// Its cell's Response as a share, which the Clean amp beside a gate in the Amp's place opens along.
    pub fn response_share(&self) -> f64 {
        self.response.as_read()
    }

    /// The gate as the voice plays it, at a sample rate.
    pub fn compiled(&self, rate: f64) -> GatePart {
        let settings = GateSettings {
            light: self.trigger(),
            mode: self.gate_mode(),
            signal: self.signal(),
            resonance: self.resonance.as_read(),
            response: self.response.as_read(),
            age: self.age.as_read(),
            stability: self.stability.as_read(),
            memory: self.memory.as_read(),
            flash: self.trigger_time.as_read(),
            ping: self.ping_time.as_read(),
            open: self.open.as_read(),
            key_track: self.key_track.as_read(),
        };
        GatePart::of(settings, rate)
    }

    /// The numbers it holds, in its description's order after its Trigger time, Mode, Signal and Ping time.
    fn numbers(&self) -> Vec<Whole> {
        vec![
            self.resonance,
            self.open,
            self.key_track,
            self.response,
            self.memory,
            self.age,
            self.stability,
        ]
    }
}

impl<P: GatePlace> Edited for LowPassGate<P> {
    fn from_data(data: &Data) -> LowPassGate<P> {
        LowPassGate {
            trigger: Chosen::read(P::TRIGGER, data),
            trigger_time: Whole::read(&TRIGGER_TIME, data),
            gate_mode: Chosen::read(P::GATE_MODE, data),
            signal: Chosen::read(&SIGNAL, data),
            ping_time: Whole::read(&PING_TIME, data),
            resonance: Whole::read(&GATE_RESONANCE, data),
            open: Whole::read(&OPEN, data),
            key_track: Whole::read(&GATE_KEY_TRACK, data),
            response: Whole::read(&RESPONSE, data),
            memory: Whole::read(&MEMORY, data),
            age: Whole::read(&AGE, data),
            stability: Whole::read(&STABILITY, data),
            place: PhantomData,
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.trigger.write(&mut written);
        self.trigger_time.write(&mut written);
        self.gate_mode.write(&mut written);
        self.signal.write(&mut written);
        self.ping_time.write(&mut written);
        for setting in self.numbers() {
            setting.write(&mut written);
        }
        part_data(P::NAME, written)
    }

    fn tabs(&self) -> Vec<Tab<LowPassGate<P>, ()>> {
        let rows = vec![
            self.trigger.row(|o: &LowPassGate<P>| &o.trigger, |o, v| o.set_trigger(v)),
            // A flash's length acts only while a flash lights the gate.
            shown_when(
                self.trigger_time
                    .row(|o: &LowPassGate<P>| &o.trigger_time, |o, v| o.set_trigger_time(v)),
                |o| o.trigger() == GateLight::Flash,
            ),
            self.gate_mode.row(|o: &LowPassGate<P>| &o.gate_mode, |o, v| o.set_gate_mode(v)),
            self.signal.row(|o: &LowPassGate<P>| &o.signal, |o, v| o.set_signal(v)),
            // A ping's length acts only while a ping is in the Signal.
            shown_when(
                self.ping_time.row(|o: &LowPassGate<P>| &o.ping_time, |o, v| o.set_ping_time(v)),
                |o| o.signal() != GateSignal::Oscillator,
            ),
            self.resonance.row(|o: &LowPassGate<P>| &o.resonance, |o, v| o.set_resonance(v)),
            self.open.row(|o: &LowPassGate<P>| &o.open, |o, v| o.set_open(v)),
            self.key_track.row(|o: &LowPassGate<P>| &o.key_track, |o, v| o.set_key_track(v)),
            self.response.row(|o: &LowPassGate<P>| &o.response, |o, v| o.set_response(v)),
            self.memory.row(|o: &LowPassGate<P>| &o.memory, |o, v| o.set_memory(v)),
            self.age.row(|o: &LowPassGate<P>| &o.age, |o, v| o.set_age(v)),
            self.stability.row(|o: &LowPassGate<P>| &o.stability, |o, v| o.set_stability(v)),
        ];
        one_column_tab(P::TAB, rows)
    }
}

/// A row shown only while the gate's settings say it acts.
fn shown_when<P: GatePlace>(
    mut row: Row<LowPassGate<P>, ()>,
    acts: fn(&LowPassGate<P>) -> bool,
) -> Row<LowPassGate<P>, ()> {
    row.shown = Shown::when(acts);
    row
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_gates_settings_come_back_from_their_data_with_defaults_left_out() {
        let lazy = 90;
        let set = part_of(
            IN_FILTER.name,
            &[(spec::TRIGGER, Data::text(spec::ENV2)), (spec::RESPONSE, Data::whole(lazy))],
        );
        a_round_trip_keeps_what_is_set::<GateInFilter>(&set);
        let starting = GateInAmp::from_data(&part_of(IN_AMP.name, &[]));
        assert_eq!(starting.to_data(), part_of(IN_AMP.name, &[]));
    }

    #[test]
    fn a_gate_in_the_amps_place_refuses_what_only_the_filters_place_offers() {
        let mut in_amp = GateInAmp::from_data(&part_of(IN_AMP.name, &[]));
        assert!(in_amp.set_trigger(Some(GateLight::Env1)).is_ok());
        assert!(
            in_amp.set_trigger(Some(GateLight::Env2)).is_err(),
            "Env 2 lights only the filter's"
        );
        let mut in_filter = GateInFilter::from_data(&part_of(IN_FILTER.name, &[]));
        assert!(in_filter.set_gate_mode(Some(GateMode::Vca)).is_err(), "VCA shuts only the amp's");
        assert!(in_filter.set_trigger(Some(GateLight::Env3)).is_ok());
    }
}
