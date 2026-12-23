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
//! - Growl: a two-pole state-variable filter whose integrators are starved op-amps, slewing the harder the lower its
//!   cutoff, low or band, its peak hard or softened by diodes, its two halves as uneven as asked.
//! - Multimode: a state-variable filter whose damping grows with its peak, low, band, high or notch, its Q from the resonance.
//!
//! The cutoff is moved in octaves a sample by Env2 through the Env amount, key tracking and the mod matrix, and each
//! filter's coefficients are worked out at every sample.

pub(crate) mod common;
pub(crate) mod diode;
pub mod growl;
pub mod ladder;
pub(crate) mod multimode;
pub(crate) mod pictures;
#[cfg(test)]
pub(crate) mod testing;
pub mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{self, HasLayout, HasSettings, ObjectLayout};
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::marks;

use self::common::CompiledCommon;
use self::diode::{AcidFilterState, DiodeFilter};
use self::growl::{CompiledGrowl, GrowlFilter, GrowlPeak, GrowlState};
use self::ladder::{CompiledLadder, LadderFilter, LadderState};
use self::multimode::{CompiledMultimode, MultimodeFilter, MultimodeState};
use crate::constants::{spec, tabs};
use crate::dsp::cutoff::octaves_ratio;
use crate::dsp::four_stages::{StageUnit, STAGES};
use crate::dsp::response::Response;
use crate::dsp::saturation::Push;
use crate::dsp::smoother::GlidingValue;
use crate::dsp::{HIGHEST_SHARE, LOWEST_CUTOFF};
use crate::pictures::PicturePlan;
use crate::registry::{self, Registered};
use crate::synth::matrix::offered::DestinationOffer;
use crate::synth::matrix::Destination;
use crate::synth::sound::PartType;
use crate::synth::text as synth_text;
use crate::{declared, MatrixOffers, Part, Unit};

/// What every type of filter gives the Mod Matrix: its cutoff and its resonance to move.
pub(crate) const OFFERS: MatrixOffers = MatrixOffers {
    sources: &[],
    destinations: &[
        DestinationOffer::new(spec::CUTOFF, text::MSG_CUTOFF_OFFER, Destination::Cutoff),
        DestinationOffer::new(spec::RESONANCE, text::MSG_RESONANCE_OFFER, Destination::Resonance),
    ],
};

/// How far Env 2 at its top moves a filter's cutoff at the full Env amount, in octaves.
const ENVELOPE_OCTAVES: f64 = 4.0;
const MOST_DRIVE: f64 = 10.0;
/// The Filter slot's name when it holds no filter.
pub const NO_FILTER: &str = spec::NONE;
/// The Filter slot's type, no filter where its data names none.
pub(crate) static FILTER_TYPE: PartType = PartType::playing(NO_FILTER);

/// What a registered filter is: one of the filters this module runs, or none.
pub(crate) enum FilterChoice {
    Filter(FilterType),
    /// The slot left empty: no filter.
    Empty,
}

/// Every filter's Cutoff, in hertz, and what it starts at.
const CUTOFF_HERTZ: (i64, i64) = (20, 18_000);
const STARTING_CUTOFF: i64 = 1_200;
const STARTING_RESONANCE: i64 = 25;
const STARTING_ENV_AMOUNT: i64 = 50;
const STARTING_KEY_TRACK: i64 = 50;

pub(crate) static CUTOFF: Setting<WholeKind> =
    declared::gauge(spec::CUTOFF, text::MSG_CUTOFF, CUTOFF_HERTZ, Unit::Hertz)
        .defaulting_to(STARTING_CUTOFF);
pub(crate) static ENV_AMOUNT: Setting<WholeKind> =
    declared::signed_percent(spec::ENV_AMOUNT, text::MSG_ENV_AMOUNT)
        .defaulting_to(STARTING_ENV_AMOUNT);
pub(crate) static KEY_TRACK: Setting<WholeKind> =
    declared::percent(spec::KEY_TRACK, synth_text::MSG_KEY_TRACK, STARTING_KEY_TRACK);

/// The settings every filter has that each type starts at values of its own, its Resonance and Drive, declared by the
/// type beside it under the shared keys, so that its page, its file and its sound read the one start.
pub(crate) struct StartedSettings {
    pub(crate) resonance: Setting<WholeKind>,
    pub(crate) drive: Setting<WholeKind>,
}

impl StartedSettings {
    /// The shared Resonance and Drive starting at a type's values, each in percent.
    pub(crate) const fn new(resonance: i64, drive: i64) -> StartedSettings {
        StartedSettings {
            resonance: declared::percent(spec::RESONANCE, synth_text::MSG_RESONANCE, resonance),
            drive: declared::percent(spec::DRIVE, synth_text::MSG_DRIVE, drive),
        }
    }
}

/// Where a type starts Resonance and Drive unless it declares its own.
pub(crate) static USUAL_STARTS: StartedSettings = StartedSettings::new(STARTING_RESONANCE, 0);

/// A type of filter's object: its settings, and the starts it declares for the settings every filter has.
pub(crate) trait FilterObject: HasSettings {
    const STARTS: &'static StartedSettings;
}

/// Every filter type a voice's Filter offers, each its name and its name on the picker, the empty slot first.
pub fn offered() -> Vec<(&'static str, &'static str)> {
    registry::offered(REGISTRY)
}

/// One filter as the program knows it: its name, its description beside its sound (none for the empty slot), what it
/// is, its editor (none for the empty slot), and how it is drawn.
pub struct FilterEntry {
    pub name: &'static str,
    pub part: Option<&'static Part>,
    pub(crate) build: FilterChoice,
    pub(crate) editor: Option<SavedObjectAccess>,
    pub(crate) pictures: PicturePlan,
}

impl Registered for FilterEntry {
    fn name(&self) -> &'static str {
        self.name
    }

    fn part(&self) -> Option<&'static Part> {
        self.part
    }

    fn shown_name(&self) -> &'static str {
        self.part.map_or(marks::MSG_NONE_SHOWN, |part| part.shown_name)
    }

    fn picture_plan(&self) -> Option<PicturePlan> {
        Some(self.pictures)
    }

    fn editor(&self) -> Option<SavedObjectAccess> {
        self.editor
    }
}

/// Every filter, the one list of them, the empty slot first.
pub static REGISTRY: &[FilterEntry] = &[
    FilterEntry {
        name: NO_FILTER,
        part: None,
        build: FilterChoice::Empty,
        editor: None,
        pictures: PicturePlan::Nothing(text::MSG_NO_FILTER_DRAWN),
    },
    FilterEntry {
        name: diode::DIODE.name,
        part: Some(&diode::DIODE),
        build: FilterChoice::Filter(FilterType::Diode),
        editor: Some(SavedObjectAccess::of::<DiodeFilter>()),
        pictures: diode::PICTURES,
    },
    FilterEntry {
        name: growl::GROWL.name,
        part: Some(&growl::GROWL),
        build: FilterChoice::Filter(FilterType::Growl),
        editor: Some(SavedObjectAccess::of::<GrowlFilter>()),
        pictures: growl::PICTURES,
    },
    FilterEntry {
        name: ladder::LADDER.name,
        part: Some(&ladder::LADDER),
        build: FilterChoice::Filter(FilterType::Ladder),
        editor: Some(SavedObjectAccess::of::<LadderFilter>()),
        pictures: ladder::PICTURES,
    },
    FilterEntry {
        name: multimode::MULTIMODE.name,
        part: Some(&multimode::MULTIMODE),
        build: FilterChoice::Filter(FilterType::Multimode),
        editor: Some(SavedObjectAccess::of::<MultimodeFilter>()),
        pictures: multimode::PICTURES,
    },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FilterType {
    Ladder,
    Diode,
    Growl,
    Multimode,
}

impl FilterType {
    /// The filter of this type a part's data holds, as the voice plays it at a sample rate.
    fn compiled(self, data: &Data, rate: f64) -> CompiledFilter {
        match self {
            FilterType::Ladder => LadderFilter::from_data(data).compiled(rate),
            FilterType::Diode => DiodeFilter::from_data(data).compiled(rate),
            FilterType::Growl => GrowlFilter::from_data(data).compiled(rate),
            FilterType::Multimode => MultimodeFilter::from_data(data).compiled(rate),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FilterMode {
    Low,
    Band,
    High,
    Notch,
}

/// How much harder Drive pushes a filter than the others: as hard, for every type but the Diode.
pub(crate) const EVEN_PUSH: f64 = 1.0;

/// The settings a type of filter works out for itself as it is built, each starting from what every filter has.
pub(crate) struct TypeSettings {
    pub(crate) cutoff: f64,
    pub(crate) amount: f64,
    pub(crate) poles: usize,
    pub(crate) bass_compensation: f64,
    pub(crate) fm: f64,
    pub(crate) uneven: f64,
    pub(crate) peak: GrowlPeak,
}

impl TypeSettings {
    /// What every filter has before its type works out its own: the shared cutoff and Env amount, all four poles, no
    /// bass given back, no Filter FM, matched halves and a hard peak.
    pub(crate) fn of(common: &CompiledCommon) -> TypeSettings {
        TypeSettings {
            cutoff: common.cutoff,
            amount: common.amount,
            poles: STAGES,
            bass_compensation: 0.0,
            fm: 0.0,
            uneven: 0.0,
            peak: GrowlPeak::Hard,
        }
    }
}

/// What a type of filter builds its part from: its kind, its mode, how much harder Drive pushes it, its shared and its
/// own settings, and the sample rate.
pub(crate) struct FilterBuild {
    pub(crate) kind: FilterType,
    pub(crate) mode: FilterMode,
    pub(crate) push: f64,
    pub(crate) common: CompiledCommon,
    pub(crate) own: TypeSettings,
    pub(crate) rate: f64,
}

/// A filter type's page: one tab, its settings in one column, headed by nothing.
pub(crate) fn filter_layout<O: HasLayout>(
    entries: Vec<described::ObjectSetting<O>>,
) -> ObjectLayout<O> {
    ObjectLayout::column(tabs::FILTER, entries)
}

/// A filter's settings, shared by every note that has its own.
#[derive(Clone, Copy, Debug)]
pub struct CompiledFilter {
    pub(crate) kind: FilterType,
    pub(crate) mode: FilterMode,
    /// Its Cutoff in hertz, its Resonance, its Env amount and its Key track as shares, each gliding where an edit moves
    /// it.
    pub(crate) cutoff: GlidingValue,
    pub(crate) resonance: GlidingValue,
    amount: GlidingValue,
    key_track: GlidingValue,
    /// How hard Drive pushes the sound into the Diode and the Multimode, gliding where an edit moves it.
    push: Push,
    /// The Ladder's own settings: its unit, seeded by the instrument, Drive, Bass compensation and slope.
    pub(crate) ladder: CompiledLadder,
    /// Growl's own settings: Drive's gains, its unit, seeded by the instrument and scaled by Uneven, and its Peak.
    pub(crate) growl: CompiledGrowl,
    /// How far the oscillator moves the Diode's cutoff, in octaves at full level: Filter FM, which the Modded circuit
    /// adds, gliding where an edit moves it.
    fm: GlidingValue,
    pub(crate) rate: f64,
}

/// What a filter keeps from sample to sample: each type's circuit.
#[derive(Clone, Copy, Default, Debug)]
pub struct FilterState {
    /// The Diode filter's own circuit, the acid bass's (`diode/`), made the first time it plays.
    acid: Option<AcidFilterState>,
    /// Growl's circuit (`growl/`), made the first time it plays.
    growl: Option<GrowlState>,
    multimode: MultimodeState,
    ladder: LadderState,
}

/// How far a sample's cutoff is moved, in octaves, and its resonance, as a share; and how much of an edit's move the
/// filter's settings have still to go.
#[derive(Clone, Copy, Debug, Default)]
pub struct FilterModulation {
    pub octaves: f64,
    pub resonance: f64,
    pub edit_left: f64,
}

/// The cutoff in hertz and the resonance from 0 to 1 that a sample is filtered at.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CutoffAndResonance {
    pub(crate) cutoff: f64,
    pub(crate) resonance: f64,
}

impl CutoffAndResonance {
    /// The cutoff held within what a rate can take.
    #[inline]
    pub(crate) fn held(&self, rate: f64) -> f64 {
        self.cutoff.clamp(LOWEST_CUTOFF, HIGHEST_SHARE * rate)
    }
}

/// A sample on its way in, the rate it comes at, and how much of an edit's move the filter's settings have still to go.
#[derive(Clone, Copy)]
pub(crate) struct FilterInput {
    pub(crate) input: f64,
    pub(crate) rate: f64,
    pub(crate) edit_left: f64,
}

/// How the knob's turn is bent before Drive climbs, under one so that the grit comes on sooner in the knob's travel.
const DRIVE_BEND: f64 = 0.75;

/// How a circuit takes Drive: the level a full-scale sample reaches in it when undriven and at full Drive, in the
/// circuit's own units, and the power of the knob's gain the output is turned down by to hold the level, one half
/// (its square root) for a circuit whose loudness grows with the root of its drive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DriveLevels {
    pub(crate) undriven: f64,
    pub(crate) most: f64,
    pub(crate) held: f64,
}

/// The power of Drive's gain that holds the level of a circuit whose loudness grows with the root of its drive.
pub(crate) const ROOT_HELD: f64 = 0.5;

/// What Drive, from 0 to 1, does to a circuit by its levels: the gain into it, climbing exponentially, so that each
/// step of the knob sounds as large as the last, and the gain after it, which holds the level as Drive rises; each
/// gliding where an edit moves Drive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DriveGain {
    input: GlidingValue,
    output: GlidingValue,
}

impl DriveGain {
    pub(crate) fn new(drive: f64, levels: &DriveLevels) -> DriveGain {
        let DriveLevels { undriven, most, held } = *levels;
        let gain = (most / undriven).powf(drive.clamp(0.0, 1.0).powf(DRIVE_BEND));
        DriveGain {
            input: GlidingValue::new(undriven * gain),
            output: GlidingValue::new(1.0 / (undriven * gain.powf(held))),
        }
    }

    /// The gain into the circuit, with an edit's move left as given.
    #[inline]
    pub(crate) fn input(&self, edit_left: f64) -> f64 {
        self.input.value(edit_left)
    }

    /// The gain after the circuit, with an edit's move left as given.
    #[inline]
    pub(crate) fn output(&self, edit_left: f64) -> f64 {
        self.output.value(edit_left)
    }

    /// Glide both gains from where the Drive an edit replaces had them, with as much of that edit's move left.
    pub(crate) fn glide_from(&mut self, old: &DriveGain, left: f64) {
        self.input.glide_from(old.input, left);
        self.output.glide_from(old.output, left);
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

impl CompiledFilter {
    /// Seed what makes the instrument's filter a unit of its own by a number, such as the instrument's: the spread of
    /// its parts.
    pub fn seed_unit(&mut self, seed: u64) {
        self.ladder.unit = StageUnit::seeded(seed, &ladder::SPREAD);
        self.growl.seed(seed);
    }

    /// The filter a part's data holds, or None for none.
    pub fn compiled(data: &Data, rate: f64) -> Option<CompiledFilter> {
        // No filter, or a name no registry holds, builds no filter.
        match registry::entry(REGISTRY, &FILTER_TYPE.value_in(data))?.build {
            FilterChoice::Filter(kind) => Some(kind.compiled(data, rate)),
            FilterChoice::Empty => None,
        }
    }

    /// The part a type of filter builds from its settings.
    pub(crate) fn of(build: FilterBuild) -> CompiledFilter {
        let FilterBuild { kind, mode, push, common, own, rate } = build;
        CompiledFilter {
            kind,
            mode,
            cutoff: GlidingValue::new(own.cutoff),
            resonance: GlidingValue::new(common.resonance.clamp(0.0, 1.0)),
            amount: GlidingValue::new(own.amount),
            key_track: GlidingValue::new(common.key_track),
            push: Push::new((1.0 + common.drive * MOST_DRIVE) * push),
            ladder: CompiledLadder::new(common.drive, own.bass_compensation, own.poles),
            growl: CompiledGrowl::new(common.drive, own.uneven, own.peak, mode),
            fm: GlidingValue::new(own.fm),
            rate,
        }
    }

    /// The filter with no Key track, for notes that have no key.
    pub fn without_key_track(self) -> CompiledFilter {
        CompiledFilter { key_track: GlidingValue::new(0.0), ..self }
    }

    /// Glide its Cutoff, Resonance, Env amount, Key track, Drive and Filter FM and the Ladder's Bass compensation from
    /// where the filter an edit replaces had them, with as much of that edit's move left.
    pub fn glide_from(&mut self, old: &CompiledFilter, left: f64) {
        self.cutoff.glide_from(old.cutoff, left);
        self.resonance.glide_from(old.resonance, left);
        self.amount.glide_from(old.amount, left);
        self.key_track.glide_from(old.key_track, left);
        self.push.glide_from(&old.push, left);
        self.fm.glide_from(old.fm, left);
        self.ladder.glide_from(&old.ladder, left);
        self.growl.glide_from(&old.growl, left);
    }

    /// How far Env 2 at a level moves the cutoff through the Env amount, in octaves, with an edit's move left as given.
    #[inline]
    pub fn swept_octaves(&self, env2: f64, edit_left: f64) -> f64 {
        env2 * self.amount.value(edit_left) * ENVELOPE_OCTAVES
    }

    /// Its Key track, with an edit's move left as given.
    #[inline]
    pub fn key_track(&self, edit_left: f64) -> f64 {
        self.key_track.value(edit_left)
    }

    /// Whether it follows the key, or glides from following it.
    pub fn tracks_key(&self) -> bool {
        !self.key_track.is_zero()
    }

    /// Whether Env 2 moves it through its Env amount, or glides from moving it.
    pub fn is_swept(&self) -> bool {
        !self.amount.is_zero()
    }

    /// The cutoff and the resonance as a sample's modulation moves them.
    #[inline]
    fn tuned(&self, moves: FilterModulation) -> CutoffAndResonance {
        let left = moves.edit_left;
        CutoffAndResonance {
            cutoff: self.cutoff.value(left) * octaves_ratio(moves.octaves),
            resonance: (self.resonance.value(left) + moves.resonance).clamp(0.0, 1.0),
        }
    }

    /// What the filter does to a steady sine of a frequency, so quiet that nothing in the circuit saturates and the
    /// oscillator does not move the cutoff, with what Drive pushes into the filter and turns down after it left out.
    pub(crate) fn quiet_response(&self, moves: FilterModulation, hertz: f64) -> Response {
        let (tuned, rate) = (self.tuned(moves), self.rate);
        match self.kind {
            FilterType::Ladder => self.ladder.quiet_response(tuned, hertz, rate),
            FilterType::Diode => {
                let mut acid = AcidFilterState::new(rate);
                acid.prepare(tuned.cutoff, tuned.resonance, rate);
                acid.quiet_response(hertz, rate)
            }
            FilterType::Growl => self.growl.quiet_response(tuned, hertz, rate),
            FilterType::Multimode => multimode::quiet_response(self.mode, tuned, hertz, rate),
        }
    }

    /// One sample through the filter, its coefficients worked out for it.
    #[inline]
    pub fn process(&self, state: &mut FilterState, input: f64, moves: FilterModulation) -> f64 {
        let left = moves.edit_left;
        let octaves = moves.octaves + self.fm.value(left) * input;
        let tuned = self.tuned(FilterModulation { octaves, ..moves });
        let rate = self.rate;
        let sample = FilterInput { input, rate, edit_left: left };
        match self.kind {
            FilterType::Ladder => {
                state.ladder.prepare(&self.ladder, tuned, rate);
                state.ladder.process(&self.ladder, sample)
            }
            FilterType::Diode => {
                let acid = state.acid.get_or_insert_with(|| AcidFilterState::new(rate));
                acid.prepare(tuned.cutoff, tuned.resonance, rate);
                acid.process(input, self.push.now(left).gain)
            }
            FilterType::Growl => {
                let growl = state.growl.get_or_insert_with(|| GrowlState::new(rate));
                growl.process(&self.growl, tuned, sample)
            }
            FilterType::Multimode => {
                let settings = CompiledMultimode { mode: self.mode, push: self.push.now(left) };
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
        is_steady, largest_difference, measured_filters, moved, part, part_at, swept_saw,
        MEASURED_NOTE, TONE_LEVEL, TRIED_CUTOFF,
    };
    use crate::synth::testing::settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits;

    /// No filter self-oscillates at any setting: at full Resonance and full Drive an impulse's ringing dies away, and
    /// silence stays silent (`.claude/rules/SYNTHS.md`).
    /// The loudest an impulse rings in a filter from a number of samples after it, for a quarter of a second.
    fn loudest_after_ringing(filter: &CompiledFilter, dies_within: usize) -> f64 {
        let mut state = FilterState::default();
        let mut late: f64 = 0.0;
        for place in 0..dies_within + QUARTER_SECOND {
            let input = if place == 0 { 1.0 } else { 0.0 };
            let out = filter.process(&mut state, input, FilterModulation::default());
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
        for kind in filter_names() {
            for cutoff in [low, TRIED_CUTOFF, high] {
                let filter = part_at(kind, 1.0, 1.0, cutoff);
                let late = loudest_after_ringing(&filter, dies_within);
                assert!(late < rung_out, "{kind} at {cutoff} Hz still rings: {late}");
                let mut quiet = FilterState::default();
                let silent = (0..SECOND)
                    .all(|_| filter.process(&mut quiet, 0.0, FilterModulation::default()) == 0.0);
                assert!(silent, "{kind} at {cutoff} Hz sounds from silence");
            }
        }
    }

    #[test]
    fn no_filter_rings_on_after_its_resonance_is_swept_at_audio_rate() {
        let (hertz, half, rung_out) = (2_000.0, 0.5, 1e-4);
        let (swept_for, dies_within) = (HALF_SECOND, SECOND + SECOND);
        for kind in filter_names() {
            let filter = part_at(kind, half, 1.0, TRIED_CUTOFF);
            let mut state = FilterState::default();
            let mut late: f64 = 0.0;
            for place in 0..swept_for + dies_within + QUARTER_SECOND {
                let sounds = place < swept_for;
                let input = if sounds { saw(MEASURED_NOTE, 1.0, place) } else { 0.0 };
                let moves = FilterModulation {
                    resonance: sine(hertz, half, place),
                    ..FilterModulation::default()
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
    fn every_filter_stays_finite_under_a_wild_sweep() {
        let (sweep_octaves, sweep_samples, input_step, bound) = (8.0, 300.0, 0.37, 16.0);
        for kind in filter_names() {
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
        for (kind, most_stray) in [
            (spec::LADDER, clean),
            (spec::MULTIMODE, clean),
            (spec::DIODE, diode),
            (growl::constants::NAME, clean),
        ] {
            let filter = part_at(kind, resonance, 1.0, open);
            let mut state = FilterState::default();
            let out: Vec<f32> = (0..TWO_SECONDS)
                .map(|place| {
                    filter.process(
                        &mut state,
                        sine(hertz as f64, loud, place),
                        FilterModulation::default(),
                    ) as f32
                })
                .collect();
            let stray = stray_decibels(&out, SECOND, hertz);
            assert!(stray < most_stray, "{kind}: {stray:.1} dB");
        }
    }

    /// How loud a saw comes out of a filter once it has settled, in decibels.
    fn saw_level(filter: &CompiledFilter) -> f64 {
        use crate::dsp::testing::rms;
        let hertz = 55.0;
        let mut state = FilterState::default();
        let out: Vec<f32> = (0..SECOND)
            .map(|place| {
                let input = saw(hertz, TONE_LEVEL, place);
                filter.process(&mut state, input, FilterModulation::default()) as f32
            })
            .collect();
        decibels(rms(&out[HALF_SECOND..]))
    }

    /// The filters that run here, each by its name.
    fn filter_names() -> impl Iterator<Item = &'static str> {
        REGISTRY
            .iter()
            .filter(|entry| matches!(entry.build, FilterChoice::Filter(_)))
            .map(|entry| entry.name)
    }

    /// Every filter at the shared settings' defaults plays a saw about as loud as the others: within 2 dB of their
    /// mean.
    #[test]
    fn every_filter_plays_about_as_loud_as_the_others() {
        use crate::dsp::PERCENT;
        let within = 2.0;
        let resonance = STARTING_RESONANCE as f64 / PERCENT;
        let levels: Vec<(&str, f64)> = filter_names()
            .map(|kind| (kind, saw_level(&part_at(kind, resonance, 0.0, STARTING_CUTOFF as f64))))
            .collect();
        let mean = levels.iter().map(|(_, level)| level).sum::<f64>() / levels.len() as f64;
        for (kind, level) in levels {
            assert!((level - mean).abs() < within, "{kind}: {level:.1} dB against {mean:.1} dB");
        }
    }

    /// The shape of a resonant, driven saw's spectrum through a filter: each third octave's level.
    fn spectrum_shape(kind: &str) -> Vec<f64> {
        use crate::dsp::spectrum::band_decibels;
        let (resonance, drive, hertz) = (0.9, 0.5, 110.0);
        let filter = part_at(kind, resonance, drive, TRIED_CUTOFF);
        let mut state = FilterState::default();
        let out: Vec<f64> = (0..TWO_SECONDS)
            .map(|place| {
                filter.process(
                    &mut state,
                    saw(hertz, TONE_LEVEL, place),
                    FilterModulation::default(),
                )
            })
            .collect();
        band_decibels(&out, SECOND)
    }

    /// No two filters sound alike: through any two, a resonant, driven saw's spectrum differs by at least 3 dB in some
    /// third octave.
    #[test]
    fn no_two_filters_sound_alike() {
        let least_apart = 3.0;
        let shapes: Vec<(&str, Vec<f64>)> =
            filter_names().map(|kind| (kind, spectrum_shape(kind))).collect();
        for (place, (first, first_shape)) in shapes.iter().enumerate() {
            for (second, second_shape) in &shapes[place + 1..] {
                let apart = first_shape
                    .iter()
                    .zip(second_shape)
                    .map(|(a, b)| (a - b).abs())
                    .fold(0.0, f64::max);
                assert!(apart > least_apart, "{first} and {second}: {apart:.1} dB apart");
            }
        }
    }

    #[test]
    fn drive_makes_no_filter_quieter() {
        let (low, high, most_lost) = (0.5, 0.9, 0.5);
        for kind in filter_names() {
            for resonance in [0.0, low, high] {
                let level = |drive: f64| saw_level(&part_at(kind, resonance, drive, TRIED_CUTOFF));
                let lost = level(0.0) - level(1.0);
                assert!(lost < most_lost, "{kind} at {resonance}: {lost:.1} dB");
            }
        }
    }

    /// Every filter's coefficients are worked out by the quick prewarped tangent and exp2 rather than the library's
    /// tangent and general power, and sound the same: at every measured setting where the filter's motion is steady,
    /// its cutoff swept at audio rate, each filter's sound strays from the library's by under -120 dB of its level.
    /// Where a nudge of its cutoff by a part in a trillion already moves its sound, as a hard-driven Growl's at a high
    /// Q, its samples cannot judge the curves; at least most of the measured settings are steady.
    #[test]
    fn every_filter_with_the_quick_curves_sounds_the_same() {
        let (unheard, least_steady_share) = (-120.0, 0.75);
        for kind in filter_names() {
            let measured = measured_filters(kind);
            let steady: Vec<CompiledFilter> =
                measured.iter().copied().filter(|filter| is_steady(filter, unheard)).collect();
            let share = steady.len() as f64 / measured.len() as f64;
            assert!(share >= least_steady_share, "{kind}: {share:.2} of its settings steady");
            let largest =
                largest_difference(&steady, |filter, level| exactly(|| swept_saw(filter, level)));
            assert!(largest < unheard, "{kind}: {largest:.1} dB");
        }
    }

    #[test]
    fn every_filter_setting_keeps_what_is_set_leaves_its_start_out_and_refuses_past_its_limits() {
        for entry in REGISTRY {
            if let Some(editor) = entry.editor {
                settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits(
                    entry.name, &editor,
                );
            }
        }
    }
}
