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
//! - Multimode: a state-variable filter whose damping grows with its peak, low, band, high or notch, its Q from the resonance.
//!
//! The cutoff is moved in octaves a sample by Env2 through the Env amount, key tracking and the mod matrix, and each
//! filter's coefficients are worked out at every sample.

pub mod common;
pub mod diode;
pub mod ladder;
pub mod multimode;
#[cfg(test)]
pub(crate) mod testing;
pub mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{self, HasLayout, ObjectLayout};
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::{marks, synths};

use self::common::CompiledCommon;
use self::diode::{AcidFilterState, DiodeFilter};
use self::ladder::{LadderFilter, LadderSettings, LadderState};
use self::multimode::{MultimodeFilter, MultimodeSettings, MultimodeState};
use crate::constants::spec;
use crate::dsp::cutoff::octaves_ratio;
use crate::dsp::four_stages::{StageUnit, STAGES};
use crate::dsp::{HIGHEST_SHARE, LOWEST_CUTOFF};
use crate::registry::{self, Registered};
use crate::synth::low_pass_gate;
use crate::values::word;
use crate::{declared, Part, Unit};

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

/// Every filter's Cutoff, in hertz, and what it starts at.
const CUTOFF_HERTZ: (i64, i64) = (20, 18_000);
const STARTING_CUTOFF: i64 = 1_200;
const STARTING_RESONANCE: i64 = 25;
const STARTING_ENV_AMOUNT: i64 = 50;
const STARTING_KEY_TRACK: i64 = 50;

pub static CUTOFF: SettingDeclaration<WholeKind> =
    declared::gauge(spec::CUTOFF, text::MSG_CUTOFF, CUTOFF_HERTZ, Unit::Hertz)
        .defaulting_to(STARTING_CUTOFF);
pub static RESONANCE: SettingDeclaration<WholeKind> =
    declared::percent(spec::RESONANCE, text::MSG_RESONANCE, STARTING_RESONANCE);
pub static ENV_AMOUNT: SettingDeclaration<WholeKind> =
    declared::signed_percent(spec::ENV_AMOUNT, text::MSG_ENV_AMOUNT)
        .defaulting_to(STARTING_ENV_AMOUNT);
pub static KEY_TRACK: SettingDeclaration<WholeKind> =
    declared::percent(spec::KEY_TRACK, text::MSG_KEY_TRACK, STARTING_KEY_TRACK);
pub static DRIVE: SettingDeclaration<WholeKind> =
    declared::percent(spec::DRIVE, text::MSG_DRIVE, 0);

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
        self.part.map_or(marks::MSG_NONE_SHOWN, |part| part.shown_name)
    }
}

/// Every filter, the one list of them, the empty slot first.
pub static REGISTRY: &[Entry] = &[
    Entry { name: NO_FILTER, part: None, build: Slot::Empty },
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
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FilterKind {
    Ladder,
    Diode,
    Multimode,
}

impl FilterKind {
    /// The filter of this type a part's data holds, as the voice plays it at a sample rate.
    fn compiled(self, data: &Data, rate: f64) -> FilterPart {
        match self {
            FilterKind::Ladder => LadderFilter::from_data(data).compiled(rate),
            FilterKind::Diode => DiodeFilter::from_data(data).compiled(rate),
            FilterKind::Multimode => MultimodeFilter::from_data(data).compiled(rate),
        }
    }

    /// The editor of this type's object, for its page.
    fn editor(self) -> SavedObjectAccess {
        match self {
            FilterKind::Ladder => SavedObjectAccess::of::<LadderFilter>(),
            FilterKind::Diode => SavedObjectAccess::of::<DiodeFilter>(),
            FilterKind::Multimode => SavedObjectAccess::of::<MultimodeFilter>(),
        }
    }

    /// The words of the settings this type's object holds, in its file's order.
    fn names(self) -> Vec<&'static str> {
        match self {
            FilterKind::Ladder => LadderFilter::names(),
            FilterKind::Diode => DiodeFilter::names(),
            FilterKind::Multimode => MultimodeFilter::names(),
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

/// How much harder Drive pushes a filter than the others: as hard, for every type but the Diode.
pub const EVEN_PUSH: f64 = 1.0;

/// The settings a type of filter works out for itself as it is built, each starting from what every filter has.
pub(crate) struct OwnSettings {
    pub cutoff: f64,
    pub amount: f64,
    pub poles: usize,
    pub bass_compensation: f64,
    pub fm: f64,
}

impl OwnSettings {
    /// What every filter has before its type works out its own: the shared cutoff and Env amount, all four poles, no
    /// bass given back and no Filter FM.
    pub(crate) fn of(common: &CompiledCommon) -> OwnSettings {
        OwnSettings {
            cutoff: common.cutoff,
            amount: common.amount,
            poles: STAGES,
            bass_compensation: 0.0,
            fm: 0.0,
        }
    }
}

/// What a type of filter builds its part from: its kind, its mode, how much harder Drive pushes it, its shared and its
/// own settings, and the sample rate.
pub(crate) struct FilterBuild {
    pub kind: FilterKind,
    pub mode: FilterMode,
    pub push: f64,
    pub common: CompiledCommon,
    pub own: OwnSettings,
    pub rate: f64,
}

/// A filter type's page: one tab, its settings in one column, headed by nothing.
pub(crate) fn filter_layout<O: HasLayout>(
    entries: Vec<described::ObjectSetting<O>>,
) -> ObjectLayout<O> {
    ObjectLayout::column(synths::MSG_FILTER_TAB, entries)
}

/// The words of the settings the filter type of a name holds, the low-pass gate's in the Filter's place among them;
/// None for the empty slot or a name no registry holds.
pub fn names(name: &str) -> Option<Vec<&'static str>> {
    match registry::entry(REGISTRY, name)?.build {
        Slot::Filter(kind) => Some(kind.names()),
        Slot::Gate => Some(low_pass_gate::GateInFilter::names()),
        Slot::Empty => None,
    }
}

/// The editor of the filter type of a name, for its page, the low-pass gate's in the Filter's place among them; None
/// for the empty slot or a name no registry holds.
pub fn editor(name: &str) -> Option<SavedObjectAccess> {
    match registry::entry(REGISTRY, name)?.build {
        Slot::Filter(kind) => Some(kind.editor()),
        Slot::Gate => Some(SavedObjectAccess::of::<low_pass_gate::GateInFilter>()),
        Slot::Empty => None,
    }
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
    /// The Ladder's own settings: its unit, seeded by the instrument, Drive, Bass compensation and slope.
    pub ladder: LadderSettings,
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
    multimode: MultimodeState,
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
        DriveGain { input: undriven * gain, output: 1.0 / (undriven * gain.sqrt()) }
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
    }

    /// The filter a part's data holds, or None for none or the low-pass gate.
    pub fn compiled(data: &Data, rate: f64) -> Option<FilterPart> {
        // No filter, the low-pass gate (its own part), or a name no registry holds builds no filter here.
        let named = word(data, spec::TYPE, NO_FILTER);
        match registry::entry(REGISTRY, named)?.build {
            Slot::Filter(kind) => Some(kind.compiled(data, rate)),
            Slot::Gate | Slot::Empty => None,
        }
    }

    /// The part a type of filter builds from its settings.
    pub(crate) fn of(build: FilterBuild) -> FilterPart {
        let FilterBuild { kind, mode, push, common, own, rate } = build;
        FilterPart {
            kind,
            mode,
            cutoff: own.cutoff,
            resonance: common.resonance.clamp(0.0, 1.0),
            amount: own.amount,
            key_track: common.key_track,
            push: (1.0 + common.drive * MOST_DRIVE) * push,
            ladder: LadderSettings::new(common.drive, own.bass_compensation, own.poles),
            poles: own.poles,
            fm: own.fm,
            rate,
        }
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
            FilterKind::Multimode => {
                let settings = MultimodeSettings { mode: self.mode, push: self.push };
                state.multimode.process(settings, tuned, sample)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::cutoff::exactly;
    use crate::dsp::testing::{
        decibels, saw, sine, HALF_SECOND, QUARTER_SECOND, SECOND, TWO_SECONDS,
    };
    use crate::synth::filters::testing::{
        largest_difference, moved, part, part_at, swept_saw, MEASURED_NOTE, TONE_LEVEL,
        TRIED_CUTOFF,
    };
    use crate::synth::testing::settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits;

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
                let input = if sounds { saw(MEASURED_NOTE, 1.0, place) } else { 0.0 };
                let moves = FilterMoves { octaves: 0.0, resonance: sine(hertz, half, place) };
                let out = filter.process(&mut state, input, moves);
                if place > swept_for + dies_within {
                    late = late.max(out.abs());
                }
            }
            assert!(late < rung_out, "{kind} still rings: {late}");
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
                    filter.process(&mut state, (place as f64 * input_step).sin(), moved(octaves));
                assert!(out.is_finite() && out.abs() < bound, "{kind}");
            }
        }
    }

    /// Drive's curve runs inside each filter's oversampling and is anti-aliased: a loud 5 kHz sine through a fully driven
    /// filter comes out with its stray tones well under its harmonics.
    #[test]
    fn a_driven_filter_folds_little_back_on_a_high_note() {
        use crate::dsp::spectrum::stray_decibels;
        let (hertz, loud, resonance, open) = (5_003, 0.9, 0.6, 9000.0);
        let (clean, diode) = (-40.0, -30.0);
        for (kind, most_stray) in
            [(spec::LADDER, clean), (spec::MULTIMODE, clean), (spec::DIODE, diode)]
        {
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
        let filters = REGISTRY.iter().filter(|entry| matches!(entry.build, Slot::Filter(_)));
        for kind in filters.map(|entry| entry.name) {
            for resonance in [0.0, low, high] {
                let level = |drive: f64| saw_level(&part_at(kind, resonance, drive, TRIED_CUTOFF));
                let lost = level(0.0) - level(1.0);
                assert!(lost < most_lost, "{kind} at {resonance}: {lost:.1} dB");
            }
        }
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

    #[test]
    fn every_filter_setting_keeps_what_is_set_leaves_its_start_out_and_refuses_past_its_limits() {
        for entry in REGISTRY {
            if let Some(editor) = editor(entry.name) {
                settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits(
                    entry.name, &editor,
                );
            }
        }
    }
}
