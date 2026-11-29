// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The filter parts of a voice's Filter slot, each a zero-delay-feedback model solved a sample at a time (the topology
//! preserving transform), so that the cutoff can sweep as fast as an envelope moves it with no step or blow-up:
//!
//! - Ladder: four one-pole stages in a loop, its feedback through a saturating input, stopping just short of
//!   self-oscillation at full resonance, as no filter here oscillates on its own, and thinning its bass as resonance
//!   rises, as the transistor ladder does; a slope of one to four poles taps an earlier stage, the feedback still from the last.
//! - Diode: the acid bass's ladder, its feedback weaker so that it stops short of oscillating and keeps its bass, driven
//!   harder before and soft-clipped after, its floor lowered a little by its Env amount as that circuit's is.
//! - OTA: the creamier ladder, a softer drive before it.
//! - Multimode: a state-variable filter, low, band, high or notch, its Q from the resonance.
//! - Sallen-Key: the resonant two-pole circuit (sallen_key.rs), low or high pass, two poles with a high-pass in its loop, Drive
//!   pushing the loop's saturation so that it screams, harder near full resonance, stopping short of self-oscillation.
//!
//! The cutoff is moved in octaves a sample by Env2 through the Env amount, key tracking and the mod matrix; its
//! coefficients are worked out again every `COEFFICIENT_STEP` samples, which no ear can hear as steps.

pub mod diode;
pub mod ladder;
pub mod multimode;
pub mod ota;
pub mod sallen_key;
pub mod texts;

use llamatron_names::{spec, words};
use rmpv::Value;

use self::diode::AcidFilterState;
#[cfg(test)]
use self::ladder::LadderUnit;
use self::ladder::{LadderSettings, LadderState};
use self::sallen_key::SallenKeyState;
use crate::dsp::cutoff::{octaves_ratio, prewarped};
use crate::dsp::oversample::Halfband;
use crate::dsp::saturation::SmoothTanh;
use crate::dsp::{flushed, HIGHEST_SHARE, OCTAVE};
use crate::parts::synth::low_pass_gate;
use crate::parts::{Control, Part, Preset, Read, Setting, Unit};
use crate::protocol::values::{number, word};

/// The cutoff a filter takes where its spec names none, in hertz.
const DEFAULT_CUTOFF_HERTZ: f64 = 1200.0;

pub const ENVELOPE_OCTAVES: f64 = 4.0;
const LOWEST_CUTOFF: f64 = 20.0;
const ENV_MOD_DIP: f64 = 0.5;
const OTA_FEEDBACK: f64 = 3.8;
const LOWEST_Q: f64 = 0.5;
const MOST_Q: f64 = 20.0;
const HIGH_SHARE: f64 = 0.3;
const HIGH_Q: f64 = 10.0;
const MOST_DRIVE: f64 = 10.0;
const DIODE_PUSH: f64 = 1.5;
const OTA_PUSH: f64 = 1.2;
const COEFFICIENT_STEP: usize = 4;
/// How much faster an oversampled filter runs, and the set Resonance past which a saturating filter is oversampled.
const OVERSAMPLED: f64 = 2.0;
const OVERSAMPLED_FROM_RESONANCE: f64 = 0.5;
/// How much of the bass Resonance thins the Ladder gives back unless set: most of it, so that a resonant bass keeps
/// its weight, a little of the circuit's own thinning still heard.
const DEFAULT_BASS_COMPENSATION: f64 = 0.8;
/// How steep a pole of the Ladder is, and the slope of all four, in decibels an octave.
const DB_A_POLE: f64 = 6.0;
const FULL_SLOPE_DB: f64 = 24.0;
/// How many octaves Filter FM moves the cutoff at full, by the oscillator at full level.
const FM_OCTAVES: f64 = 2.0;

/// The Filter slot's name when it holds no filter.
pub const NO_FILTER: &str = spec::NONE;

/// What a registered filter is: one of the filters this module runs, or the low-pass gate, a part of its own
/// (`gate.rs`) that is the voice's filter and amp together.
pub enum Slot {
    Filter(FilterKind),
    Gate,
    /// The slot left empty: no filter.
    Empty,
}

pub static CUTOFF: Setting = Setting {
    key: spec::CUTOFF,
    label: texts::MSG_CUTOFF,
    shown: None,
    control: Control::Gauge {
        lowest: 20,
        highest: 18000,
        unit: Unit::Hertz,
    },
    default: Preset::Whole(1200),
    read: Read::AsWritten,
};

pub static RESONANCE: Setting = Setting {
    key: spec::RESONANCE,
    label: texts::MSG_RESONANCE,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(25),
    read: Read::Fraction,
};

pub static ENV_AMOUNT: Setting = Setting {
    key: spec::ENV_AMOUNT,
    label: texts::MSG_ENV_AMOUNT,
    shown: None,
    control: Control::Bounded {
        lowest: -100,
        highest: 100,
        unit: texts::MSG_SIGNED_PERCENT,
        zero: None,
    },
    default: Preset::Whole(50),
    read: Read::Fraction,
};

pub static KEY_TRACK: Setting = Setting {
    key: spec::KEY_TRACK,
    label: texts::MSG_KEY_TRACK,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(50),
    read: Read::Fraction,
};

pub static DRIVE: Setting = Setting {
    key: spec::DRIVE,
    label: texts::MSG_DRIVE,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(0),
    read: Read::Fraction,
};

/// Every filter type a voice's Filter offers, each its name and its name on the picker, the empty slot first.
pub fn offered() -> Vec<(&'static str, &'static str)> {
    REGISTRY
        .iter()
        .map(|entry| {
            let shown = entry
                .part
                .map_or(texts::MSG_NO_FILTER_NAME, |part| part.shown_name);
            (entry.name, shown)
        })
        .collect()
}

/// The description of the filter type of a name, where one is registered.
pub fn filter(name: &str) -> Option<&'static Part> {
    REGISTRY
        .iter()
        .find(|entry| entry.name == name)
        .and_then(|entry| entry.part)
}

/// One filter as the program knows it: its name, its description beside its sound (none for the empty slot), and what
/// it is.
pub struct Entry {
    pub name: &'static str,
    pub part: Option<&'static Part>,
    pub build: Slot,
}

/// Every filter, the one list of them, the empty slot first.
pub static REGISTRY: &[Entry] = &[
    Entry {
        name: NO_FILTER,
        part: None,
        build: Slot::Empty,
    },
    Entry {
        name: diode::DIODE.name,
        part: Some(&diode::DIODE),
        build: Slot::Filter(FilterKind::Diode),
    },
    Entry {
        name: ladder::LADDER.name,
        part: Some(&ladder::LADDER),
        build: Slot::Filter(FilterKind::Ladder),
    },
    Entry {
        name: low_pass_gate::IN_FILTER.name,
        part: Some(&low_pass_gate::IN_FILTER),
        build: Slot::Gate,
    },
    Entry {
        name: multimode::MULTIMODE.name,
        part: Some(&multimode::MULTIMODE),
        build: Slot::Filter(FilterKind::Multimode),
    },
    Entry {
        name: ota::OTA.name,
        part: Some(&ota::OTA),
        build: Slot::Filter(FilterKind::Ota),
    },
    Entry {
        name: sallen_key::SALLEN_KEY.name,
        part: Some(&sallen_key::SALLEN_KEY),
        build: Slot::Filter(FilterKind::SallenKey),
    },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FilterKind {
    Ladder,
    Diode,
    Ota,
    Multimode,
    SallenKey,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FilterMode {
    Low,
    Band,
    High,
    Notch,
}

/// A filter's settings, shared by every note that has its own.
#[derive(Clone, Copy, Debug)]
pub struct FilterPart {
    pub kind: FilterKind,
    pub mode: FilterMode,
    pub cutoff: f64,
    pub resonance: f64,
    pub amount: f64,
    pub key_track: f64,
    pub push: f64,
    /// The tanh of the push, by which Drive's curve is held at full scale, worked out once as the filter is compiled
    /// rather than at every sample.
    push_full_scale: f64,
    /// The Ladder's own settings: its unit, seeded by the instrument, Drive, Bass compensation and slope.
    pub ladder: LadderSettings,
    pub poles: usize,
    /// How far the oscillator moves the Diode's cutoff, in octaves at full level: Filter FM, the classic modification.
    pub fm: f64,
    pub rate: f64,
    /// Whether it runs at twice the rate: a saturating filter pushed hard enough for its saturation to alias, by Drive or
    /// by a set Resonance past half, decided once as the instrument is compiled, so that its delay never changes mid-note.
    pub oversampled: bool,
    /// Whether its coefficients are worked out every sample, where the Mod Matrix moves its cutoff at audio rate, rather
    /// than every COEFFICIENT_STEP samples.
    pub every_sample: bool,
}

/// What a filter keeps from sample to sample: its stages' states, its coefficients and when they were worked out.
#[derive(Clone, Copy, Default, Debug)]
pub struct FilterState {
    stages: [f64; ladder::STAGES],
    g: f64,
    feedback: f64,
    countdown: usize,
    /// The Diode filter's own circuit, the acid bass's (acid.rs), made the first time it plays.
    acid: Option<AcidFilterState>,
    /// The Sallen-Key's circuit, its coefficients and sections.
    sallen_key: SallenKeyState,
    /// Twice the rate for a saturating filter pushed hard (FilterPart::oversampled).
    halfband: Halfband,
    /// Drive's curve, anti-aliased, at the rate the filter runs at.
    drive_curve: SmoothTanh,
    /// The Ladder's circuit.
    ladder: LadderState,
    /// The ladder's stages' last outputs, from which each stage's saturation is worked out for the next sample.
    outputs: [f64; ladder::STAGES],
}

impl FilterState {
    /// Seed what wanders slowly in the filter from the note's own random number, from -1 to 1.
    pub fn seed(&mut self, random: f64) {
        self.ladder.seed(random);
    }

    /// Back to rest, so that a runaway filter starts clean.
    pub fn reset(&mut self) {
        *self = FilterState::default();
    }
}

impl FilterPart {
    /// The filter a spec describes, or None for none or the low-pass gate.
    pub fn compiled(spec: &Value, rate: f64) -> Option<FilterPart> {
        // No filter, the low-pass gate (its own part), or a name no registry holds builds no filter here.
        let named = word(spec, spec::TYPE, NO_FILTER);
        let entry = REGISTRY.iter().find(|entry| entry.name == named)?;
        let Slot::Filter(kind) = entry.build else {
            return None;
        };
        let mode = match word(spec, spec::MODE, spec::LOW) {
            spec::BAND if kind == FilterKind::Multimode => FilterMode::Band,
            spec::NOTCH if kind == FilterKind::Multimode => FilterMode::Notch,
            spec::HIGH
                if !matches!(
                    kind,
                    FilterKind::Ladder | FilterKind::Diode | FilterKind::Ota
                ) =>
            {
                FilterMode::High
            }
            _ => FilterMode::Low,
        };
        let mut amount = number(spec, spec::ENV_AMOUNT, 0.0);
        let mut cutoff = number(spec, spec::CUTOFF, DEFAULT_CUTOFF_HERTZ);
        if kind == FilterKind::Diode {
            // The acid bass's measured mapping: the Env amount sets how far the envelope sweeps, and lowers where the
            // sweep starts, by the cutoff's place in the circuit's range; an amount below zero closes the filter instead.
            if amount >= 0.0 {
                let (scale, offset) = diode::envelope_mapping(cutoff, amount);
                cutoff *= OCTAVE.powf(-scale * offset);
                amount = scale / ENVELOPE_OCTAVES;
            } else {
                cutoff *= OCTAVE.powf(-ENV_MOD_DIP * amount.abs());
            }
        }
        let mut push = 1.0 + number(spec, spec::DRIVE, 0.0) * MOST_DRIVE;
        match kind {
            FilterKind::Diode => push *= DIODE_PUSH,
            FilterKind::Ota => push *= OTA_PUSH,
            _ => {}
        }
        let resonance = number(spec, spec::RESONANCE, 0.0).clamp(0.0, 1.0);
        // The Ladder's Slope sets how many of its poles it runs, 6 dB a pole; every other filter runs all four.
        let poles = if kind == FilterKind::Ladder {
            let slope = word(spec, spec::SLOPE, "")
                .parse::<f64>()
                .unwrap_or_else(|_| number(spec, spec::SLOPE, FULL_SLOPE_DB));
            ((slope / DB_A_POLE).floor() as usize).clamp(1, ladder::STAGES)
        } else {
            ladder::STAGES
        };
        // Only the Ladder gives back the bass its Resonance thins; the others keep their own response.
        let bass_compensation = if kind == FilterKind::Ladder {
            number(spec, spec::BASS_COMPENSATION, DEFAULT_BASS_COMPENSATION)
        } else {
            0.0
        };
        // The Diode's Filter FM, the oscillator moving the cutoff for growl, is a modification: none on Stock.
        let modded = word(spec, words::CIRCUIT, spec::STOCK) == words::MODDED;
        let fm = if kind == FilterKind::Diode && modded {
            number(spec, spec::FILTER_FM, 0.0)
        } else {
            0.0
        };
        let saturates = matches!(
            kind,
            FilterKind::Ladder | FilterKind::Ota | FilterKind::SallenKey
        );
        let driven = number(spec, spec::DRIVE, 0.0) > 0.0;
        // Drive's curve makes harmonics far above the note, so any driven filter runs it at twice the rate or more.
        // The Ladder's circuit runs at four times the rate always, and the Diode's at its own.
        let oversampled = kind != FilterKind::Ladder
            && ((saturates && resonance > OVERSAMPLED_FROM_RESONANCE)
                || (driven && kind != FilterKind::Diode));
        Some(FilterPart {
            kind,
            mode,
            cutoff,
            resonance,
            amount,
            key_track: number(spec, spec::KEY_TRACK, 0.0),
            push,
            push_full_scale: push.tanh(),
            ladder: LadderSettings::new(number(spec, spec::DRIVE, 0.0), bass_compensation, poles),
            poles,
            fm: fm * FM_OCTAVES,
            rate,
            oversampled,
            every_sample: false,
        })
    }

    /// How many samples its coefficients last: one where its cutoff moves at audio rate, else COEFFICIENT_STEP.
    fn coefficient_step(&self) -> usize {
        if self.every_sample {
            1
        } else {
            COEFFICIENT_STEP
        }
    }

    /// The rate it runs at: twice the instrument's where it is oversampled.
    fn running_rate(&self) -> f64 {
        if self.oversampled {
            OVERSAMPLED * self.rate
        } else {
            self.rate
        }
    }

    fn is_ladder(&self) -> bool {
        matches!(
            self.kind,
            FilterKind::Ladder | FilterKind::Diode | FilterKind::Ota
        )
    }

    /// One sample through the filter, its cutoff moved by octaves and its resonance by a share.
    #[inline]
    pub fn process(
        &self,
        state: &mut FilterState,
        input: f64,
        octaves: f64,
        resonance_moved: f64,
    ) -> f64 {
        if self.kind == FilterKind::Diode {
            return self.acid(state, input, octaves, resonance_moved);
        }
        if self.kind == FilterKind::Ladder {
            return self.transistor_ladder(state, input, octaves, resonance_moved);
        }
        if self.kind == FilterKind::SallenKey {
            if !self.oversampled {
                return self.sallen_key(state, input, octaves, resonance_moved);
            }
            // Twice the rate, so that the loop's saturation does not fold its harmonics back down.
            let (first, second) = state.halfband.up(input);
            let first = self.sallen_key(state, first, octaves, resonance_moved);
            let second = self.sallen_key(state, second, octaves, resonance_moved);
            return state.halfband.down(first, second);
        }
        if state.countdown == 0 {
            self.prepare(state, octaves, resonance_moved);
            state.countdown = self.coefficient_step();
        }
        state.countdown -= 1;
        let out = if self.oversampled {
            // Twice the rate, so that Drive's curve and the saturating stages do not fold their harmonics back down.
            let (first, second) = state.halfband.up(input);
            let first = self.driven(state, first);
            let first = self.core(state, first);
            let second = self.driven(state, second);
            let second = self.core(state, second);
            state.halfband.down(first, second)
        } else {
            let driven = self.driven(state, input);
            self.core(state, driven)
        };
        for stage in state.stages.iter_mut().chain(state.outputs.iter_mut()) {
            *stage = flushed(*stage);
        }
        out
    }

    /// A sample pushed through Drive's curve, kept at full scale; untouched without Drive.
    #[inline]
    fn driven(&self, state: &mut FilterState, input: f64) -> f64 {
        if self.push == 1.0 {
            input
        } else {
            state.drive_curve.process(input * self.push) / self.push_full_scale
        }
    }

    /// A sample through the ladder or the state-variable filter, at the rate the filter runs at.
    #[inline]
    fn core(&self, state: &mut FilterState, input: f64) -> f64 {
        if self.is_ladder() {
            self.ota_stages(state, input)
        } else {
            self.state_variable(state, input)
        }
    }

    /// The Ladder: the transistor ladder's circuit (ladder.rs), its coefficients worked out again every COEFFICIENT_STEP
    /// samples as the cutoff moves.
    #[inline]
    fn transistor_ladder(
        &self,
        state: &mut FilterState,
        input: f64,
        octaves: f64,
        resonance_moved: f64,
    ) -> f64 {
        if state.countdown == 0 {
            let cutoff = self.cutoff * octaves_ratio(octaves);
            let resonance = (self.resonance + resonance_moved).clamp(0.0, 1.0);
            let step = self.coefficient_step();
            state
                .ladder
                .prepare(&self.ladder, cutoff, resonance, self.rate, step);
            state.countdown = step;
        }
        state.countdown -= 1;
        state.ladder.process(&self.ladder, input, self.rate)
    }

    /// The Diode filter: the acid bass's own circuit after Open303 (acid.rs), its input pushed by Drive, its coefficients
    /// worked out again every COEFFICIENT_STEP samples as the cutoff moves.
    #[inline]
    fn acid(&self, state: &mut FilterState, input: f64, octaves: f64, resonance_moved: f64) -> f64 {
        let acid = state
            .acid
            .get_or_insert_with(|| AcidFilterState::new(self.rate));
        // Filter FM moves the cutoff at the audio's own rate, so its coefficients are worked out every sample.
        if state.countdown == 0 || self.fm != 0.0 {
            let cutoff = self.cutoff * octaves_ratio(octaves + self.fm * input);
            let resonance = (self.resonance + resonance_moved).clamp(0.0, 1.0);
            acid.prepare(cutoff, resonance, self.rate);
            state.countdown = self.coefficient_step();
        }
        state.countdown -= 1;
        // Drive's curve runs inside the circuit's own four times the rate, so that its harmonics are filtered away.
        acid.process(input, self.push)
    }

    /// The Sallen-Key: the resonant two-pole circuit (sallen_key.rs), Drive pushing its loop's saturation rather than its input, as
    /// the circuit screams when its loop is driven; its coefficients worked out again every COEFFICIENT_STEP samples.
    #[inline]
    fn sallen_key(
        &self,
        state: &mut FilterState,
        input: f64,
        octaves: f64,
        resonance_moved: f64,
    ) -> f64 {
        let form = if self.mode == FilterMode::High {
            sallen_key::Form::High
        } else {
            sallen_key::Form::Low
        };
        if state.countdown == 0 {
            let cutoff = (self.cutoff * octaves_ratio(octaves))
                .clamp(LOWEST_CUTOFF, HIGHEST_SHARE * self.rate);
            let resonance = (self.resonance + resonance_moved).clamp(0.0, 1.0);
            state
                .sallen_key
                .prepare(form, cutoff, resonance, self.running_rate());
            state.countdown = self.coefficient_step();
        }
        state.countdown -= 1;
        let out = match form {
            sallen_key::Form::Low => state.sallen_key.low(input, self.push),
            sallen_key::Form::High => state.sallen_key.high(input, self.push),
        };
        state.sallen_key.flush(flushed);
        out
    }

    fn prepare(&self, state: &mut FilterState, octaves: f64, resonance_moved: f64) {
        let cutoff =
            (self.cutoff * octaves_ratio(octaves)).clamp(LOWEST_CUTOFF, HIGHEST_SHARE * self.rate);
        state.g = prewarped(cutoff / self.running_rate());
        let resonance = (self.resonance + resonance_moved).clamp(0.0, 1.0);
        state.feedback = match self.kind {
            // The Ladder runs its own circuit (ladder.rs), never the shared ladder.
            FilterKind::Ladder => 0.0,
            // The Diode filter runs its own circuit (acid), never the shared ladder.
            FilterKind::Diode => 0.0,
            FilterKind::Ota => OTA_FEEDBACK * resonance,
            // The Sallen-Key runs its own circuit (sallen_key), never the state-variable filter.
            FilterKind::SallenKey => 0.0,
            FilterKind::Multimode => {
                let mut quality = LOWEST_Q + resonance * MOST_Q;
                if cutoff > HIGH_SHARE * self.rate {
                    quality = quality.min(HIGH_Q);
                }
                1.0 / quality
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::cutoff::exactly;
    use crate::dsp::testing::{
        decibels, difference_decibels, saw, sine, HALF_SECOND, QUARTER_SECOND, RATE, SECOND,
        TWO_SECONDS,
    };

    /// The cutoff the tests' filters stand at where a test names none, in hertz, and the level of the quiet sine a
    /// filter's loudness is read by.
    const TRIED_CUTOFF: f64 = 1000.0;
    const QUIET_LEVEL: f64 = 0.1;
    /// The level of the tones the tests' spectra are read from, half of full scale, and the sample rate as a whole
    /// number, as the spectrum reads it.
    const TONE_LEVEL: f64 = 0.5;
    const WHOLE_RATE: usize = 48_000;
    /// The second and third harmonics, by their numbers.
    const SECOND_HARMONIC: usize = 2;
    const THIRD_HARMONIC: usize = 3;

    /// A filter of a kind at a Resonance, at the tried cutoff.
    fn part(kind: &str, resonance: f64) -> FilterPart {
        let spec = Value::Map(vec![
            (spec::TYPE.into(), kind.into()),
            (spec::CUTOFF.into(), TRIED_CUTOFF.into()),
            (spec::RESONANCE.into(), resonance.into()),
        ]);
        FilterPart::compiled(&spec, RATE).unwrap()
    }

    /// A filter of a kind at a Resonance, a Drive and a cutoff.
    fn part_at(kind: &str, resonance: f64, drive: f64, cutoff: f64) -> FilterPart {
        let spec = Value::Map(vec![
            (spec::TYPE.into(), kind.into()),
            (spec::CUTOFF.into(), cutoff.into()),
            (spec::RESONANCE.into(), resonance.into()),
            (spec::DRIVE.into(), drive.into()),
        ]);
        FilterPart::compiled(&spec, RATE).unwrap()
    }

    /// How loud a quiet sine at a frequency comes out of a filter once it has settled, as a share of how loud it went in.
    fn loudness(filter: &FilterPart, frequency: f64) -> f64 {
        let mut state = FilterState::default();
        let mut peak: f64 = 0.0;
        for place in 0..SECOND {
            let out = filter.process(&mut state, sine(frequency, QUIET_LEVEL, place), 0.0, 0.0);
            if place > HALF_SECOND {
                peak = peak.max(out.abs());
            }
        }
        peak / QUIET_LEVEL
    }

    #[test]
    fn a_ladder_passes_the_bass_and_cuts_four_poles_an_octave_above() {
        let ladder = part(spec::LADDER, 0.0);
        let (bass, passed, treble, cut) = (100.0, 0.9, 8000.0, 0.01);
        assert!(loudness(&ladder, bass) > passed);
        assert!(loudness(&ladder, treble) < cut);
    }

    /// No filter self-oscillates at any setting: at full Resonance and full Drive an impulse's ringing dies away, and
    /// silence stays silent (`.claude/rules/SYNTHS.md`).
    /// The loudest an impulse rings in a filter from a number of samples after it, for a quarter of a second.
    fn loudest_after_ringing(filter: &FilterPart, dies_within: usize) -> f64 {
        let mut state = FilterState::default();
        let mut late: f64 = 0.0;
        for place in 0..dies_within + QUARTER_SECOND {
            let input = if place == 0 { 1.0 } else { 0.0 };
            let out = filter.process(&mut state, input, 0.0, 0.0);
            if place > dies_within {
                late = late.max(out.abs());
            }
        }
        late
    }

    #[test]
    fn no_filter_rings_on_by_itself() {
        let dies_within = SECOND + SECOND;
        let (rung_out, low, high) = (1e-4, 80.0, 8000.0);
        for kind in REGISTRY
            .iter()
            .filter(|entry| matches!(entry.build, Slot::Filter(_)))
            .map(|entry| entry.name)
        {
            for cutoff in [low, TRIED_CUTOFF, high] {
                let filter = part_at(kind, 1.0, 1.0, cutoff);
                let late = loudest_after_ringing(&filter, dies_within);
                assert!(late < rung_out, "{kind} at {cutoff} Hz still rings: {late}");
                let mut quiet = FilterState::default();
                let silent = (0..SECOND).all(|_| filter.process(&mut quiet, 0.0, 0.0, 0.0) == 0.0);
                assert!(silent, "{kind} at {cutoff} Hz sounds from silence");
            }
        }
    }

    #[test]
    fn every_filter_stays_finite_under_a_wild_sweep() {
        let (sweep_octaves, sweep_samples, input_step, bound) = (8.0, 300.0, 0.37, 16.0);
        for kind in REGISTRY
            .iter()
            .filter(|entry| matches!(entry.build, Slot::Filter(_)))
            .map(|entry| entry.name)
        {
            let filter = part(kind, 1.0);
            let mut state = FilterState::default();
            for place in 0..SECOND {
                let octaves = sweep_octaves * (place as f64 / sweep_samples).sin();
                let out =
                    filter.process(&mut state, (place as f64 * input_step).sin(), octaves, 0.0);
                assert!(out.is_finite() && out.abs() < bound, "{kind}");
            }
        }
    }

    /// A ladder's stages saturate: a sine near the cutoff loud comes out less than ten times as loud as it quiet.
    #[test]
    fn a_ladder_squashes_a_loud_sine() {
        let (resonance, near_cutoff, squashed) = (0.5, 900.0, 9.5);
        let ladder = part(spec::LADDER, resonance);
        let level = |amplitude: f64| {
            let mut state = FilterState::default();
            (0..SECOND)
                .map(|place| {
                    ladder
                        .process(&mut state, sine(near_cutoff, amplitude, place), 0.0, 0.0)
                        .abs()
                })
                .skip(HALF_SECOND)
                .fold(0.0_f64, f64::max)
        };
        let (quiet, loud) = (0.05, 0.5);
        assert!(
            level(loud) < squashed * level(quiet),
            "{} against {}",
            level(loud),
            level(quiet)
        );
    }

    /// The state-variable filter's band integrator saturates: at full resonance a loud sine at its cutoff stays within a
    /// few times full scale, while a quiet one still rings up its peak.
    #[test]
    fn a_multimode_peak_is_held_round_when_loud() {
        let multimode = part(spec::MULTIMODE, 1.0);
        let peak = |amplitude: f64| {
            let mut state = FilterState::default();
            (0..SECOND)
                .map(|place| {
                    multimode
                        .process(&mut state, sine(TRIED_CUTOFF, amplitude, place), 0.0, 0.0)
                        .abs()
                })
                .fold(0.0_f64, f64::max)
        };
        let (quiet, loud, rung_up, held) = (0.01, 1.0, 2.0, 4.0);
        assert!(peak(quiet) / quiet > rung_up, "a quiet sine still rings up");
        assert!(peak(loud) < held, "{}", peak(loud));
    }

    /// Drive's curve runs inside each filter's oversampling and is anti-aliased: a loud 5 kHz sine through a fully driven
    /// filter comes out with its stray tones well under its harmonics. The Sallen-Key, whose Drive pushes its loop, is
    /// held by its own rebuild.
    #[test]
    fn a_driven_filter_folds_little_back_on_a_high_note() {
        use crate::dsp::spectrum::stray_decibels;
        let (hertz, loud, resonance, open) = (5_003, 0.9, 0.6, 9000.0);
        let (clean, diode) = (-40.0, -30.0);
        for (kind, most_stray) in [
            (spec::LADDER, clean),
            (spec::OTA, clean),
            (spec::MULTIMODE, clean),
            (spec::DIODE, diode),
        ] {
            let filter = part_at(kind, resonance, 1.0, open);
            let mut state = FilterState::default();
            let out: Vec<f32> = (0..TWO_SECONDS)
                .map(|place| {
                    filter.process(&mut state, sine(hertz as f64, loud, place), 0.0, 0.0) as f32
                })
                .collect();
            let stray = stray_decibels(&out, WHOLE_RATE, hertz);
            assert!(stray < most_stray, "{kind}: {stray:.1} dB");
        }
    }

    /// A Ladder's level in decibels for a quiet sine at a frequency, at a Resonance and a Bass compensation.
    fn ladder_level(frequency: f64, resonance: f64, compensation: f64) -> f64 {
        let spec = Value::Map(vec![
            (spec::TYPE.into(), spec::LADDER.into()),
            (spec::CUTOFF.into(), TRIED_CUTOFF.into()),
            (spec::RESONANCE.into(), resonance.into()),
            (spec::BASS_COMPENSATION.into(), compensation.into()),
        ]);
        let filter = FilterPart::compiled(&spec, RATE).expect("a ladder");
        decibels(loudness(&filter, frequency))
    }

    /// Resonance thins the Ladder's bass as the circuit's does, by 1/(1 + k), and full Bass compensation gives it back.
    #[test]
    fn bass_compensation_gives_back_the_bass_resonance_thins() {
        let (bass, resonance, kept_within, thinned_below) = (100.0, 0.9, 1.5, -9.0);
        let kept = ladder_level(bass, resonance, 1.0);
        let thinned = ladder_level(bass, resonance, 0.0);
        assert!(kept.abs() < kept_within, "kept at {kept:.1} dB");
        assert!(thinned < thinned_below, "thinned to {thinned:.1} dB");
    }

    /// A Ladder's even harmonics come from its unit's offsets: a sine through a driven Ladder of a seeded unit has a second
    /// harmonic, and one through a perfectly matched unit has none.
    #[test]
    fn a_ladders_unit_gives_it_even_harmonics() {
        use crate::dsp::spectrum::harmonic_decibels;
        let (hertz, heard, none) = (200, -70.0, -100.0);
        let second = |unit: LadderUnit| {
            let (resonance, drive, cutoff) = (0.3, 0.5, 4000.0);
            let mut filter = part_at(spec::LADDER, resonance, drive, cutoff);
            filter.ladder.unit = unit;
            let mut state = FilterState::default();
            let out: Vec<f32> = (0..TWO_SECONDS)
                .map(|place| {
                    filter.process(&mut state, sine(hertz as f64, TONE_LEVEL, place), 0.0, 0.0)
                        as f32
                })
                .collect();
            harmonic_decibels(&out, WHOLE_RATE, hertz, SECOND_HARMONIC)
        };
        let matched = LadderUnit::matched();
        assert!(
            second(LadderUnit::seeded(1)) > heard,
            "a unit's own second harmonic"
        );
        assert!(second(matched) < none, "a matched unit has none");
    }

    /// A sine's third harmonic through an undriven-to-driven Ladder, in decibels under the sine.
    fn ladder_grit(drive: f64) -> f64 {
        use crate::dsp::spectrum::harmonic_decibels;
        let (hertz, cutoff) = (100, 6000.0);
        let filter = part_at(spec::LADDER, 0.0, drive, cutoff);
        let mut state = FilterState::default();
        let out: Vec<f32> = (0..TWO_SECONDS)
            .map(|place| {
                filter.process(&mut state, sine(hertz as f64, TONE_LEVEL, place), 0.0, 0.0) as f32
            })
            .collect();
        harmonic_decibels(&out, WHOLE_RATE, hertz, THIRD_HARMONIC)
    }

    /// The Ladder's grit rises with Drive at every quarter turn of the knob.
    #[test]
    fn ladder_grit_rises_with_drive() {
        let quarter_turns = [0.0, 0.25, 0.5, 0.75, 1.0];
        let grits: Vec<f64> = quarter_turns
            .iter()
            .map(|drive| ladder_grit(*drive))
            .collect();
        assert!(
            grits.windows(SECOND_HARMONIC).all(|pair| pair[1] > pair[0]),
            "{grits:?}"
        );
    }

    /// The Ladder's resonant peak stands out at a moderate level, not only a quiet one: through full Resonance the
    /// harmonic of a saw at half of full scale nearest the cutoff stands well above the note itself.
    #[test]
    fn a_ladders_peak_stands_out_at_a_moderate_level() {
        use crate::dsp::spectrum::harmonic_decibels;
        let (hertz, near_cutoff, stands_out) = (110, 9, 8.0);
        let filter = part_at(spec::LADDER, 1.0, 0.0, TRIED_CUTOFF);
        let mut state = FilterState::default();
        let saw = |place: usize| {
            TONE_LEVEL * (OCTAVE * ((place as f64 * hertz as f64 / RATE).fract()) - 1.0)
        };
        let out: Vec<f32> = (0..TWO_SECONDS)
            .map(|place| filter.process(&mut state, saw(place), 0.0, 0.0) as f32)
            .collect();
        let peak = harmonic_decibels(&out, WHOLE_RATE, hertz, near_cutoff);
        assert!(peak > stands_out, "{peak:.1} dB over the note");
    }

    /// The settings a speed-up is measured over: cutoffs from the bass to the treble, Resonance from none to full,
    /// Drive from none to full, and a quiet and a loud input.
    const MEASURED_CUTOFFS: [f64; 4] = [80.0, 300.0, 1000.0, 9000.0];
    const MEASURED_RESONANCES: [f64; 4] = [0.0, 0.5, 0.9, 1.0];
    const MEASURED_DRIVES: [f64; 3] = [0.0, 0.5, 1.0];
    const MEASURED_LEVELS: [f64; 2] = [0.1, 0.9];
    /// The measured saw's note, and the cutoff's sweep: slowly by an octave and a half, as an envelope or an LFO moves
    /// it, and at audio rate by most of an octave, as Filter FM does.
    const MEASURED_NOTE: f64 = 110.0;
    const SLOW_SWEEP: (f64, f64) = (3.0, 1.5);
    const AUDIO_SWEEP: (f64, f64) = (220.0, 0.7);

    /// A saw at a level through a filter for a quarter of a second, its cutoff swept slowly and at audio rate.
    fn swept_saw(filter: &FilterPart, level: f64) -> Vec<f64> {
        let mut state = FilterState::default();
        let (slow_hertz, slow_octaves) = SLOW_SWEEP;
        let (audio_hertz, audio_octaves) = AUDIO_SWEEP;
        (0..QUARTER_SECOND)
            .map(|place| {
                let octaves = slow_octaves * sine(slow_hertz, 1.0, place)
                    + audio_octaves * sine(audio_hertz, 1.0, place);
                filter.process(&mut state, saw(MEASURED_NOTE, level, place), octaves, 0.0)
            })
            .collect()
    }

    /// A filter of a kind at every measured setting, its coefficients worked out every sample and every few.
    fn measured_filters(kind: &str) -> Vec<FilterPart> {
        let mut filters = Vec::new();
        for cutoff in MEASURED_CUTOFFS {
            for resonance in MEASURED_RESONANCES {
                for drive in MEASURED_DRIVES {
                    let filter = part_at(kind, resonance, drive, cutoff);
                    let every_sample = FilterPart {
                        every_sample: true,
                        ..filter
                    };
                    filters.extend([filter, every_sample]);
                }
            }
        }
        filters
    }

    /// The largest a filter of a kind strays from a reference render of it, over the measured settings and levels, in
    /// decibels under the sound's level: the reference the swept saw at a level through the filter, as a test
    /// renders it more exactly.
    fn largest_difference(kind: &str, reference: impl Fn(&FilterPart, f64) -> Vec<f64>) -> f64 {
        let mut largest = f64::NEG_INFINITY;
        for filter in measured_filters(kind) {
            for level in MEASURED_LEVELS {
                let moved =
                    difference_decibels(&swept_saw(&filter, level), &reference(&filter, level));
                largest = largest.max(moved);
            }
        }
        largest
    }

    /// The Ladder's Newton's method stops at CLOSE_ENOUGH rather than solving each step to a sample's precision, and
    /// sounds the same: at every measured setting its sound strays from the closely solved one's by under -120 dB of
    /// its level.
    #[test]
    fn a_ladder_solved_closely_sounds_the_same() {
        let (closest, most_passes, unheard) = (1e-13, 12, -120.0);
        let largest = largest_difference(spec::LADDER, |filter, level| {
            let closely = FilterPart {
                ladder: filter.ladder.solved_closely(closest, most_passes),
                ..*filter
            };
            swept_saw(&closely, level)
        });
        assert!(largest < unheard, "{largest:.1} dB");
    }

    /// Every filter's coefficients are worked out by the quick prewarped tangent and exp2 rather than the library's
    /// tangent and general power, and sound the same: at every measured setting, its cutoff swept at audio rate, each
    /// filter's sound strays from the library's by under -120 dB of its level.
    #[test]
    fn every_filter_with_the_quick_curves_sounds_the_same() {
        let unheard = -120.0;
        for kind in REGISTRY
            .iter()
            .filter(|entry| matches!(entry.build, Slot::Filter(_)))
            .map(|entry| entry.name)
        {
            let largest =
                largest_difference(kind, |filter, level| exactly(|| swept_saw(filter, level)));
            assert!(largest < unheard, "{kind}: {largest:.1} dB");
        }
    }
}

#[cfg(test)]
mod registry_tests {
    use super::*;

    /// Every folder of the filters' subtree is a registered filter's, and every registered filter's folder exists, but a
    /// part several kinds share, which has a folder of its own.
    #[test]
    fn every_filter_folder_is_registered() {
        let here = std::path::Path::new(file!());
        let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(|top| top.join(here.parent().unwrap_or(here)))
            .unwrap_or_default();
        let mut folders: Vec<String> = std::fs::read_dir(&source)
            .unwrap_or_else(|problem| panic!("the filters' folder {}: {problem}", source.display()))
            .filter_map(Result::ok)
            .filter(|entry| entry.path().is_dir())
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .collect();
        folders.sort();
        let shared = |part: &Part| {
            crate::parts::synth::SHARED
                .iter()
                .any(|one| one.name == part.name)
        };
        let mut registered: Vec<String> = REGISTRY
            .iter()
            .filter_map(|entry| entry.part)
            .filter(|part| !shared(part))
            .map(|part| part.name.to_string())
            .collect();
        registered.sort();
        assert_eq!(folders, registered);
    }
}
