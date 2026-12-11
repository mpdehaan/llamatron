// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The low-pass gate's settings as an object, written once for both places it stands in: what lights it and a flash's
//! length, what it shuts, the sound it is fed and a ping's length, its Resonance, Open cutoff and SettingDeclaration track, and its
//! cell's Response, Memory, Age and Stability. Each place says its type's name and its own choices of what lights the
//! gate and what it shuts.

use std::marker::PhantomData;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{Described, Entry, Layout};
use llamatron_core::editing::kinds::choice::Choice;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::Word;
use llamatron_core::units::{seconds_from_tenths, share};
use llamatron_strings::synths;

use super::{
    GateLight, GateMode, GatePart, GateSettings, GateSignal, AGE, GATE_KEY_TRACK, GATE_MODE,
    GATE_MODE_IN_AMP, GATE_RESONANCE, IN_AMP, IN_FILTER, MEMORY, OPEN, PING_TIME, RESPONSE, SIGNAL,
    STABILITY, TRIGGER, TRIGGER_IN_AMP, TRIGGER_TIME,
};
use crate::constants::spec;
use crate::settings::part_heading;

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
pub trait GatePlace: Clone + std::fmt::Debug + PartialEq + 'static {
    const NAME: &'static str;
    const TRIGGER: &'static SettingDeclaration<Choice<GateLight>>;
    const GATE_MODE: &'static SettingDeclaration<Choice<GateMode>>;
    const TAB: &'static str;
}

/// The Filter's place, where the gate is the filter and the Amp still follows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InFilter;

impl GatePlace for InFilter {
    const NAME: &'static str = IN_FILTER.name;
    const TRIGGER: &'static SettingDeclaration<Choice<GateLight>> = &TRIGGER;
    const GATE_MODE: &'static SettingDeclaration<Choice<GateMode>> = &GATE_MODE;
    const TAB: &'static str = synths::MSG_FILTER_TAB;
}

/// The Amp's place, where the gate is the note's last stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InAmp;

impl GatePlace for InAmp {
    const NAME: &'static str = IN_AMP.name;
    const TRIGGER: &'static SettingDeclaration<Choice<GateLight>> = &TRIGGER_IN_AMP;
    const GATE_MODE: &'static SettingDeclaration<Choice<GateMode>> = &GATE_MODE_IN_AMP;
    const TAB: &'static str = synths::MSG_AMP_TAB;
}

#[derive(Clone, Debug, PartialEq)]
pub struct LowPassGate<P: GatePlace> {
    settings: Settings,
    place: PhantomData<P>,
}

/// The gate in the Filter's place, and in the Amp's.
pub type GateInFilter = LowPassGate<InFilter>;
pub type GateInAmp = LowPassGate<InAmp>;

impl<P: GatePlace> LowPassGate<P> {
    /// Its cell's Response as a share, which the Clean amp beside a gate in the Amp's place opens along.
    pub fn response_share(&self) -> f64 {
        share(self.get(&RESPONSE))
    }

    /// The gate as the voice plays it, at a sample rate.
    pub fn compiled(&self, rate: f64) -> GatePart {
        let settings = GateSettings {
            light: self.get(P::TRIGGER),
            mode: self.get(P::GATE_MODE),
            signal: self.get(&SIGNAL),
            resonance: share(self.get(&GATE_RESONANCE)),
            response: share(self.get(&RESPONSE)),
            age: share(self.get(&AGE)),
            stability: share(self.get(&STABILITY)),
            memory: share(self.get(&MEMORY)),
            flash: seconds_from_tenths(self.get(&TRIGGER_TIME)),
            ping: seconds_from_tenths(self.get(&PING_TIME)),
            open: self.get(&OPEN) as f64,
            key_track: share(self.get(&GATE_KEY_TRACK)),
        };
        GatePart::of(settings, rate)
    }

    /// Whether a flash lights it, so that a flash's length acts.
    fn is_flashed(&self) -> bool {
        self.get(P::TRIGGER) == GateLight::Flash
    }

    /// Whether a ping is in its Signal, so that a ping's length acts.
    fn is_pinged(&self) -> bool {
        self.get(&SIGNAL) != GateSignal::Oscillator
    }
}

impl<P: GatePlace> Described for LowPassGate<P> {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    fn of(settings: Settings) -> LowPassGate<P> {
        LowPassGate { settings, place: PhantomData }
    }

    fn layout() -> Layout<LowPassGate<P>> {
        Layout::column(
            P::TAB,
            vec![
                Entry::of(P::TRIGGER),
                Entry::of(&TRIGGER_TIME).when(LowPassGate::is_flashed),
                Entry::of(P::GATE_MODE),
                Entry::of(&SIGNAL),
                Entry::of(&PING_TIME).when(LowPassGate::is_pinged),
                Entry::of(&GATE_RESONANCE),
                Entry::of(&OPEN),
                Entry::of(&GATE_KEY_TRACK),
                Entry::of(&RESPONSE),
                Entry::of(&MEMORY),
                Entry::of(&AGE),
                Entry::of(&STABILITY),
            ],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(P::NAME)
    }
}
