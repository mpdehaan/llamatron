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
//! - OTA: four transconductance stages, which round fast edges and pass loud bass clean.
//! - Multimode: a state-variable filter whose damping grows with its peak, low, band, high or notch, its Q from the resonance.
//! - Sallen-Key: the resonant two-pole circuit (`sallen_key/`), low or high pass, two poles with a high-pass in its loop, Drive
//!   pushing the sound into it, its loop saturating harder near full resonance, stopping short of self-oscillation.
//!
//! The cutoff is moved in octaves a sample by Env2 through the Env amount, key tracking and the mod matrix, and each
//! filter's coefficients are worked out at every sample.

pub mod diode;
pub mod ladder;
pub mod multimode;
pub mod ota;
pub mod sallen_key;
pub mod texts;

use llamatron_names::spec;
use llamatron_strings::{marks, synths};
use rmpv::Value;

use self::diode::AcidFilterState;
use self::ladder::{LadderSettings, LadderState};
use self::multimode::{MultimodeSettings, MultimodeState};
use self::ota::{OtaSettings, OtaState};
use self::sallen_key::{SallenKeySettings, SallenKeyState};
use crate::dsp::cutoff::octaves_ratio;
use crate::dsp::four_stages::{StageUnit, STAGES};
use crate::dsp::{HIGHEST_SHARE, LOWEST_CUTOFF};
use crate::parts::synth::low_pass_gate;
use crate::parts::{Control, Part, Preset, Read, Setting, Unit};
use crate::protocol::values::{number, word};
use crate::registry::{self, Registered};

/// The cutoff a filter takes where its spec names none, in hertz.
const DEFAULT_CUTOFF_HERTZ: f64 = 1200.0;

pub const ENVELOPE_OCTAVES: f64 = 4.0;
const MOST_DRIVE: f64 = 10.0;
/// The Filter slot's name when it holds no filter.
pub const NO_FILTER: &str = spec::NONE;

/// What a registered filter is: one of the filters this module runs, or the low-pass gate, a part of its own
/// (`low_pass_gate/`) that is the voice's filter and amp together.
pub enum Slot {
    Filter(FilterKind),
    Gate,
    /// The slot left empty: no filter.
    Empty,
}

pub static CUTOFF: Setting = Setting::new(
    spec::CUTOFF,
    texts::MSG_CUTOFF,
    Control::gauge(20, 18000, Unit::Hertz),
    Preset::Whole(1200),
);

pub static RESONANCE: Setting = Setting::percent(spec::RESONANCE, texts::MSG_RESONANCE, 25);

pub static ENV_AMOUNT: Setting = Setting {
    read: Read::Fraction,
    ..Setting::new(
        spec::ENV_AMOUNT,
        texts::MSG_ENV_AMOUNT,
        Control::bounded(-100, 100, synths::MSG_SIGNED_PERCENT_SHOWN),
        Preset::Whole(50),
    )
};

pub static KEY_TRACK: Setting = Setting::percent(spec::KEY_TRACK, texts::MSG_KEY_TRACK, 50);

pub static DRIVE: Setting = Setting::percent(spec::DRIVE, texts::MSG_DRIVE, 0);

/// Every filter type a voice's Filter offers, each its name and its name on the picker, the empty slot first.
pub fn offered() -> Vec<(&'static str, &'static str)> {
    registry::offered(REGISTRY)
}

/// The description of the filter type of a name, where one is registered.
pub fn filter(name: &str) -> Option<&'static Part> {
    registry::part(REGISTRY, name)
}

/// One filter as the program knows it: its name, its description beside its sound (none for the empty slot), and what
/// it is.
pub struct Entry {
    pub name: &'static str,
    pub part: Option<&'static Part>,
    pub build: Slot,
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
            .map_or(marks::MSG_NONE_SHOWN, |part| part.shown_name)
    }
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

impl FilterKind {
    /// What the type's own folder says of how it is built.
    fn rules(self) -> &'static FilterRules {
        match self {
            FilterKind::Ladder => &ladder::RULES,
            FilterKind::Diode => &diode::RULES,
            FilterKind::Ota => &ota::RULES,
            FilterKind::Multimode => &multimode::RULES,
            FilterKind::SallenKey => &sallen_key::RULES,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FilterMode {
    Low,
    Band,
    High,
    Notch,
}

impl FilterMode {
    /// The mode a spec names, or None for a name no mode has.
    fn named(name: &str) -> Option<FilterMode> {
        match name {
            spec::LOW => Some(FilterMode::Low),
            spec::BAND => Some(FilterMode::Band),
            spec::HIGH => Some(FilterMode::High),
            spec::NOTCH => Some(FilterMode::Notch),
            _ => None,
        }
    }
}

/// The settings a type of filter may read for itself as it is built, each starting from what every filter has.
pub(crate) struct OwnSettings {
    pub cutoff: f64,
    pub amount: f64,
    pub poles: usize,
    pub bass_compensation: f64,
    pub fm: f64,
}

/// How a type of filter is built from its spec, said in its own folder: the modes it offers, how much harder Drive
/// pushes it than the others, and the settings only it reads.
pub(crate) struct FilterRules {
    pub modes: &'static [FilterMode],
    pub push: f64,
    pub own_settings: fn(&Value, &mut OwnSettings),
}

impl FilterRules {
    /// The mode a spec names where the type offers it, and Low otherwise.
    fn mode_of(&self, name: &str) -> FilterMode {
        FilterMode::named(name)
            .filter(|mode| self.modes.contains(mode))
            .unwrap_or(FilterMode::Low)
    }
}

/// The settings of a type that reads none of its own.
pub(crate) fn no_own_settings(_spec: &Value, _own: &mut OwnSettings) {}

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
    /// The Ladder's own settings: its unit, seeded by the instrument, Drive, Bass compensation and slope.
    pub ladder: LadderSettings,
    pub ota: OtaSettings,
    pub poles: usize,
    /// How far the oscillator moves the Diode's cutoff, in octaves at full level: Filter FM, the classic modification.
    pub fm: f64,
    pub rate: f64,
}

/// What a filter keeps from sample to sample: each type's circuit.
#[derive(Clone, Copy, Default, Debug)]
pub struct FilterState {
    /// The Diode filter's own circuit, the acid bass's (`diode/`), made the first time it plays.
    acid: Option<AcidFilterState>,
    sallen_key: SallenKeyState,
    multimode: MultimodeState,
    ota: OtaState,
    ladder: LadderState,
}

/// How far a sample's cutoff is moved, in octaves, and its resonance, as a share.
#[derive(Clone, Copy, Debug, Default)]
pub struct FilterMoves {
    pub octaves: f64,
    pub resonance: f64,
}

/// The cutoff in hertz and the resonance from 0 to 1 that a sample is filtered at.
#[derive(Clone, Copy, Debug)]
pub struct Tuned {
    pub cutoff: f64,
    pub resonance: f64,
}

impl Tuned {
    /// The cutoff held within what a rate can take.
    #[inline]
    pub fn held(&self, rate: f64) -> f64 {
        self.cutoff.clamp(LOWEST_CUTOFF, HIGHEST_SHARE * rate)
    }
}

/// A sample on its way in, and the rate it comes at.
#[derive(Clone, Copy)]
pub struct Sample {
    pub input: f64,
    pub rate: f64,
}

/// How the knob's turn is bent before Drive climbs, under one so that the grit comes on sooner in the knob's travel.
const DRIVE_BEND: f64 = 0.75;

/// What Drive, from 0 to 1, does to a circuit that takes a full-scale sample at one level when undriven and at another at
/// full Drive: the gain into it, climbing exponentially, so that each step of the knob sounds as large as the last, and
/// the gain after it, which holds the level as Drive rises by the square root of the knob's gain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DriveGain {
    pub input: f64,
    pub output: f64,
}

impl DriveGain {
    pub fn new(drive: f64, undriven: f64, most: f64) -> DriveGain {
        let gain = (most / undriven).powf(drive.clamp(0.0, 1.0).powf(DRIVE_BEND));
        DriveGain {
            input: undriven * gain,
            output: 1.0 / (undriven * gain.sqrt()),
        }
    }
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
    /// Seed what makes the instrument's filter a unit of its own by a number, such as the instrument's: the spread of
    /// its parts.
    pub fn seed_unit(&mut self, seed: u64) {
        self.ladder.unit = StageUnit::seeded(seed, &ladder::SPREAD);
        self.ota.unit = StageUnit::seeded(seed, &ota::SPREAD);
    }

    /// The filter a spec describes, or None for none or the low-pass gate.
    pub fn compiled(spec: &Value, rate: f64) -> Option<FilterPart> {
        // No filter, the low-pass gate (its own part), or a name no registry holds builds no filter here.
        let named = word(spec, spec::TYPE, NO_FILTER);
        let entry = registry::entry(REGISTRY, named)?;
        let Slot::Filter(kind) = entry.build else {
            return None;
        };
        let rules = kind.rules();
        let mode = rules.mode_of(word(spec, spec::MODE, spec::LOW));
        let mut own = OwnSettings {
            cutoff: number(spec, spec::CUTOFF, DEFAULT_CUTOFF_HERTZ),
            amount: number(spec, spec::ENV_AMOUNT, 0.0),
            poles: STAGES,
            bass_compensation: 0.0,
            fm: 0.0,
        };
        (rules.own_settings)(spec, &mut own);
        let drive = number(spec, spec::DRIVE, 0.0);
        Some(FilterPart {
            kind,
            mode,
            cutoff: own.cutoff,
            resonance: number(spec, spec::RESONANCE, 0.0).clamp(0.0, 1.0),
            amount: own.amount,
            key_track: number(spec, spec::KEY_TRACK, 0.0),
            push: (1.0 + drive * MOST_DRIVE) * rules.push,
            ladder: LadderSettings::new(drive, own.bass_compensation, own.poles),
            ota: OtaSettings::new(drive),
            poles: own.poles,
            fm: own.fm,
            rate,
        })
    }

    /// One sample through the filter, its coefficients worked out for it.
    #[inline]
    pub fn process(&self, state: &mut FilterState, input: f64, moves: FilterMoves) -> f64 {
        let tuned = Tuned {
            cutoff: self.cutoff * octaves_ratio(moves.octaves + self.fm * input),
            resonance: (self.resonance + moves.resonance).clamp(0.0, 1.0),
        };
        let rate = self.rate;
        let sample = Sample { input, rate };
        match self.kind {
            FilterKind::Ladder => {
                state.ladder.prepare(&self.ladder, tuned, rate);
                state.ladder.process(&self.ladder, input, rate)
            }
            FilterKind::Diode => {
                let acid = state.acid.get_or_insert_with(|| AcidFilterState::new(rate));
                acid.prepare(tuned.cutoff, tuned.resonance, rate);
                acid.process(input, self.push)
            }
            FilterKind::Ota => state.ota.process(&self.ota, tuned, sample),
            FilterKind::Multimode => {
                let settings = MultimodeSettings {
                    mode: self.mode,
                    push: self.push,
                };
                state.multimode.process(settings, tuned, sample)
            }
            FilterKind::SallenKey => {
                let settings = SallenKeySettings {
                    form: match self.mode {
                        FilterMode::High => sallen_key::Form::High,
                        _ => sallen_key::Form::Low,
                    },
                    push: self.push,
                };
                state.sallen_key.process(settings, tuned, sample)
            }
        }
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
    use crate::dsp::OCTAVE;

    /// The cutoff the tests' filters stand at where a test names none, in hertz, and the level of the quiet sine a
    /// filter's loudness is read by.
    const TRIED_CUTOFF: f64 = 1000.0;
    const QUIET_LEVEL: f64 = 0.1;
    /// The level of the tones the tests' spectra are read from, half of full scale.
    const TONE_LEVEL: f64 = 0.5;
    /// The second and third harmonics, by their numbers.
    const SECOND_HARMONIC: usize = 2;
    const THIRD_HARMONIC: usize = 3;

    fn moved(octaves: f64) -> FilterMoves {
        FilterMoves {
            octaves,
            ..FilterMoves::default()
        }
    }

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
            let out = filter.process(
                &mut state,
                sine(frequency, QUIET_LEVEL, place),
                FilterMoves::default(),
            );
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
            let out = filter.process(&mut state, input, FilterMoves::default());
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
                let silent = (0..SECOND)
                    .all(|_| filter.process(&mut quiet, 0.0, FilterMoves::default()) == 0.0);
                assert!(silent, "{kind} at {cutoff} Hz sounds from silence");
            }
        }
    }

    #[test]
    fn no_filter_rings_on_after_its_resonance_is_swept_at_audio_rate() {
        let (hertz, half, rung_out) = (2_000.0, 0.5, 1e-4);
        let (swept_for, dies_within) = (HALF_SECOND, SECOND + SECOND);
        for kind in REGISTRY
            .iter()
            .filter(|entry| matches!(entry.build, Slot::Filter(_)))
            .map(|entry| entry.name)
        {
            let filter = part_at(kind, half, 1.0, TRIED_CUTOFF);
            let mut state = FilterState::default();
            let mut late: f64 = 0.0;
            for place in 0..swept_for + dies_within + QUARTER_SECOND {
                let sounds = place < swept_for;
                let input = if sounds {
                    saw(MEASURED_NOTE, 1.0, place)
                } else {
                    0.0
                };
                let moves = FilterMoves {
                    octaves: 0.0,
                    resonance: sine(hertz, half, place),
                };
                let out = filter.process(&mut state, input, moves);
                if place > swept_for + dies_within {
                    late = late.max(out.abs());
                }
            }
            assert!(late < rung_out, "{kind} still rings: {late}");
        }
    }

    #[test]
    fn an_undriven_ota_passes_a_loud_bass_note_clean() {
        use crate::dsp::spectrum::harmonic_decibels;
        let (hertz, open, clean, gritty) = (100, 4_000.0, -60.0, -35.0);
        let third = |drive: f64| {
            let filter = part_at(spec::OTA, 0.0, drive, open);
            let mut state = FilterState::default();
            let out: Vec<f32> = (0..TWO_SECONDS)
                .map(|place| {
                    let input = sine(hertz as f64, 1.0, place);
                    filter.process(&mut state, input, FilterMoves::default()) as f32
                })
                .collect();
            harmonic_decibels(&out, SECOND, hertz, THIRD_HARMONIC)
        };
        assert!(third(0.0) < clean, "{:.1} dB", third(0.0));
        assert!(third(1.0) > gritty, "{:.1} dB", third(1.0));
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
                let out = filter.process(
                    &mut state,
                    (place as f64 * input_step).sin(),
                    moved(octaves),
                );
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
                        .process(
                            &mut state,
                            sine(near_cutoff, amplitude, place),
                            FilterMoves::default(),
                        )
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
                        .process(
                            &mut state,
                            sine(TRIED_CUTOFF, amplitude, place),
                            FilterMoves::default(),
                        )
                        .abs()
                })
                .fold(0.0_f64, f64::max)
        };
        let (quiet, loud, rung_up, held) = (0.01, 1.0, 2.0, 4.0);
        assert!(peak(quiet) / quiet > rung_up, "a quiet sine still rings up");
        assert!(peak(loud) < held, "{}", peak(loud));
    }

    /// Drive's curve runs inside each filter's oversampling and is anti-aliased: a loud 5 kHz sine through a fully driven
    /// filter comes out with its stray tones well under its harmonics.
    #[test]
    fn a_driven_filter_folds_little_back_on_a_high_note() {
        use crate::dsp::spectrum::stray_decibels;
        let (hertz, loud, resonance, open) = (5_003, 0.9, 0.6, 9000.0);
        let (clean, diode) = (-40.0, -30.0);
        for (kind, most_stray) in [
            (spec::LADDER, clean),
            (spec::OTA, clean),
            (spec::MULTIMODE, clean),
            (spec::SALLEN_KEY, clean),
            (spec::DIODE, diode),
        ] {
            let filter = part_at(kind, resonance, 1.0, open);
            let mut state = FilterState::default();
            let out: Vec<f32> = (0..TWO_SECONDS)
                .map(|place| {
                    filter.process(
                        &mut state,
                        sine(hertz as f64, loud, place),
                        FilterMoves::default(),
                    ) as f32
                })
                .collect();
            let stray = stray_decibels(&out, SECOND, hertz);
            assert!(stray < most_stray, "{kind}: {stray:.1} dB");
        }
    }

    /// How loud a saw comes out of a filter once it has settled, in decibels.
    fn saw_level(filter: &FilterPart) -> f64 {
        use crate::dsp::testing::rms;
        let hertz = 55.0;
        let mut state = FilterState::default();
        let out: Vec<f32> = (0..SECOND)
            .map(|place| {
                let input = saw(hertz, TONE_LEVEL, place);
                filter.process(&mut state, input, FilterMoves::default()) as f32
            })
            .collect();
        decibels(rms(&out[HALF_SECOND..]))
    }

    #[test]
    fn drive_makes_no_filter_quieter() {
        let (low, high, most_lost) = (0.5, 0.9, 0.5);
        let filters = REGISTRY
            .iter()
            .filter(|entry| matches!(entry.build, Slot::Filter(_)));
        for kind in filters.map(|entry| entry.name) {
            for resonance in [0.0, low, high] {
                let level = |drive: f64| saw_level(&part_at(kind, resonance, drive, TRIED_CUTOFF));
                let lost = level(0.0) - level(1.0);
                assert!(lost < most_lost, "{kind} at {resonance}: {lost:.1} dB");
            }
        }
    }

    #[test]
    fn a_driven_sallen_key_keeps_its_peak() {
        let (resonance, quiet_peak) = (0.9, 2.0);
        let driven = part_at(spec::SALLEN_KEY, resonance, 1.0, TRIED_CUTOFF);
        let bass = 100.0;
        let peak = loudness(&driven, TRIED_CUTOFF) / loudness(&driven, bass);
        assert!(peak > 1.0 / quiet_peak, "{peak:.2}");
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
        let second = |unit: StageUnit| {
            let (resonance, drive, cutoff) = (0.3, 0.5, 4000.0);
            let mut filter = part_at(spec::LADDER, resonance, drive, cutoff);
            filter.ladder.unit = unit;
            let mut state = FilterState::default();
            let out: Vec<f32> = (0..TWO_SECONDS)
                .map(|place| {
                    filter.process(
                        &mut state,
                        sine(hertz as f64, TONE_LEVEL, place),
                        FilterMoves::default(),
                    ) as f32
                })
                .collect();
            harmonic_decibels(&out, SECOND, hertz, SECOND_HARMONIC)
        };
        let matched = StageUnit::matched();
        assert!(
            second(StageUnit::seeded(1, &ladder::SPREAD)) > heard,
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
                filter.process(
                    &mut state,
                    sine(hertz as f64, TONE_LEVEL, place),
                    FilterMoves::default(),
                ) as f32
            })
            .collect();
        harmonic_decibels(&out, SECOND, hertz, THIRD_HARMONIC)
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
            .map(|place| filter.process(&mut state, saw(place), FilterMoves::default()) as f32)
            .collect();
        let peak = harmonic_decibels(&out, SECOND, hertz, near_cutoff);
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
                filter.process(&mut state, saw(MEASURED_NOTE, level, place), moved(octaves))
            })
            .collect()
    }

    /// A filter of a kind at every measured setting.
    fn measured_filters(kind: &str) -> Vec<FilterPart> {
        let mut filters = Vec::new();
        for cutoff in MEASURED_CUTOFFS {
            for resonance in MEASURED_RESONANCES {
                for drive in MEASURED_DRIVES {
                    filters.push(part_at(kind, resonance, drive, cutoff));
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
