// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The LFOs: an instrument has four, each a shape, a rate in hertz, whether a note starts its cycle again and whether each
//! scene does; their values over a chunk are worked out once before the voices read them. An LFO+ may also fade in after
//! each note, which each voice applies by its own age, and may follow the song's tempo, its cycle a division of the beat.
//! A Mod Matrix slot may move an LFO's rate by an LFO, another or itself: those routes are the bank's, read a sample at a
//! time as the LFOs advance. A slot may hold a Snail in place of an LFO (`snail`), its nine outputs worked out over the
//! chunk as the LFOs' are, its weightings moved by the bank's own sources. The instrument's MIDI CCs, which the bank's
//! routes read too, glide a sample at a time beside them (`controls`).

pub(crate) mod constants;
pub mod controls;
pub(crate) mod lfo;
pub(crate) mod pictures;
pub mod snail;
#[cfg(test)]
mod tests;
pub mod text;

use std::f64::consts::PI;
use std::ops::Range;
use std::sync::OnceLock;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, ObjectLayout, ObjectSetting};
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::setting::Setting;
use llamatron_math::Rational;
use llamatron_strings::{marks, shown};

use self::controls::ControlBank;
use self::lfo::LfoModulator;
use self::snail::{Snail, SnailModulator, OUTPUT_COUNT, WEIGHTED_COUNT};
use crate::constants::{spec, tabs};
use crate::dsp::blep::{blep, naive_triangle, sine, JUMP};
use crate::dsp::smoother::{Smoother, GLIDE_SECONDS};
use crate::dsp::{Random, FIRST_TEMPO, MOST_FRAMES, SECONDS_A_MINUTE, UNSEEDED};
use crate::pictures::PicturePlan;
use crate::registry::{self, Registered, RegisteredChoice};
use crate::synth::matrix::{
    BankRoute, BankSource, ModMatrix, RateRoute, RouteSource, SlotReading, SourceValues,
    WeightRoute, MATRIX_SLOTS,
};
use crate::synth::sound::{is_left_out, PartType};
use crate::synth::text as synth_text;
use crate::Part;

/// Smoothstep's coefficients, 3x² - 2x³; and half a cycle, where the square falls.
const SMOOTHSTEP_THREE: f64 = 3.0;
const SMOOTHSTEP_TWO: f64 = 2.0;
const HALF_CYCLE: f64 = 0.5;

pub const LFO_COUNT: usize = 4;
const HELD_VALUES: usize = 4096;
/// The most of a cycle a Key LFO moves a sample: just under half, the highest frequency a sample rate can hold.
const MOST_KEY_STEP: f64 = 0.45;
const HELD_SEED: u64 = 224;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LfoShape {
    Sine,
    Triangle,
    SawUp,
    SawDown,
    Square,
    SampleAndHold,
    /// A random value each cycle, glided to along a cosine rather than stepped.
    SmoothRandom,
}

/// When an LFO's cycle starts again while playback goes on: at each note, at each scene, or never, its cycle starting
/// only as playback starts from silence.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum LfoRestart {
    EachNote,
    EachScene,
    Never,
}

struct Lfo {
    shape: LfoShape,
    step: f64,
    /// The multiple of the note's frequency it runs at where it follows the key, as an FM modulator does.
    ratio: Option<f64>,
    restart: LfoRestart,
    cycles: f64,
    /// How long its depth takes to rise after a note starts, in seconds; 0 for no fade.
    fade: f64,
    /// Where it follows the song's tempo, how many quarter notes a cycle lasts.
    quarters: Option<f64>,
}

/// A shape and how many of its cycles its picture shows.
#[derive(Clone, Copy, Debug)]
pub struct DrawnShape {
    pub(crate) shape: LfoShape,
    pub(crate) drawn_cycles: f64,
}

/// How many cycles are drawn of a shape that is the same in each.
const REPEATED_CYCLES: f64 = 2.0;
/// How many cycles are drawn of a random shape: enough values that they spread over the whole range.
const RANDOM_CYCLES: f64 = 16.0;

const fn repeated(shape: LfoShape) -> DrawnShape {
    DrawnShape { shape, drawn_cycles: REPEATED_CYCLES }
}

const fn random(shape: LfoShape) -> DrawnShape {
    DrawnShape { shape, drawn_cycles: RANDOM_CYCLES }
}

const fn choice(
    name: &'static str,
    shown: &'static str,
    value: DrawnShape,
) -> RegisteredChoice<DrawnShape> {
    RegisteredChoice { name, shown, value }
}

/// Every LFO shape a spec may name, its name, and what it is, in the order its picker offers them.
pub static SHAPES: &[RegisteredChoice<DrawnShape>] = &[
    choice(spec::SINE, text::MSG_SINE, repeated(LfoShape::Sine)),
    choice(spec::TRIANGLE, text::MSG_TRIANGLE, repeated(LfoShape::Triangle)),
    choice(spec::SAW_UP, text::MSG_SAW_UP, repeated(LfoShape::SawUp)),
    choice(spec::SAW_DOWN, text::MSG_SAW_DOWN, repeated(LfoShape::SawDown)),
    choice(spec::SQUARE, text::MSG_SQUARE, repeated(LfoShape::Square)),
    choice(spec::SAMPLE_AND_HOLD, text::MSG_SAMPLE_AND_HOLD, random(LfoShape::SampleAndHold)),
    choice(spec::SMOOTH_RANDOM, text::MSG_SMOOTH_RANDOM, random(LfoShape::SmoothRandom)),
];

/// Every LFO shape's word and name, as its Shape's picker offers them, worked out once.
pub(crate) fn shape_names() -> &'static [(&'static str, &'static str)] {
    static NAMES: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();
    NAMES.get_or_init(|| registry::offered(SHAPES))
}

/// Every division of the beat a Tempo LFO's cycle may last, in whole notes, longest first: the whole bars, then the
/// parts of a bar their table names, worked out once.
pub(crate) fn divisions() -> &'static [Rational] {
    static DIVISIONS: OnceLock<Vec<Rational>> = OnceLock::new();
    DIVISIONS.get_or_init(|| {
        let parts = text::MSG_DIVISION_NAMES.iter().map(|(division, _)| *division);
        constants::BAR_DIVISIONS.into_iter().chain(parts).collect()
    })
}

/// A division of the beat as its picker shows it: a part of a bar by the name its table gives, else its count of bars.
pub(crate) fn division_shown(division: Rational) -> String {
    let named = text::MSG_DIVISION_NAMES.iter().find(|(part, _)| *part == division);
    named.map_or_else(|| shown::bars(division), |(_, name)| (*name).to_string())
}

/// An instrument's four LFOs, None for one that is off, and what each gave the chunk now playing.
pub struct LfoBank {
    lfos: Vec<Option<Lfo>>,
    /// The Snails, in the slots that hold one, each with its seed by its slot, and the outputs it gave each sample of
    /// the chunk now playing.
    snails: Vec<Option<Snail>>,
    pub snail_now: Vec<Vec<[f64; OUTPUT_COUNT]>>,
    /// The Mod Matrix's routes that move a Snail's weighting, and what each Snail gave the sample before, which those
    /// routes read.
    weight_routes: Vec<WeightRoute>,
    snail_last: [[f64; OUTPUT_COUNT]; LFO_COUNT],
    /// What the newest note's routes move each Snail's weightings by, gliding a sample at a time to what its last chunk
    /// left, so that a note's move, worked out once a chunk, never steps a weighting.
    noted_glides: [[Smoother; WEIGHTED_COUNT]; LFO_COUNT],
    held: Vec<f64>,
    pub now: Vec<Vec<f64>>,
    /// The Mod Matrix's routes that move an LFO's rate by other LFOs, or by itself, and what each LFO gave the sample
    /// before, which those routes read.
    rate_routes: Vec<RateRoute>,
    last: [f64; LFO_COUNT],
    /// How far each LFO moved on at each sample of the chunk now playing, where a route moves its rate.
    moved_steps: Vec<Vec<f64>>,
    /// The sample rate, from which a tempo LFO's step is worked out whenever the tempo changes.
    rate: f64,
    /// How many players play the instrument now, and whether all have stopped, so that its LFOs stand still, costing
    /// nothing, until playback starts again.
    players: u32,
    stopped: bool,
}

/// A slot's switch, which every type has, standing last under the settings it turns on; each slot starts on.
pub(crate) static ON: Setting<FlagKind> = Setting::new(spec::ON, text::MSG_ON, FlagKind)
    .defaulting_to(true)
    .short(synth_text::MSG_SHORT_ON);

/// The type of a Modulators slot with no modulator, which moves nothing.
pub(crate) const OFF: &str = spec::NONE;

/// Which type a Modulators slot has, each but none building its type's object.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ModulatorType {
    Off,
    Lfo,
    Snail,
}

impl ModulatorType {
    /// Whether a slot of this type, by its data, is on; never for one with no modulator.
    fn is_on(self, slot: &Data) -> bool {
        match self {
            ModulatorType::Off => false,
            ModulatorType::Lfo => switched_on::<LfoModulator>(slot),
            ModulatorType::Snail => switched_on::<SnailModulator>(slot),
        }
    }
}

/// Whether a slot's object, read from its data, has its On switch on.
fn switched_on<O: HasLayout>(slot: &Data) -> bool {
    O::from_data(slot).get(&ON)
}

/// One type a Modulators slot may have, or none: its name, its description, which type it is, its editor, and how it is
/// drawn; none has no description and no editor.
pub struct ModulatorEntry {
    pub name: &'static str,
    pub part: Option<&'static Part>,
    pub(crate) kind: ModulatorType,
    pub(crate) editor: Option<SavedObjectAccess>,
    pub(crate) pictures: PicturePlan,
}

impl Registered for ModulatorEntry {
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

/// Every type a Modulators slot may have, the one list of them, none first.
pub static REGISTRY: &[ModulatorEntry] = &[
    ModulatorEntry {
        name: OFF,
        part: None,
        kind: ModulatorType::Off,
        editor: None,
        pictures: PicturePlan::Nothing(text::MSG_NO_MODULATOR_DRAWN),
    },
    ModulatorEntry {
        name: lfo::LFO.name,
        part: Some(&lfo::LFO),
        kind: ModulatorType::Lfo,
        editor: Some(SavedObjectAccess::of::<LfoModulator>()),
        pictures: lfo::PICTURES,
    },
    ModulatorEntry {
        name: snail::SNAIL.name,
        part: Some(&snail::SNAIL),
        kind: ModulatorType::Snail,
        editor: Some(SavedObjectAccess::of::<SnailModulator>()),
        pictures: snail::PICTURES,
    },
];

/// Every type a Modulators slot offers, each its name and its name on the picker.
pub fn offered() -> Vec<(&'static str, &'static str)> {
    registry::offered(REGISTRY)
}

/// The type of a Modulators slot that has settings, an LFO where its data names none.
static MODULATOR_TYPE: PartType = PartType::playing(spec::LFO);

/// The type of a Modulators slot by its data: none for an empty slot, an LFO for settings with no type.
pub(crate) fn slot_type(slot: &Data) -> String {
    if is_left_out(slot) {
        return OFF.to_string();
    }
    MODULATOR_TYPE.value_in(slot)
}

/// Whether a slot is on, by its data: its type's On switch, as set or as it starts; never for an empty slot or a type
/// that is not registered.
pub(crate) fn is_on(slot: &Data) -> bool {
    registry::entry(REGISTRY, &slot_type(slot)).is_some_and(|entry| entry.kind.is_on(slot))
}

/// The page shows the settings under the type in the slot's column of the Modulators tab.
pub(crate) fn slot_layout<O: HasLayout>(entries: Vec<ObjectSetting<O>>) -> ObjectLayout<O> {
    let settings: Vec<_> = entries.iter().map(ObjectSetting::id).collect();
    ObjectLayout::column(tabs::MODULATORS, entries).switched_by(&ON, &settings)
}

/// The number from 1 of the Modulators slot a Mod Matrix name reads, such as 1 for `lfo1` or `lfo1_slow_x`, where it
/// reads one.
pub(crate) fn slot_read(name: &str) -> Option<usize> {
    let rest = name.strip_prefix(spec::LFO)?;
    let number = rest.split(spec::KEY_JOINER).next()?;
    Rational::parse_whole(number).ok()
}

/// Where a slot's Snail leaves its outputs for a chunk, empty with no Snail.
fn snail_outputs(snail: &Option<Snail>) -> Vec<[f64; OUTPUT_COUNT]> {
    match snail {
        Some(_) => vec![[0.0; OUTPUT_COUNT]; MOST_FRAMES],
        None => Vec::new(),
    }
}

/// An LFO's settings as its sound reads them, from its object (`lfo/settings.rs`): its Shape; its cycle as quarter
/// notes where it is synced, else its hertz free; the multiple of the note's frequency it runs at where it follows the
/// key; how long it fades in, in seconds; and when its cycle starts again.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CompiledLfo {
    pub(crate) shape: LfoShape,
    pub(crate) quarters: Option<f64>,
    pub(crate) hertz: f64,
    pub(crate) ratio: Option<f64>,
    pub(crate) fade: f64,
    pub(crate) restart: LfoRestart,
}

impl Lfo {
    /// An LFO from its settings as its sound reads them, at a sample rate: synced, its cycle a division of the beat
    /// timed by the song's tempo.
    fn of(settings: CompiledLfo, rate: f64) -> Lfo {
        let step = match settings.quarters {
            Some(quarters) => tempo_step(FIRST_TEMPO, quarters, rate),
            None => settings.hertz / rate,
        };
        Lfo {
            shape: settings.shape,
            step,
            fade: settings.fade.max(0.0),
            quarters: settings.quarters,
            ratio: settings.ratio,
            restart: settings.restart,
            cycles: 0.0,
        }
    }
}

/// A slot's LFO, if its spec names one.
fn lfo_of(spec: &Data, rate: f64) -> Option<Lfo> {
    (slot_type(spec) == spec::LFO).then(|| Lfo::of(LfoModulator::from_data(spec).compiled(), rate))
}

/// The sample-and-hold's values, from -1 to 1, drawn from an instrument's number.
fn draw_held(held: &mut [f64], instrument: u64) {
    let mut random = Random::new(HELD_SEED.wrapping_add(instrument));
    for value in held {
        *value = random.between(-1.0, 1.0);
    }
}

/// The seed of a slot's Snail, from its instrument's number and its slot's place, so that two Snails differ.
fn snail_seed(instrument: u64, place: usize) -> u64 {
    instrument.wrapping_mul(LFO_COUNT as u64).wrapping_add(place as u64)
}

/// A slot's Snail where its spec names one, seeded by an instrument's number.
fn snail_of(spec: &Data, instrument: u64, place: usize) -> Option<Snail> {
    if slot_type(spec) != spec::SNAIL {
        return None;
    }
    let settings = SnailModulator::from_data(spec).compiled();
    Some(Snail::seeded(snail_seed(instrument, place), settings.weightings, settings.trips))
}

impl LfoBank {
    /// The bank a spec's list of slots describes, at a sample rate.
    pub fn compiled(specs: &[Data], rate: f64) -> LfoBank {
        let mut held = vec![0.0; HELD_VALUES];
        draw_held(&mut held, UNSEEDED);
        let lfos = (0..LFO_COUNT).map(|place| lfo_of(specs.get(place)?, rate)).collect();
        let no_spec = Data::Null;
        let snails: Vec<Option<Snail>> = (0..LFO_COUNT)
            .map(|place| snail_of(specs.get(place).unwrap_or(&no_spec), 0, place))
            .collect();
        let snail_now = snails.iter().map(snail_outputs).collect();
        LfoBank {
            lfos,
            snails,
            snail_now,
            weight_routes: Vec::new(),
            snail_last: [[0.0; OUTPUT_COUNT]; LFO_COUNT],
            noted_glides: [[Smoother::at(0.0, GLIDE_SECONDS, rate); WEIGHTED_COUNT]; LFO_COUNT],
            held,
            now: (0..LFO_COUNT).map(|_| vec![0.0; MOST_FRAMES]).collect(),
            rate_routes: Vec::new(),
            last: [0.0; LFO_COUNT],
            moved_steps: vec![Vec::new(); LFO_COUNT],
            rate,
            players: 0,
            stopped: false,
        }
    }

    /// Playback of the instrument started: from silence, every LFO that nothing else restarts starts its cycle from zero;
    /// while something already plays it, nothing restarts. A Snail never starts again: it goes on from where it stood.
    pub fn play_started(&mut self) {
        if self.players == 0 {
            for lfo in self.lfos.iter_mut().flatten() {
                if lfo.restart == LfoRestart::Never {
                    lfo.cycles = 0.0;
                }
            }
        }
        self.players += 1;
        self.stopped = false;
    }

    /// A playback of the instrument stopped; once none plays it, its LFOs stand still.
    pub fn play_stopped(&mut self) {
        self.players = self.players.saturating_sub(1);
        if self.players == 0 {
            self.stopped = true;
        }
    }

    /// The song's tempo now, in quarter notes a minute, which every LFO following it takes its step from.
    pub fn set_tempo(&mut self, tempo: f64) {
        let rate = self.rate;
        for lfo in self.lfos.iter_mut().flatten() {
            if let Some(quarters) = lfo.quarters {
                lfo.step = tempo_step(tempo, quarters, rate);
            }
        }
    }

    /// How long each LFO's depth takes to rise after a note starts, in seconds, 0 for those that do not fade in.
    pub fn fades(&self) -> [f64; LFO_COUNT] {
        std::array::from_fn(|place| {
            self.lfos.get(place).and_then(Option::as_ref).map_or(0.0, |lfo| lfo.fade)
        })
    }

    /// Whether any LFO is on and moving: none stands still while playback is stopped.
    pub fn is_on(&self) -> bool {
        !self.stopped
            && (self.lfos.iter().any(Option::is_some) || self.snails.iter().any(Option::is_some))
    }

    /// Go on from the bank an edit replaces: each slot holding an LFO where it held one goes on from its phase, each
    /// holding a Snail where it held one from its path, and the bank from what each gave last and whether playback
    /// moves it, so that an edit never starts the modulation again.
    pub fn carry(&mut self, from: &LfoBank) {
        for (lfo, old) in self.lfos.iter_mut().zip(&from.lfos) {
            if let (Some(lfo), Some(old)) = (lfo.as_mut(), old.as_ref()) {
                lfo.cycles = old.cycles;
            }
        }
        for (snail, old) in self.snails.iter_mut().zip(&from.snails) {
            if let (Some(snail), Some(old)) = (snail.as_mut(), old.as_ref()) {
                snail.carry(old);
            }
        }
        self.last = from.last;
        self.snail_last = from.snail_last;
        self.noted_glides = from.noted_glides;
        self.players = from.players;
        self.stopped = from.stopped;
    }

    /// Seed every Snail and the sample-and-hold's values by its instrument's number, so that two instruments' Snails
    /// wander differently and their random steps differ; the values are drawn again in place, nothing made.
    pub fn seed(&mut self, instrument: u64) {
        draw_held(&mut self.held, instrument);
        for (place, snail) in self.snails.iter_mut().enumerate() {
            if let Some(snail) = snail.as_mut() {
                *snail = snail.reseeded(snail_seed(instrument, place));
            }
        }
    }

    /// The bank with the Mod Matrix's routes that move its Snails' weightings.
    pub fn with_weight_routes(mut self, routes: Vec<WeightRoute>) -> LfoBank {
        self.weight_routes = routes;
        self
    }

    /// The bank with each Snail working out only the outputs something reads: those the voices' routes read, by slot
    /// and place, and those its own routes to the Snails' weightings read.
    pub fn hearing_only(mut self, voices_read: &[(usize, usize)]) -> LfoBank {
        let mut read: Vec<(usize, usize)> = voices_read.to_vec();
        for route in &self.weight_routes {
            read.extend(route.route.snail_outputs_read());
        }
        for (place, snail) in self.snails.iter_mut().enumerate() {
            if let Some(snail) = snail.as_mut() {
                let outputs: Vec<usize> = read
                    .iter()
                    .filter(|(slot, _)| *slot == place)
                    .map(|(_, output)| *output)
                    .collect();
                snail.hear_only(&outputs);
            }
        }
        self
    }

    /// What a route of the whole instrument's sources moves its destination by, as the chunk ahead begins.
    pub fn moved_by(&self, route: &BankRoute, controls: &ControlBank) -> f64 {
        let value = self.value_of(route.source, controls) * route.reach + route.offset;
        match route.via {
            Some(via) => value * self.value_of(via, controls),
            None => value,
        }
    }

    fn value_of(&self, source: BankSource, controls: &ControlBank) -> f64 {
        match source {
            BankSource::Lfo(place) => self.now[place][0],
            BankSource::Snail(slot, output) => self.snail_last[slot][output],
            BankSource::Control(number) => controls.at(number, 0),
        }
    }

    /// How far the route in each slot of a Mod Matrix moves its destination, as a share of what its Amount can, by what
    /// a note last read and by the whole instrument's sources.
    pub fn slot_shares(
        &self,
        matrix: &ModMatrix,
        note: &SourceValues,
        controls: &ControlBank,
    ) -> [f64; MATRIX_SLOTS as usize] {
        let value = |source: RouteSource| match source {
            RouteSource::Note(source) => note.read(source),
            RouteSource::Bank(BankSource::Lfo(place)) => note.lfos[place],
            RouteSource::Bank(source) => self.value_of(source, controls),
        };
        let share = |slot: SlotReading| {
            let read = value(slot.source);
            let lifted = if slot.is_lifted { f64::midpoint(read, 1.0) } else { read };
            (lifted * slot.via.map_or(1.0, value)).abs().min(1.0)
        };
        matrix.slots.map(|slot| slot.map_or(0.0, share))
    }

    /// The bank with the Mod Matrix's routes that move its LFOs' rates.
    pub fn with_rate_routes(mut self, routes: Vec<RateRoute>) -> LfoBank {
        if !routes.is_empty() {
            self.moved_steps = vec![vec![0.0; MOST_FRAMES]; LFO_COUNT];
        }
        self.rate_routes = routes;
        self
    }

    /// Work out what the LFOs and Snails give a part of the chunk, its places from where the last part ended, the
    /// Snails' weightings moved by the instrument's CCs, as they glide through the part, and by what the newest note's
    /// routes move them by: so that a tempo, a CC or a restart takes effect from its own sample on.
    pub fn advance(
        &mut self,
        part: Range<usize>,
        controls: &ControlBank,
        noted: &[[f64; WEIGHTED_COUNT]; LFO_COUNT],
    ) {
        let part = part.start.min(MOST_FRAMES)..part.end.min(MOST_FRAMES);
        if self.rate_routes.is_empty() {
            self.advance_lfos(part.clone());
        } else {
            self.advance_moving_rates(part.clone());
        }
        if self.snails.iter().any(Option::is_some) {
            self.advance_snails(part, controls, noted);
        }
    }

    /// Work out a part of the chunk of the LFOs whose rates nothing moves.
    fn advance_lfos(&mut self, part: Range<usize>) {
        for (lfo, values) in self.lfos.iter_mut().zip(self.now.iter_mut()) {
            // A Key LFO follows each note's own pitch, so each voice works out its own (voice_value).
            let Some(lfo) = lfo.as_mut().filter(|lfo| lfo.ratio.is_none()) else {
                continue;
            };
            for value in &mut values[part.clone()] {
                *value = shaped(lfo.shape, lfo.cycles, lfo.step, &self.held);
                lfo.cycles = (lfo.cycles + lfo.step) % HELD_VALUES as f64;
            }
        }
    }

    /// Work out a part of the chunk where LFOs move each other's rates: a sample at a time, every LFO together, each
    /// rate moved by octaves from what its sources gave the sample before, so that the order of the LFOs never matters.
    // Each sample is written into every LFO's own buffer at once, so the sample's index is the plain way to reach them.
    fn advance_moving_rates(&mut self, part: Range<usize>) {
        let LfoBank { lfos, held, now, rate_routes, last, moved_steps, .. } = self;
        for sample in part {
            let mut octaves = [0.0; LFO_COUNT];
            for route in rate_routes.iter() {
                let mut value = last[route.source] * route.reach + route.offset;
                if let Some(via) = route.via {
                    value *= last[via];
                }
                octaves[route.target] += value;
            }
            for (place, lfo) in lfos.iter_mut().enumerate() {
                // A Key LFO follows each note's own pitch, so each voice works out its own (voice_value).
                let Some(lfo) = lfo.as_mut().filter(|lfo| lfo.ratio.is_none()) else {
                    continue;
                };
                let step = lfo.step * octaves[place].exp2();
                let value = shaped(lfo.shape, lfo.cycles, step, held);
                now[place][sample] = value;
                moved_steps[place][sample] = step;
                last[place] = value;
                lfo.cycles = (lfo.cycles + step) % HELD_VALUES as f64;
            }
        }
    }

    /// Work out a part of the chunk of the Snails, a sample at a time, every Snail together: each weighting moved by
    /// what its routes read, an LFO's value at the sample or a Snail's output at the sample before, so that the order of
    /// the slots never matters, and by the newest note's move gliding there.
    fn advance_snails(
        &mut self,
        part: Range<usize>,
        controls: &ControlBank,
        noted: &[[f64; WEIGHTED_COUNT]; LFO_COUNT],
    ) {
        let seconds = 1.0 / self.rate;
        let LfoBank { snails, snail_now, weight_routes, snail_last, noted_glides, now, .. } = self;
        for (glides, moves) in noted_glides.iter_mut().zip(noted) {
            for (glide, by) in glides.iter_mut().zip(moves) {
                glide.set_target(*by);
            }
        }
        let read = |source: BankSource, sample: usize, last: &[[f64; OUTPUT_COUNT]; LFO_COUNT]| {
            match source {
                BankSource::Lfo(place) => now[place][sample],
                BankSource::Snail(slot, output) => last[slot][output],
                BankSource::Control(number) => controls.at(number, sample),
            }
        };
        for sample in part {
            let mut moved = [[0.0; WEIGHTED_COUNT]; LFO_COUNT];
            for (glides, now_moved) in noted_glides.iter_mut().zip(moved.iter_mut()) {
                for (glide, by) in glides.iter_mut().zip(now_moved.iter_mut()) {
                    *by = glide.next_value();
                }
            }
            for route in weight_routes.iter() {
                let WeightRoute { route, slot, circuit } = route;
                let mut value = read(route.source, sample, snail_last) * route.reach + route.offset;
                if let Some(via) = route.via {
                    value *= read(via, sample, snail_last);
                }
                moved[*slot][*circuit] += value;
            }
            for (place, snail) in snails.iter_mut().enumerate() {
                let Some(snail) = snail.as_mut() else {
                    continue;
                };
                snail.advance(seconds, moved[place], &mut snail_now[place][sample]);
            }
            for (place, outputs) in snail_now.iter().enumerate() {
                if let Some(outputs) = outputs.get(sample) {
                    snail_last[place] = *outputs;
                }
            }
        }
    }

    /// How far an LFO moves on a sample in a voice of its own, for a note of a frequency: one that follows the key, or one
    /// that each note restarts. None for one that every voice shares.
    pub fn voice_step(&self, place: usize, frequency: f64) -> Option<f64> {
        let lfo = self.lfos.get(place)?.as_ref()?;
        match lfo.ratio {
            Some(ratio) => Some((ratio * frequency / self.rate).min(MOST_KEY_STEP)),
            None => (lfo.restart == LfoRestart::EachNote).then_some(lfo.step),
        }
    }

    /// How far an LFO whose rate a route moves goes on at a sample of the chunk now playing.
    #[inline]
    pub fn moved_step(&self, place: usize, sample: usize) -> Option<f64> {
        let follows_key = self.lfos.get(place)?.as_ref()?.ratio.is_some();
        if follows_key {
            return None;
        }
        self.moved_steps[place].get(sample).copied()
    }

    /// Start again, in a voice, every LFO that each note restarts.
    pub fn restart_in(&self, cycles: &mut [f64; LFO_COUNT]) {
        for (lfo, place) in self.lfos.iter().zip(cycles.iter_mut()) {
            let restarts = lfo
                .as_ref()
                .is_some_and(|lfo| lfo.restart == LfoRestart::EachNote && lfo.ratio.is_none());
            if restarts {
                *place = 0.0;
            }
        }
    }

    /// The value of an LFO that a voice runs at its own phase, moved on by a step.
    pub fn voice_value(&self, place: usize, cycles: &mut f64, step: f64) -> f64 {
        let Some(Some(lfo)) = self.lfos.get(place) else {
            return 0.0;
        };
        let value = shaped(lfo.shape, *cycles, step, &self.held);
        *cycles = (*cycles + step) % HELD_VALUES as f64;
        value
    }

    /// Start again every LFO that retriggers, as a note begins.
    pub fn note_on(&mut self) {
        for lfo in self.lfos.iter_mut().flatten() {
            if lfo.restart == LfoRestart::EachNote {
                lfo.cycles = 0.0;
            }
        }
    }

    /// Start again every LFO that restarts each scene.
    pub fn scene_started(&mut self) {
        for lfo in self.lfos.iter_mut().flatten() {
            if lfo.restart == LfoRestart::EachScene {
                lfo.cycles = 0.0;
            }
        }
    }
}

/// The cycles a sample of an LFO lasting some quarter notes a cycle moves on at a tempo.
fn tempo_step(tempo: f64, quarters: f64, rate: f64) -> f64 {
    tempo.max(1.0) / SECONDS_A_MINUTE / quarters.max(f64::MIN_POSITIVE) / rate
}

/// How far an LFO fading in over some seconds has risen at an age into its note, from 0 to 1 along an S curve, so that
/// the depth eases in and settles without a corner.
#[inline]
pub fn faded_in(age: f64, fade: f64) -> f64 {
    if fade <= 0.0 || age >= fade {
        return 1.0;
    }
    let x = (age / fade).max(0.0);
    x * x * (SMOOTHSTEP_THREE - SMOOTHSTEP_TWO * x)
}

/// A shape's value at a place in its cycles, its steps of step cycles a sample. The saws' and the square's jumps are
/// smoothed by a two-sample polyBLEP, so that at audio rate they do not alias; at an LFO's slow rates the smoothing spans
/// a vanishing share of a cycle and changes nothing heard.
// The polyBLEP of voice/blep.rs, after stmlib's (Emilie Gillet, MIT).
#[inline]
fn shaped(shape: LfoShape, cycles: f64, step: f64, held: &[f64]) -> f64 {
    let place = cycles.fract();
    match shape {
        LfoShape::Sine => sine(place),
        LfoShape::Triangle => naive_triangle(place),
        LfoShape::SawUp => JUMP * place - 1.0 - blep(place, step),
        LfoShape::SawDown => 1.0 - JUMP * place + blep(place, step),
        LfoShape::Square => {
            let level = if place < HALF_CYCLE { 1.0 } else { -1.0 };
            level + blep(place, step) - blep((place + HALF_CYCLE).fract(), step)
        }
        LfoShape::SampleAndHold => held[cycles as usize % HELD_VALUES],
        LfoShape::SmoothRandom => {
            let from = held[cycles as usize % HELD_VALUES];
            let to = held[(cycles as usize + 1) % HELD_VALUES];
            from + (to - from) * (1.0 - (PI * place).cos()) / JUMP
        }
    }
}
