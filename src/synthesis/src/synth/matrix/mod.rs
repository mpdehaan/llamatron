// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix: six slots, each a source, an optional via that scales it, a destination and an amount. The normalled
//! routes live outside it (Env1 to the amp, Env2 to the cutoff through the Env amount, the key through Key track), so
//! that its slots stay free. Empty slots and those of no amount are left out when it is compiled.

pub mod offered;
pub(crate) mod renamed;
pub mod route_context;
pub mod settings;
pub(crate) mod source_kind;
#[cfg(test)]
mod tests;
pub mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::control::{ControlKind, Gauge, Strides};
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::format::{Format, Zone};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::listed_word::ListedWordKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::units::share;
use llamatron_math::Rational;
use llamatron_strings::{errors, fill, marks, synths};

use self::offered::{destination_named, source_named, MatrixOffers, OfferTable, SourceOffer};
use self::settings::{MatrixRoute, Polarity};
use self::source_kind::RouteSourceKind;
use crate::constants::spec;
use crate::dsp::{HIGHEST_CONTROL, UNIPOLAR_HALVING};
use crate::effects::knobs::{Knob, KnobModulation};
use crate::pictures::PicturePlan;
use crate::synth::envelopes::ENVELOPE_COUNT;
use crate::synth::modulators::snail::{OUTPUT_COUNT, WEIGHTED_COUNT};
use crate::synth::modulators::LFO_COUNT;
use crate::synth::oscillators::{type_move, OWN_OSCILLATORS};

/// How far a route's Amount reaches either way, in percent.
pub const MOST_AMOUNT: i64 = 100;
/// How many routes the Mod Matrix offers.
pub const MATRIX_SLOTS: i64 = 6;

/// How the Mod Matrix is drawn: as what flows from each route's Source to what the route moves.
pub const PICTURE_PLAN: PicturePlan = PicturePlan::Flows;

/// What the route reads: none, an envelope, a modulator, the oscillators, the note, or a MIDI CC.
pub static SOURCE: Setting<RouteSourceKind> =
    Setting::new(spec::SOURCE, text::MSG_SOURCE, RouteSourceKind)
        .short(text::MSG_SHORT_SOURCE)
        .error_text(errors::ERR_NOT_READ_BY_MATRIX);
/// What scales what the route reads, from the same sources.
pub static VIA: Setting<RouteSourceKind> = Setting::new(spec::VIA, text::MSG_VIA, RouteSourceKind)
    .short(text::MSG_SHORT_VIA)
    .error_text(errors::ERR_NOT_READ_BY_MATRIX);
/// What the route moves: none, or what any part offers the matrix.
pub static DESTINATION: Setting<ListedWordKind> = Setting::new(
    spec::DESTINATION,
    text::MSG_DESTINATION,
    ListedWordKind::built(offered::destination_names),
)
.short(text::MSG_SHORT_DESTINATION)
.error_text(errors::ERR_NOT_READ_BY_MATRIX);
/// Whether a source that swings both ways moves its destination both ways, or one way alone.
pub static POLARITY: Setting<ChoiceKind<Polarity>> =
    Setting::new(spec::POLARITY, text::MSG_POLARITY, ChoiceKind::named(text::MSG_POLARITY_NAMES))
        .short(text::MSG_SHORT_POLARITY);
/// How a route's Amount shows: in percent, with its sign but at none.
static AMOUNT_ZONES: [Zone; 3] = [
    Zone::from(-MOST_AMOUNT, synths::MSG_SIGNED_PERCENT_SHOWN),
    Zone::from(0, marks::MSG_PERCENT_SHOWN),
    Zone::from(1, synths::MSG_SIGNED_PERCENT_SHOWN),
];
/// How far the route moves its destination, either way, in percent; the tab shows the range it moves it over.
pub static AMOUNT: Setting<WholeKind> =
    Setting::new(spec::AMOUNT, text::MSG_AMOUNT, WholeKind::between(-MOST_AMOUNT, MOST_AMOUNT))
        .drawn(ControlKind::Gauge(Gauge::even(Strides::ONES)))
        .formatted_as(Format::zoned(&AMOUNT_ZONES, fill::PERCENT))
        .short(text::MSG_SHORT_AMOUNT);

/// The CC a route reads where a MIDI CC is first chosen: the one most often moving a filter's brightness.
pub const DEFAULT_CONTROL: i64 = 74;

/// The sources a Source reads that a Via cannot.
const SOURCES_ONLY: [&str; 1] = [spec::RANDOM];

/// What a matrix slot reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// An envelope, by its place among the voice's three.
    Envelope(usize),
    Lfo(usize),
    /// One of a Snail's nine outputs, by its slot's place and the output's.
    Snail(usize, usize),
    Velocity,
    /// Whether the note is accented, and whether its step glides, whatever the synth's own Glide.
    Accent,
    Glide,
    Random,
    /// The voice's own oscillator, as it sounded a sample before: an audio-rate source, for FM and AM from the voice itself.
    Oscillator,
    /// One oscillator by its place, sounding or not, from -1 to 1, of a type that plays them one by one: an LFO at
    /// a low Range of Asheville's, or an audio-rate modulator of another.
    Osc(usize),
    /// A MIDI CC, by its place among the CCs the matrix reads, its number kept in the matrix's list of them.
    Control(usize),
}

impl Source {
    /// Whether the source swings from -1 to 1, as an LFO does, rather than rising from 0 to 1, as an envelope does.
    pub(crate) fn is_bipolar(self) -> bool {
        matches!(
            self,
            Source::Lfo(_)
                | Source::Snail(..)
                | Source::Random
                | Source::Oscillator
                | Source::Osc(_)
        )
    }

    /// The source in an envelope's or a Modulators slot, by its place: their offers name place 0 (offered::SourceOffer).
    fn in_slot(self, place: usize) -> Source {
        match self {
            Source::Envelope(_) => Source::Envelope(place),
            Source::Lfo(_) => Source::Lfo(place),
            Source::Snail(_, output) => Source::Snail(place, output),
            other => other,
        }
    }
}

/// What a matrix slot moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination {
    Pitch,
    PulseWidth,
    /// Every oscillator's Detune, in cents.
    Detune,
    /// Every oscillator's Fine, in cents: the tuning moved by tenths of a cent.
    Fine,
    /// The SID's Interval: how far its second oscillator stands from the note, in semitones.
    Interval,
    /// An LFO's rate, by its place, which the instrument's LFOs move alone (rate_routes).
    Rate(usize),
    /// A Snail's weighting of a circuit, by the Snail's place and the circuit's, moved through the newest note.
    Weight(usize, usize),
    /// A knob of an effect block's effect, by the block's place, moved through the newest note.
    Knob(usize, Knob),
    /// One oscillator alone, by its place, of a type that plays them one by one: its pitch, its pulse width, its Detune and its Fine.
    OscPitch(usize),
    OscWidth(usize),
    /// One of Asheville's oscillators' Mix, its level in the mixer, by its place.
    OscMix(usize),
    /// The level of Basic's oscillator.
    Level,
    OscDetune(usize),
    OscFine(usize),
    /// A setting of the oscillator type's own, by its index in `type_move`.
    OfType(usize),
    Cutoff,
    Resonance,
    Amp,
}

impl Destination {
    /// The destination in a Modulators slot or effect block, by its place: their offers name place 0
    /// (offered::DestinationOffer).
    fn in_slot(self, place: usize) -> Destination {
        match self {
            Destination::Rate(_) => Destination::Rate(place),
            Destination::Weight(_, circuit) => Destination::Weight(place, circuit),
            Destination::Knob(_, knob) => Destination::Knob(place, knob),
            other => other,
        }
    }

    /// How far it moves at a route's full amount: semitones of pitch, cents of tuning, octaves of an LFO's rate, or a
    /// share of the whole range.
    fn reach(self) -> f64 {
        match self {
            Destination::Pitch | Destination::Interval | Destination::OscPitch(_) => PITCH_REACH,
            Destination::PulseWidth | Destination::OscWidth(_) => PULSE_WIDTH_REACH,
            Destination::Detune | Destination::OscDetune(_) => DETUNE_REACH_CENTS,
            Destination::Fine | Destination::OscFine(_) => FINE_REACH_CENTS,
            Destination::Rate(_) => RATE_OCTAVES,
            Destination::Cutoff => CUTOFF_REACH,
            _ => FULL_RANGE,
        }
    }
}

/// How far a route at its full amount moves a pitch, in semitones, a pulse width, a share of the cycle, and a cutoff,
/// in octaves.
const PITCH_REACH: f64 = 24.0;
const PULSE_WIDTH_REACH: f64 = 0.4;
const CUTOFF_REACH: f64 = 6.0;
/// How far Detune and Fine move every oscillator's tuning at their source's full value, in cents: a semitone, and a
/// tenth of one.
const DETUNE_REACH_CENTS: f64 = 100.0;
const FINE_REACH_CENTS: f64 = 10.0;
/// How many octaves an LFO's rate moves at a route's full amount, up or down.
const RATE_OCTAVES: f64 = 2.0;
/// How far everything else moves at a full Amount: across the whole of its range.
const FULL_RANGE: f64 = 1.0;

/// What every note offers the matrix, whatever the instrument's parts: its velocity, its accent, its glide and a random
/// value to read.
pub(crate) const NOTE_OFFERS: MatrixOffers = MatrixOffers {
    sources: &[
        SourceOffer::new(spec::VELOCITY, text::MSG_VELOCITY, Source::Velocity),
        SourceOffer::new(spec::ACCENT, text::MSG_ACCENT, Source::Accent),
        SourceOffer::new(spec::GLIDE, text::MSG_GLIDE, Source::Glide),
        SourceOffer::new(spec::RANDOM, text::MSG_RANDOM, Source::Random),
    ],
    destinations: &[],
};

/// A source of the whole instrument rather than of a note, which the modulators read themselves: an LFO by its place,
/// one of a Snail's outputs by its slot's place and the output's, or a MIDI CC by its number.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BankSource {
    Lfo(usize),
    Snail(usize, usize),
    Control(u8),
}

/// A bank source by its name, or None for a source of a note, such as an envelope.
fn bank_source(name: &str) -> Option<BankSource> {
    if let Some(number) = control_named(name) {
        return Some(BankSource::Control(number));
    }
    match source_named(name)? {
        Source::Lfo(place) => Some(BankSource::Lfo(place)),
        Source::Snail(slot, output) => Some(BankSource::Snail(slot, output)),
        _ => None,
    }
}

/// What a Mod Matrix route reads of the whole instrument's sources, what scales it or None, and how far it moves its
/// destination at its source's full value.
#[derive(Clone, Copy)]
pub struct BankRoute {
    pub(crate) source: BankSource,
    pub(crate) via: Option<BankSource>,
    pub(crate) reach: f64,
    pub(crate) offset: f64,
}

impl BankRoute {
    /// The Snail outputs it reads, by slot and place.
    pub fn snail_outputs_read(&self) -> Vec<(usize, usize)> {
        let mut outputs = Vec::new();
        for source in [Some(self.source), self.via].into_iter().flatten() {
            if let BankSource::Snail(slot, output) = source {
                outputs.push((slot, output));
            }
        }
        outputs
    }
}

/// A Mod Matrix route that moves a Snail's weighting: the Snail and the circuit it weights.
#[derive(Clone, Copy)]
pub struct WeightRoute {
    pub(crate) route: BankRoute,
    pub(crate) slot: usize,
    pub(crate) circuit: usize,
}

/// A Mod Matrix route that moves a knob of an effect block's effect.
#[derive(Clone, Copy)]
pub struct KnobRoute {
    pub(crate) route: BankRoute,
    pub(crate) block: usize,
    pub(crate) knob: Knob,
}

impl KnobRoute {
    /// The bank's route the knob moves.
    pub fn route(&self) -> &BankRoute {
        &self.route
    }

    /// The effect block whose knob it is.
    pub fn block(&self) -> usize {
        self.block
    }

    /// The knob it moves.
    pub fn knob(&self) -> Knob {
        self.knob
    }
}

/// Each route of a matrix's slots, as its object reads it.
fn routes_of(slots: &[Data]) -> Vec<MatrixRoute> {
    slots.iter().map(MatrixRoute::from_data).collect()
}

/// Whether a route reads only the whole instrument's sources, as its source and its via, so that the bank moves its
/// destination itself rather than through a note.
fn reads_only_bank_sources(route: &MatrixRoute) -> bool {
    let via = &route.get(&VIA);
    bank_source(&route.get(&SOURCE)).is_some() && (via == spec::NONE || bank_source(via).is_some())
}

/// A route of the bank's, if it reads only the whole instrument's sources.
fn bank_route(route: &MatrixRoute) -> Option<BankRoute> {
    let amount = share(route.get(&AMOUNT));
    if amount == 0.0 || !reads_only_bank_sources(route) {
        return None;
    }
    let unipolar =
        route.get(&POLARITY) == Polarity::Unipolar && control_named(&route.get(&SOURCE)).is_none();
    let (reach, offset) = if unipolar {
        (amount / UNIPOLAR_HALVING, amount / UNIPOLAR_HALVING)
    } else {
        (amount, 0.0)
    };
    Some(BankRoute {
        source: bank_source(&route.get(&SOURCE))?,
        via: bank_source(&route.get(&VIA)),
        reach,
        offset,
    })
}

/// The matrix's routes that move a Snail's weighting from the whole instrument's sources; one reading a note's source
/// moves it through the newest note instead (ModMatrix, Destination::Weight).
pub fn weight_routes(slots: &[Data]) -> Vec<WeightRoute> {
    let mut routes = Vec::new();
    for route in routes_of(slots) {
        let (Some(Destination::Weight(slot, circuit)), Some(route)) =
            (destination_named(route.get(&DESTINATION)), bank_route(&route))
        else {
            continue;
        };
        routes.push(WeightRoute { route, slot, circuit });
    }
    routes
}

/// The matrix's routes that move a knob of an effect block's effect from the whole instrument's sources; one reading a
/// note's source moves it through the newest note instead (ModMatrix, Destination::Knob).
pub fn knob_routes(slots: &[Data]) -> Vec<KnobRoute> {
    let mut routes = Vec::new();
    for route in routes_of(slots) {
        let (Some(Destination::Knob(block, knob)), Some(route)) =
            (destination_named(route.get(&DESTINATION)), bank_route(&route))
        else {
            continue;
        };
        routes.push(KnobRoute { route, block, knob });
    }
    routes
}

/// A Mod Matrix route that moves an LFO's rate: the LFO it reads, an LFO scaling it or None, the LFO it moves, and how
/// many octaves it moves at its source's full value. Only an LFO moves a rate, since the LFOs are the instrument's, not a
/// note's.
#[derive(Clone, Copy)]
pub struct RateRoute {
    pub(crate) source: usize,
    pub(crate) via: Option<usize>,
    pub(crate) target: usize,
    pub(crate) reach: f64,
    pub(crate) offset: f64,
}

/// The matrix's routes that move an LFO's rate, from its slots; a route whose source or via is not an LFO moves none.
pub fn rate_routes(slots: &[Data]) -> Vec<RateRoute> {
    let lfo_place = |name: &str| match source_named(name) {
        Some(Source::Lfo(place)) => Some(place),
        _ => None,
    };
    let mut routes = Vec::new();
    for route in routes_of(slots) {
        let amount = share(route.get(&AMOUNT));
        let Some(Destination::Rate(target)) = destination_named(route.get(&DESTINATION)) else {
            continue;
        };
        let Some(source) = lfo_place(&route.get(&SOURCE)) else {
            continue;
        };
        let via = match route.get(&VIA).as_str() {
            spec::NONE => None,
            name => match lfo_place(name) {
                Some(place) => Some(place),
                None => continue,
            },
        };
        if amount == 0.0 {
            continue;
        }
        // A Unipolar route moves the rate from its own to the amount's octaves, never below, as a matrix route does.
        let reach = amount * Destination::Rate(target).reach();
        let unipolar = route.get(&POLARITY) == Polarity::Unipolar;
        let (reach, offset) = if unipolar {
            (reach / UNIPOLAR_HALVING, reach / UNIPOLAR_HALVING)
        } else {
            (reach, 0.0)
        };
        routes.push(RateRoute { source, via, target, reach, offset });
    }
    routes
}

/// The most CCs the matrix reads, one a slot at most.
pub(crate) const MOST_CONTROLS: usize = 8;

/// The CC number a source names, such as 74 for `cc74`, or None for any other source.
fn control_named(name: &str) -> Option<u8> {
    let number = Rational::parse_whole::<u8>(name.strip_prefix(spec::CC)?).ok();
    number.filter(|number| *number <= HIGHEST_CONTROL)
}

/// The CC numbers the matrix's routes read, as a source or a via, each once.
pub fn controls_read(slots: &[Data]) -> Vec<u8> {
    let mut numbers: Vec<u8> = Vec::new();
    for route in routes_of(slots) {
        for name in [route.get(&SOURCE), route.get(&VIA)] {
            match control_named(&name) {
                Some(number) if !numbers.contains(&number) => numbers.push(number),
                _ => {}
            }
        }
    }
    numbers
}

/// The source that reads a CC of a number, such as `cc74` for 74.
fn control_word(number: i64) -> String {
    format!("{}{number}", spec::CC)
}
/// One route of the matrix: its source, its via or None, its destination and how far it moves.
#[derive(Clone, Copy)]
pub struct Route {
    pub(crate) source: Source,
    pub(crate) via: Option<Source>,
    pub(crate) destination: Destination,
    pub(crate) reach: f64,
    /// What a Unipolar route adds to its source times its reach, moving a source of -1 to 1 into 0 to 1; 0 for a
    /// Bipolar route or a source that is 0 to 1 already.
    pub(crate) offset: f64,
}

/// What the matrix's sources hold at one sample.
#[derive(Clone, Copy, Default)]
pub struct SourceValues {
    pub envelopes: [f64; ENVELOPE_COUNT],
    pub lfos: [f64; LFO_COUNT],
    /// Each Snail's outputs, by its slot, those the matrix reads.
    pub snails: [[f64; OUTPUT_COUNT]; LFO_COUNT],
    pub velocity: f64,
    /// How far the note's accent and its glide are on, from 0 to 1.
    pub accent: f64,
    pub glide: f64,
    pub random: f64,
    /// The voice's oscillator a sample before, from -1 to 1.
    pub oscillator: f64,
    /// Each oscillator a sample before, of a type that plays them one by one.
    pub oscs: [f64; OWN_OSCILLATORS],
    /// The value of each CC the matrix reads, from 0 to 1, in the order of the matrix's list of them.
    pub controls: [f64; MOST_CONTROLS],
}

impl SourceValues {
    #[inline]
    pub(crate) fn read(&self, source: Source) -> f64 {
        match source {
            Source::Envelope(place) => self.envelopes[place],
            Source::Lfo(place) => self.lfos[place],
            Source::Snail(slot, output) => self.snails[slot][output],
            Source::Velocity => self.velocity,
            Source::Accent => self.accent,
            Source::Glide => self.glide,
            Source::Random => self.random,
            Source::Oscillator => self.oscillator,
            Source::Osc(place) => self.oscs[place],
            Source::Control(place) => self.controls[place],
        }
    }
}

/// What the matrix moves at one sample, each destination's sum.
#[derive(Clone, Copy, Default)]
pub struct DestinationSums {
    pub pitch: f64,
    pub pulse_width: f64,
    pub detune: f64,
    pub fine: f64,
    pub interval: f64,
    /// What one oscillator alone is moved by, of a type that plays them one by one: its pitch in semitones, its
    /// Detune and Fine in cents, and its pulse width.
    pub osc_pitch: [f64; OWN_OSCILLATORS],
    pub osc_cents: [f64; OWN_OSCILLATORS],
    pub osc_width: [f64; OWN_OSCILLATORS],
    /// What each of Asheville's oscillators' Mix is moved by, and Basic's oscillator's Level, each a share of full.
    pub osc_mix: [f64; OWN_OSCILLATORS],
    pub level: f64,
    pub of_type: [f64; type_move::COUNT],
    /// What each Snail's weightings are moved by, Slow's and Slower's.
    pub weights: [[f64; WEIGHTED_COUNT]; LFO_COUNT],
    pub knobs: KnobModulation,
    pub cutoff: f64,
    pub resonance: f64,
    pub amp: f64,
}

/// What a route reads: a source of each note, or one of the whole instrument.
#[derive(Clone, Copy)]
pub(crate) enum RouteSource {
    Note(Source),
    Bank(BankSource),
}

/// What the route in a slot reads, whatever it moves: its source, its via, and whether a source of -1 to 1 is read from
/// 0 to 1, as a Unipolar route's is.
#[derive(Clone, Copy)]
pub(crate) struct SlotReading {
    pub(crate) source: RouteSource,
    pub(crate) via: Option<RouteSource>,
    pub(crate) is_lifted: bool,
}

impl SlotReading {
    /// What a route reads by what the sound's parts offer; none for one that is not complete or has no Amount.
    fn of(route: &MatrixRoute, offers: &OfferTable) -> Option<SlotReading> {
        let source_of = |name: &str| match bank_source(name) {
            Some(source) => Some(RouteSource::Bank(source)),
            None => offers.source(name).map(RouteSource::Note),
        };
        if share(route.get(&AMOUNT)) == 0.0 || destination_named(route.get(&DESTINATION)).is_none()
        {
            return None;
        }
        let source = source_of(&route.get(&SOURCE))?;
        let is_bipolar = match source {
            RouteSource::Note(source) => source.is_bipolar(),
            RouteSource::Bank(source) => !matches!(source, BankSource::Control(_)),
        };
        let is_lifted = is_bipolar && route.get(&POLARITY) == Polarity::Unipolar;
        Some(SlotReading { source, via: source_of(&route.get(&VIA)), is_lifted })
    }
}

/// The matrix's routes, and the CC numbers its routes read, each once, in the order Source::Control counts them; and
/// what the route in each slot reads.
pub struct ModMatrix {
    pub routes: Vec<Route>,
    pub controls: Vec<u8>,
    pub(crate) slots: [Option<SlotReading>; MATRIX_SLOTS as usize],
}

impl ModMatrix {
    /// The routes of a matrix's slots, each reading and moving what the sound's parts offer under its words.
    pub(crate) fn compiled(slots: &[Data], offers: &OfferTable) -> ModMatrix {
        let mut routes = Vec::new();
        let mut controls: Vec<u8> = Vec::new();
        // A CC source takes the place of its number among the CCs read, added the first time a route reads it.
        let mut named = |name: &str| -> Option<Source> {
            let Some(number) = control_named(name) else {
                return offers.source(name);
            };
            let place = match controls.iter().position(|each| *each == number) {
                Some(place) => place,
                None if controls.len() < MOST_CONTROLS => {
                    controls.push(number);
                    controls.len() - 1
                }
                None => return None,
            };
            Some(Source::Control(place))
        };
        for route in routes_of(slots) {
            let amount = share(route.get(&AMOUNT));
            if amount == 0.0 {
                continue;
            }
            let Some(source) = named(&route.get(&SOURCE)) else {
                continue;
            };
            let Some(destination) = offers.destination(route.get(&DESTINATION)) else {
                continue;
            };
            // A Snail's weighting or an effect's knob read from a note's source is moved by the newest note; from the
            // instrument's own sources, by the bank (weight_routes, knob_routes); an LFO's rate only by the bank.
            let by_a_note = !reads_only_bank_sources(&route);
            let by_the_bank = match destination {
                Destination::Weight(..) | Destination::Knob(..) => !by_a_note,
                Destination::Rate(_) => true,
                _ => false,
            };
            if by_the_bank {
                continue;
            }
            let via = named(&route.get(&VIA));
            // A Unipolar route moves its destination from 0 to the amount: a source of -1 to 1 is halved and lifted.
            let unipolar = route.get(&POLARITY) == Polarity::Unipolar && source.is_bipolar();
            let reach = amount * destination.reach();
            let (reach, offset) = if unipolar {
                (reach / UNIPOLAR_HALVING, reach / UNIPOLAR_HALVING)
            } else {
                (reach, 0.0)
            };
            routes.push(Route { source, via, destination, reach, offset });
        }
        let routes_by_slot = routes_of(slots);
        let slots = std::array::from_fn(|slot| SlotReading::of(routes_by_slot.get(slot)?, offers));
        ModMatrix { routes, controls, slots }
    }

    /// Whether any route moves a Snail's weighting through a note.
    pub fn moves_weights(&self) -> bool {
        self.routes.iter().any(|route| matches!(route.destination, Destination::Weight(..)))
    }

    /// Whether any route moves an effect's knob through a note.
    pub fn moves_knobs(&self) -> bool {
        self.routes.iter().any(|route| matches!(route.destination, Destination::Knob(..)))
    }

    /// Whether any route reads a source, so that a voice works out only what is read.
    pub fn uses(&self, source: Source) -> bool {
        self.routes.iter().any(|route| route.source == source || route.via == Some(source))
    }

    /// Every Snail output a route reads, by its slot and its place, each once, so that a voice copies only those.
    pub fn snail_outputs_read(&self) -> Vec<(usize, usize)> {
        let mut read = Vec::new();
        let sources =
            self.routes.iter().flat_map(|route| [Some(route.source), route.via]).flatten();
        for source in sources {
            if let Source::Snail(slot, output) = source {
                if !read.contains(&(slot, output)) {
                    read.push((slot, output));
                }
            }
        }
        read
    }

    #[inline]
    pub fn moved(&self, sources: &SourceValues) -> DestinationSums {
        let mut moved = DestinationSums::default();
        for route in &self.routes {
            let mut value = sources.read(route.source) * route.reach + route.offset;
            if let Some(via) = route.via {
                value *= sources.read(via);
            }
            match route.destination {
                Destination::Pitch => moved.pitch += value,
                Destination::PulseWidth => moved.pulse_width += value,
                Destination::Detune => moved.detune += value,
                Destination::Fine => moved.fine += value,
                Destination::Interval => moved.interval += value,
                Destination::Weight(slot, circuit) => moved.weights[slot][circuit] += value,
                Destination::Knob(block, knob) => moved.knobs[block][knob.index()] += value,
                Destination::OscPitch(place) => moved.osc_pitch[place] += value,
                Destination::OscWidth(place) => moved.osc_width[place] += value,
                Destination::OscMix(place) => moved.osc_mix[place] += value,
                Destination::Level => moved.level += value,
                Destination::OscDetune(place) | Destination::OscFine(place) => {
                    moved.osc_cents[place] += value;
                }
                Destination::OfType(index) => moved.of_type[index] += value,
                Destination::Cutoff => moved.cutoff += value,
                Destination::Resonance => moved.resonance += value,
                Destination::Amp => moved.amp += value,
                // An LFO's rate is the bank's to move (rate_routes); no route of a note holds one.
                Destination::Rate(_) => {}
            }
        }
        moved
    }
}
