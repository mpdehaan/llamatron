// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of Basic's oscillators as its object holds it, written once for all of them: its Wave, none where it is off, its
//! Detune and Fine, and its Level. They differ only by their number, which fills their column's heading and their labels.

use llamatron_core::data::Data;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::word::ClosedSet;

use super::{DETUNE, FINE, LEVEL, WAVEFORM};
use crate::constants::spec;
use crate::settings::{Chosen, Whole, Written};
use crate::synth::oscillators::tables::Waveform;

/// An oscillator's Wave, or Off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OscillatorWave {
    Off,
    Square,
    Saw,
    Sine,
    Triangle,
    Pulse,
}

impl ClosedSet for OscillatorWave {
    const ALL: &'static [OscillatorWave] = &[
        OscillatorWave::Off,
        OscillatorWave::Square,
        OscillatorWave::Saw,
        OscillatorWave::Sine,
        OscillatorWave::Triangle,
        OscillatorWave::Pulse,
    ];
    const WORDS: &'static [&'static str] =
        &[spec::OFF, spec::SQUARE, spec::SAW, spec::SINE, spec::TRIANGLE, spec::PULSE];
}

impl OscillatorWave {
    /// The waveform it plays; None where it is off.
    pub fn waveform(self) -> Option<Waveform> {
        match self {
            OscillatorWave::Off => None,
            OscillatorWave::Square => Some(Waveform::Square),
            OscillatorWave::Saw => Some(Waveform::Saw),
            OscillatorWave::Sine => Some(Waveform::Sine),
            OscillatorWave::Triangle => Some(Waveform::Triangle),
            OscillatorWave::Pulse => Some(Waveform::Pulse),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BasicOscillator {
    wave: Chosen<OscillatorWave>,
    detune: Whole,
    fine: Whole,
    level: Whole,
}

impl BasicOscillator {
    /// The oscillator as an item of the list holds it; an item that is not a mapping holds nothing.
    pub fn read(item: &Data) -> BasicOscillator {
        BasicOscillator {
            wave: Chosen::read(&WAVEFORM, item),
            detune: Whole::read(&DETUNE, item),
            fine: Whole::read(&FINE, item),
            level: Whole::read(&LEVEL, item),
        }
    }

    /// An oscillator holding nothing of its own, off.
    pub fn unset() -> BasicOscillator {
        BasicOscillator::read(&Data::Null)
    }

    pub fn wave(&self) -> OscillatorWave {
        self.wave.played()
    }

    pub fn set_wave(&mut self, wave: Option<OscillatorWave>) -> Result<(), Refusal> {
        self.wave.set(wave)
    }

    /// Its detune, in cents.
    pub fn detune(&self) -> i64 {
        self.detune.played()
    }

    pub fn set_detune(&mut self, cents: Option<i64>) -> Result<(), Refusal> {
        self.detune.set(cents)
    }

    /// Its fine tuning, in tenths of a cent.
    pub fn fine(&self) -> i64 {
        self.fine.played()
    }

    pub fn set_fine(&mut self, tenths: Option<i64>) -> Result<(), Refusal> {
        self.fine.set(tenths)
    }

    /// Its level, in percent.
    pub fn level(&self) -> i64 {
        self.level.played()
    }

    pub fn set_level(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.level.set(percent)
    }

    /// The oscillator as an item of the list, a setting at its default left out.
    pub fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.wave.write(&mut written);
        self.detune.write(&mut written);
        self.fine.write(&mut written);
        self.level.write(&mut written);
        Data::map_of(written)
    }

    /// The oscillator's rows, by its number from 1, reaching it in its object through `get` and `get_mut`.
    pub fn rows<O: 'static>(
        &self,
        number: usize,
        get: impl Fn(&O) -> &BasicOscillator + Clone + 'static,
        get_mut: impl Fn(&mut O) -> &mut BasicOscillator + Clone + 'static,
    ) -> Vec<SettingRow<O, ()>> {
        let (wave, wave_mut) = (get.clone(), get_mut.clone());
        let (detune, detune_mut) = (get.clone(), get_mut.clone());
        let (fine, fine_mut) = (get.clone(), get_mut.clone());
        let mut rows = vec![
            self.wave.row(move |o| &wave(o).wave, move |o, v| wave_mut(o).set_wave(v)),
            self.detune.row(move |o| &detune(o).detune, move |o, v| detune_mut(o).set_detune(v)),
            self.fine.row(move |o| &fine(o).fine, move |o, v| fine_mut(o).set_fine(v)),
            self.level.row(move |o| &get(o).level, move |o, v| get_mut(o).set_level(v)),
        ];
        for row in &mut rows {
            row.number = Some(number);
        }
        rows
    }
}
