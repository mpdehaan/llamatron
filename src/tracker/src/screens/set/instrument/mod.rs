// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's page: its name, how loud it plays, its role, kind and engine, then its MIDI tab and its
//! built-in sound's tabs, and its buttons.

mod amp;
mod effects;
mod engine;
mod envelopes;
mod fields;
mod filter;
mod lfos;
mod matrix;
mod oscillators;
#[cfg(test)]
mod tests;

use llamatron_model::file::data::Data;
use llamatron_model::objects::lfo_speed;
use llamatron_model::objects::setlist::{Instrument, Item};
use llamatron_model::schema::tables::defaults::DEFAULT_PAN;
use llamatron_model::schema::tables::file_format::{
    InstrumentSetting, Section, BIPOLAR_SOURCES, CURVES, EFFECTS, FILTER_SHARINGS,
    FLUIDSYNTH_DEVICE, LFO_RESTARTS, LFO_SHAPES, LFO_TYPES, MATRIX_DESTINATIONS, MATRIX_POLARITIES,
    MATRIX_SOURCES, OSCILLATOR_WAVEFORMS,
};
use llamatron_model::schema::tables::limits::{
    EFFECT_BLOCKS, KNOB_COUNT, LFO_COUNT, MATRIX_SLOTS, MAX_BITS, MAX_DETUNE_CENTS, MAX_GLIDE_MS,
    MAX_GM_SOUND, MAX_INSTRUMENT_LATENCY, MAX_KEYSWITCH_LEAD, MAX_KNOB, MAX_MATRIX_AMOUNT, MAX_PAN,
    MAX_SID_RATE, MAX_TAP_FEEDBACK, MAX_TAP_LOW_CUT, MAX_TAP_MS, MAX_TAP_TONE,
    MAX_VELOCITY_PERCENT, MAX_VOICES, MAX_VOLUME_PERCENT, MIN_BITS, MIN_GM_SOUND,
    MIN_INSTRUMENT_LATENCY, MIN_KEYSWITCH_LEAD, MIN_PAN, MIN_TAP_LOW_CUT, MIN_TAP_TONE,
    MIN_VELOCITY_PERCENT, MOST_BAX_DECIBELS,
};
use llamatron_model::schema::tables::midi::{MAX_CHANNEL, MAX_VELOCITY, MIN_CHANNEL, MIN_VELOCITY};
use llamatron_names::characters;
use llamatron_names::{file_format, fill, spec, words};
use llamatron_strings::{labels, legends, marks, messages, named, synths};

use crate::app::App;
use crate::forms::gauges::{bounded_gauge, gauge, gauge_bar, gauge_text, hertz_shown, GAUGE_CELLS};
use crate::forms::nodes::{Edit, Field, Kind as FieldKind};
use crate::forms::tab_box::{Beside, Tab, TabBox, TabColumn};
use crate::instrument_sound::{Sound, ENVELOPE_PARTS};
use crate::keybindings::{InstrumentEditor as Keys, KeyClass};
use crate::keys::KeyItem;
use crate::screens::field_page::{Form, Node};
use crate::settings::named_in;
use crate::sound_spec::DELAY_DIVISIONS;
use crate::tables::sounds::{
    SettingKind, ENGINES_OF_ROLE, LFO_DEFAULTS, PART_TYPES, SETTING_KINDS, SID_ATTACK_MS,
    SLOT_DEFAULTS, TYPE_SETTINGS, TYPE_SETTING_KINDS,
};
use crate::themes::{self, Color};

const NAME: usize = 0;
const BLOCK_CELLS: usize = 8;
/// A Mod Matrix route's Polarity that moves its destination from nothing to its amount.
const UNIPOLAR: &str = spec::UNIPOLAR;
/// Which Modulators slots hold a Snail, by place, and none holding one.
type Snails = [bool; LFO_COUNT as usize];
#[cfg(test)]
const NO_SNAILS: Snails = [false; LFO_COUNT as usize];
/// How a Mod Matrix source or destination names a Modulators slot, followed by its number.
const SLOT_PREFIX: &str = spec::LFO;

/// Whether the Mod Matrix offers a source or destination for what its Modulators slot holds: an LFO's value and rate
/// where the slot holds an LFO, a Snail's outputs and weightings where it holds a Snail; any other always.
fn offered_by_slots(name: &str, snails: &Snails) -> bool {
    let Some(rest) = name.strip_prefix(SLOT_PREFIX) else {
        return true;
    };
    let (number, after) = rest.split_at(rest.find(characters::WORD_JOINER).unwrap_or(rest.len()));
    let Some(holds_snail) = number
        .parse::<usize>()
        .ok()
        .and_then(|number| snails.get(number.wrapping_sub(1)))
    else {
        return true;
    };
    let lfo_own = after.is_empty() || after == RATE_SUFFIX;
    lfo_own != *holds_snail
}

/// A Modulators slot's Type that holds a Snail, and how far either way its weightings reach, in percent.
const SNAIL_TYPE: &str = spec::SNAIL;
const SNAIL_WEIGHTING_REACH: i64 = 100;
/// The longest an LFO+ takes to fade in, in milliseconds.
const LONGEST_FADE_IN_MS: i64 = 10_000;
const MAX_PERCENT: i64 = 100;
const DEFAULT_VELOCITY: i64 = 127;
const DEFAULT_ACCENT: i64 = 0;
const UNCHANGED: i64 = 100;
const TENTHS: i64 = 10;
const CRUSH_RATES: [i64; 11] = [
    0, 32000, 22050, 16000, 11025, 8000, 6000, 4000, 3000, 2000, 1000,
];
const MIDI: &str = file_format::InstrumentKind::MIDI;
const BUILT_IN: &str = file_format::TrackSetting::BUILT_IN;
/// The engines the Engine tab offers, in order: off, an outside MIDI device, FluidSynth, the built-in synths.
const OFF: &str = spec::OFF;
const FLUIDSYNTH: &str = words::FLUIDSYNTH;
const LLAMASYNTH: &str = words::LLAMASYNTH;
const ENGINES: &[&str] = &[OFF, MIDI, FLUIDSYNTH, LLAMASYNTH];
/// The instrument's two roles.
const NORMAL: &str = file_format::InstrumentRole::NORMAL;
const PERCUSSION: &str = spec::PERCUSSION;
const NONE_EFFECT: &str = spec::NONE;
const BITCRUSH: &str = spec::BITCRUSH;
const BAX: &str = spec::BAX;
const MULTITAP: &str = spec::MULTITAP;
/// The cells of a MultiTap tap's level gauge, narrow to share its row with the tap's time.
const TAP_LEVEL_CELLS: usize = 3;
/// How wide a tap's time is shown, its widest choice's width, a division such as 1/16t or a time such as 4000 ms, so that
/// the taps' levels line up.
const DIVISION_WIDTH: usize = 5;
const TAP_MS_WIDTH: usize = 7;
const ARPEGGIO: &str = spec::ARPEGGIO;
/// A Mod Matrix source that is a MIDI CC is `cc` and its number; the picker's entry that asks for one; the CC it asks
/// with first, the filter's cutoff by custom, and the highest CC.
const CONTROL_PREFIX: &str = spec::CC;
const MIDI_CC_CHOICE: &str = words::MIDI_CC;
const DEFAULT_CC: i64 = 74;
const HIGHEST_CC: i64 = 127;

/// The CC number a Mod Matrix source names, such as 74 for `cc74`, or None for any other source.
fn control_number(source: &str) -> Option<i64> {
    source
        .strip_prefix(CONTROL_PREFIX)?
        .parse::<i64>()
        .ok()
        .filter(|number| (0..=HIGHEST_CC).contains(number))
}
/// Asheville: its oscillators' settings, column by column; its panel's own; its Model's Continuous, which shows a Shape
/// in each oscillator's Wave's place; and the endings that tell the two apart.
/// Basic's oscillators: one, a plain wave; the engines of several oscillators are the ones built for it.
const BASIC_OSCILLATORS: usize = 1;
/// Fine tuning's reach either way, in tenths of a cent: ten cents.
const MOST_FINE_TENTHS: i64 = 100;
const ASHEVILLE: &str = spec::ASHEVILLE;
const ASHEVILLE_OSCILLATORS: [[&str; 10]; 3] = [
    [
        spec::OSC1_SPEED,
        spec::OSC1_RATE,
        spec::OSC1_RANGE,
        spec::OSC1_WAVE,
        spec::OSC1_SHAPE,
        spec::OSC1_TUNE,
        spec::OSC1_FINE,
        spec::OSC1_MIX,
        spec::OSC1_SUB,
        spec::OSC1_ON,
    ],
    [
        spec::OSC2_SPEED,
        spec::OSC2_RATE,
        spec::OSC2_RANGE,
        spec::OSC2_WAVE,
        spec::OSC2_SHAPE,
        spec::OSC2_TUNE,
        spec::OSC2_FINE,
        spec::OSC2_MIX,
        spec::OSC2_SUB,
        spec::OSC2_ON,
    ],
    [
        spec::OSC3_SPEED,
        spec::OSC3_RATE,
        spec::OSC3_RANGE,
        spec::OSC3_WAVE,
        spec::OSC3_SHAPE,
        spec::OSC3_TUNE,
        spec::OSC3_FINE,
        spec::OSC3_MIX,
        spec::OSC3_SUB,
        spec::OSC3_ON,
    ],
];
/// An oscillator's Speed that plays the note at its Range; at any other it runs at its Rate, as an LFO.
const AUDIO_SPEED: &str = words::AUDIO;
const RATE_SUFFIX: &str = "_rate";
const RANGE_SUFFIX: &str = "_range";
const ASHEVILLE_PANEL: [&str; 8] = [
    spec::MODEL,
    spec::CHARACTER,
    spec::NOISE_LEVEL,
    spec::RING,
    spec::TUNE_SNAP,
    spec::DRIFT,
    spec::FEEDBACK_ON,
    spec::FEEDBACK,
];
const CONTINUOUS: &str = spec::CONTINUOUS;
const ASHEVILLE_SOURCES: [&str; 3] = [spec::OSC1, spec::OSC2, spec::OSC3];
/// The destinations that move an engine's one oscillator, which Asheville offers for each of its oscillators instead,
/// and how each of Asheville's is named: `osc`, its number and `_`.
const ONE_OSCILLATOR_DESTINATIONS: [&str; 4] =
    [spec::PITCH, spec::PULSE_WIDTH, spec::DETUNE, spec::FINE];
const OWN_OSCILLATOR_PREFIX: &str = spec::OSC;

/// Whether the Mod Matrix offers a destination for the engine's oscillators: each of Asheville's alone, an engine of
/// one oscillator its oscillator; any other always.
fn offered_by_oscillators(name: &str, asheville: bool) -> bool {
    let own = name
        .strip_prefix(OWN_OSCILLATOR_PREFIX)
        .is_some_and(|rest| {
            rest.split(characters::WORD_JOINER)
                .next()
                .is_some_and(|number| number.parse::<usize>().is_ok())
        });
    if own {
        return asheville;
    }
    !(asheville && ONE_OSCILLATOR_DESTINATIONS.contains(&name))
}

/// An engine of one oscillator's output as a source, which Asheville names by each oscillator instead.
const ONE_OSCILLATOR_SOURCE: &str = spec::OSC;
/// The sources a route may read but never scale another by.
const SOURCES_ONLY: [&str; 1] = [spec::RANDOM];
const WAVE_SUFFIX: &str = "_wave";
const SHAPE_SUFFIX: &str = "_shape";
const CIRCUIT: &str = words::CIRCUIT;
const MODDED: &str = words::MODDED;

pub struct InstrumentEditor {
    pub name: String,
}

/// The settings of MultiTap's four taps, by tap: whether it sounds, its time as a division of the beat, its time in
/// milliseconds, its level.
const TAP_SETTINGS: [(&str, &str, &str, &str); 4] = [
    (
        spec::TAP1_ON,
        spec::TAP1_DIVISION,
        spec::TAP1_MS,
        spec::TAP1_LEVEL,
    ),
    (
        spec::TAP2_ON,
        spec::TAP2_DIVISION,
        spec::TAP2_MS,
        spec::TAP2_LEVEL,
    ),
    (
        spec::TAP3_ON,
        spec::TAP3_DIVISION,
        spec::TAP3_MS,
        spec::TAP3_LEVEL,
    ),
    (
        spec::TAP4_ON,
        spec::TAP4_DIVISION,
        spec::TAP4_MS,
        spec::TAP4_LEVEL,
    ),
];
/// The taps MultiTap may feed back from, and how it reaches a changed time.
const FEEDBACK_FROM_TAPS: [&str; 4] = ["1", "2", "3", "4"];
const TIME_CHANGES: [&str; 2] = [spec::FADE, spec::GLIDE];
/// MultiTap's modes: a clean digital delay, or a bucket-brigade device's darker echoes on one clock.
const DELAY_MODES: [&str; 2] = [spec::DIGITAL, spec::ANALOG];
const ANALOG: &str = spec::ANALOG;
/// The most an instrument's accent adds to a note's velocity; and a Snail's lanes, Slow, Slower and Slowest, by place.
const MOST_INSTRUMENT_ACCENT: i64 = 127;
const SLOW_LANE: usize = 0;
const SLOWER_LANE: usize = 1;
const SLOWEST_LANE: usize = 2;
/// The analog device's own settings, each a gauge of percent, with its label.
const ANALOG_SETTINGS: [(&str, &str); 5] = [
    (spec::DARKNESS, synths::MSG_EFFECT_DARKNESS_LABEL),
    (spec::NOISE, synths::MSG_EFFECT_NOISE_LABEL),
    (spec::DRIVE, synths::MSG_EFFECT_DRIVE_LABEL),
    (spec::WOW, synths::MSG_EFFECT_WOW_LABEL),
    (spec::FLUTTER, synths::MSG_EFFECT_FLUTTER_LABEL),
];

/// The Analog starting point's first, third and fourth taps' levels in percent, the second being off, its feedback in
/// percent, and its loop's tone and low cut in hertz.
const ANALOG_TAP1_LEVEL: i128 = 80;
const ANALOG_TAP3_LEVEL: i128 = 55;
const ANALOG_TAP4_LEVEL: i128 = 35;
const ANALOG_FEEDBACK_PERCENT: i128 = 40;
const ANALOG_TONE_HERTZ: i128 = 3500;
const ANALOG_LOW_CUT_HERTZ: i128 = 120;

/// Where MultiTap starts when its Mode becomes Analog: a warm dotted echo, the second tap off, fed back from the third,
/// darker and thinner than the digital delay.
fn analog_starting_point() -> Vec<(&'static str, Data)> {
    vec![
        (spec::MODE, Data::text(ANALOG)),
        (spec::TAP1_DIVISION, Data::text("1/8d")),
        (spec::TAP1_LEVEL, Data::Whole(ANALOG_TAP1_LEVEL)),
        (spec::TAP2_DIVISION, Data::text("1/4")),
        (spec::TAP2_LEVEL, Data::Whole(0)),
        (spec::TAP2_ON, Data::Bool(false)),
        (spec::TAP3_DIVISION, Data::text("1/4d")),
        (spec::TAP3_LEVEL, Data::Whole(ANALOG_TAP3_LEVEL)),
        (spec::TAP4_DIVISION, Data::text("1/2")),
        (spec::TAP4_LEVEL, Data::Whole(ANALOG_TAP4_LEVEL)),
        (spec::FEEDBACK_FROM, Data::text("3")),
        (spec::FEEDBACK, Data::Whole(ANALOG_FEEDBACK_PERCENT)),
        (spec::TONE, Data::Whole(ANALOG_TONE_HERTZ)),
        (spec::LOW_CUT, Data::Whole(ANALOG_LOW_CUT_HERTZ)),
    ]
}

/// Whether a switch that is on unless set off is on.
fn flag_or_on(value: &Data) -> bool {
    !matches!(value, Data::Bool(false))
}

/// Whether the instrument slides into glided steps: on unless set off.
fn glides_on(sound: &Sound) -> bool {
    !matches!(sound.value(spec::GLIDES), Data::Bool(false))
}

fn whole(value: &Data) -> i64 {
    value.as_whole().map_or(0, |whole| whole as i64)
}

fn text(value: &Data) -> String {
    value.as_str().unwrap_or("").to_string()
}

fn flag(value: &Data) -> bool {
    matches!(value, Data::Bool(true))
}

/// A choice among values, each shown by its name.
/// The part whose types are filters, and how a choice that is no name, such as (none), begins.
const FILTER_PART: &str = spec::FILTER;
const NOT_A_NAME: char = '(';

/// A part's types, each with its name, in the order its picker lists them: the filter's and the envelopes' by name, as a
/// picker's choices are, an entry that is no name, such as (none), first; another part's in its own order.
fn listed_types(part: &str) -> Vec<(&'static str, String)> {
    let (_, kinds, names) = PART_TYPES
        .iter()
        .find(|(found, ..)| *found == part)
        .copied()
        .unwrap_or(("", &[], &[]));
    let mut types: Vec<(&'static str, String)> = kinds
        .iter()
        .copied()
        .zip(names.iter().map(|name| name.to_string()))
        .collect();
    if part == FILTER_PART || ENVELOPE_PARTS.contains(&part) {
        types.sort_by_key(|(_, name)| (!name.starts_with(NOT_A_NAME), name.to_lowercase()));
    }
    types
}

fn chosen(id: usize, label: &str, choices: &[&str], names: &[String], current: &str) -> Field {
    let place = choices
        .iter()
        .position(|choice| *choice == current)
        .unwrap_or(0);
    let shown = names.get(place).cloned().unwrap_or_default();
    Field::choice(
        id,
        label,
        choices.iter().map(|choice| choice.to_string()).collect(),
        current,
        Some(shown),
    )
    .with_names(names.to_vec())
}

fn names_in(table: &[(&str, &str)], choices: &[&str]) -> Vec<String> {
    choices
        .iter()
        .map(|choice| named_in(table, choice))
        .collect()
}

/// What a field of the page writes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Write {
    /// One of the instrument's own settings, the engine that plays it, whether it is percussion, its General MIDI sound.
    Setting(&'static str),
    EngineOf,
    Percussion,
    GmSound,
    /// One of its sound's own settings, a part's type or setting, an oscillator's setting, a drum knob, or a setting of an
    /// item of one of its sound's lists by its number from 1.
    Sound(&'static str),
    PartType(&'static str),
    Part(&'static str, &'static str),
    Oscillator(usize, &'static str),
    Knob(usize),
    Item(&'static str, usize, &'static str),
}

/// How far [ and ] step a gauge, by the number it is below each bound, and past the last.
type Strides = (&'static [(i64, i64)], i64);
const STEPS_OF_ONE: Strides = (&[], 1);
const TIME_STRIDES: Strides = (&[(20, 1), (100, 5), (500, 10), (2000, 50)], 100);
/// How far a frequency in hertz steps, coarser as it rises, so that a cutoff crosses its range in a few presses.
const HERTZ_STRIDES: Strides = (
    &[
        (100, 5),
        (500, 10),
        (1000, 25),
        (2000, 50),
        (5000, 100),
        (10000, 250),
    ],
    500,
);

/// The envelope wired to the filter, the switch that unhooks it, and an envelope that is off.
const FILTER_ENVELOPE: &str = spec::ENV2;
const DISCONNECT_FILTER: &str = spec::DISCONNECT_FILTER;
const NO_ENVELOPE: &str = spec::NONE;

/// Ids for the fields, counting on, with what each that writes writes, and how far a gauge steps.
#[derive(Default)]
struct Ids {
    last: usize,
    writes: Vec<(usize, Write, Strides)>,
}

impl Ids {
    fn next(&mut self) -> usize {
        self.last += 1;
        self.last
    }

    fn at(&mut self, write: Write) -> usize {
        self.at_gauge(write, STEPS_OF_ONE)
    }

    fn at_gauge(&mut self, write: Write, strides: Strides) -> usize {
        let id = self.next();
        self.writes.push((id, write, strides));
        id
    }
}

/// How far a gauge steps from a number.
fn stride(strides: Strides, number: i64) -> i64 {
    let (bounds, longest) = strides;
    if bounds.is_empty() {
        return longest;
    }
    bounds
        .iter()
        .find(|(below, _)| number < *below)
        .map_or(longest, |(_, stride)| *stride)
}

impl InstrumentEditor {
    /// Press the button at an id, the Keyswitch Map, the preview pattern or Listen, saying whether there was one.
    fn press_button(&mut self, app: &mut App, id: usize) -> bool {
        let label = self.built(app).0.iter().find_map(|node| match node {
            Node::Field(field) if field.id == id && field.is_button() => {
                Some(field.label.trim().to_string())
            }
            _ => None,
        });
        match label.as_deref() {
            Some(synths::MSG_KEYSWITCH_MAP_LABEL) => self.open_keyswitch_map(app),
            Some(synths::MSG_PREVIEW_PATTERN_LABEL) => self.open_preview(app),
            Some(labels::MSG_LISTEN_LABEL) | Some(labels::MSG_STOP_LISTENING_LABEL) => {
                self.listen_or_stop(app);
            }
            _ => return false,
        }
        true
    }

    /// Write one of the instrument's settings, or take it out of the file with None.
    fn write_setting(&self, app: &mut App, setting: &str, value: Option<Data>) {
        let name = self.name.clone();
        app.document.change_set(|setlist| {
            if let Some(Item::Instrument(instrument)) =
                setlist.get_item_mut(Section::INSTRUMENTS, &name)
            {
                instrument.set_written(setting, value);
            }
        });
    }

    /// Write a value where a field writes it: one of the instrument's own settings, a Keyswitch lead of 0 left out, the
    /// engine and whether it is percussion asked of their own methods, or a setting of its sound.
    fn write_value(&self, app: &mut App, sound: &Sound, write: Write, value: Option<Data>) {
        match write {
            Write::Setting(setting) if setting == InstrumentSetting::KEYSWITCH_LEAD => {
                let value = value.filter(|value| value.as_whole() != Some(0));
                self.write_setting(app, setting, value);
            }
            Write::Setting(setting) => self.write_setting(app, setting, value),
            Write::GmSound => self.write_setting(app, InstrumentSetting::GM_SOUND, value),
            Write::EngineOf => {
                let engine = value
                    .as_ref()
                    .and_then(Data::as_str)
                    .unwrap_or(MIDI)
                    .to_string();
                let device = self
                    .instrument(app)
                    .and_then(|instrument| instrument.get_written(InstrumentSetting::DEVICE))
                    .and_then(Data::as_str)
                    .map(str::to_string);
                self.choose_engine(app, device, &engine);
            }
            Write::Percussion => {
                let on = value
                    .as_ref()
                    .is_some_and(|value| *value == Data::Bool(true));
                self.change_percussion(app, sound, on);
            }
            _ => {
                if let Some(changed) = sound_written(sound, write, value) {
                    self.write_setting(app, InstrumentSetting::SOUND, Some(changed));
                }
            }
        }
    }

    /// The GM sound field's ENTER, which picks a sound from General MIDI's families, or none, and its answer.
    fn choose_gm_sound(&self, app: &mut App, edit: Edit) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        let current = instrument
            .get_written(InstrumentSetting::GM_SOUND)
            .and_then(Data::as_whole)
            .map_or(0, |whole| whole as usize);
        let sound = match edit {
            Edit::Enter => {
                let top = vec![(marks::MSG_NONE_SHOWN.to_string(), 0)];
                app.asking = Some(Edit::AskSound {
                    title: messages::MSG_GM_SOUND_TITLE.to_string(),
                    top,
                    groups: sound_families(),
                    current,
                });
                return;
            }
            Edit::Choice(chosen) => chosen
                .parse::<i128>()
                .ok()
                .filter(|sound| *sound > 0)
                .map(Data::Whole),
            _ => return,
        };
        let name = self.name.clone();
        app.document.change_set(|setlist| {
            if let Some(Item::Instrument(instrument)) =
                setlist.get_item_mut(Section::INSTRUMENTS, &name)
            {
                instrument.set_written(InstrumentSetting::GM_SOUND, sound);
            }
        });
    }

    /// The SID's Arpeggio: ENTER types its semitones apart by spaces, refused on the status line unless whole numbers in
    /// range and few enough, and Bksp clears it back to none.
    fn edit_arpeggio(&self, app: &mut App, sound: &Sound, part: &'static str, edit: Edit) {
        use llamatron_model::schema::tables::limits::{MAX_ARPEGGIO_STEPS, MAX_INTERVAL};
        let steps: Vec<i64> = match edit {
            Edit::Enter => {
                let typed: Vec<String> = sound
                    .part_value(part, ARPEGGIO)
                    .as_list()
                    .map_or(Vec::new(), |steps| {
                        steps.iter().map(|step| whole(step).to_string()).collect()
                    });
                app.asking = Some(Edit::AskText {
                    title: named(
                        messages::MSG_ARPEGGIO_PROMPT,
                        &[(fill::MOST, MAX_ARPEGGIO_STEPS.into())],
                    ),
                    value: typed.join(synths::MSG_ARPEGGIO_SEPARATOR),
                });
                return;
            }
            Edit::Clear => Vec::new(),
            Edit::Text(text) => {
                let parsed: Option<Vec<i64>> = text
                    .split_whitespace()
                    .map(|word| word.parse::<i64>().ok())
                    .collect();
                let valid = parsed.filter(|steps| {
                    steps.len() as i64 <= MAX_ARPEGGIO_STEPS
                        && steps.iter().all(|step| step.abs() <= MAX_INTERVAL)
                });
                let Some(steps) = valid else {
                    let words = [
                        (spec::MOST, MAX_ARPEGGIO_STEPS.into()),
                        (spec::HIGHEST, MAX_INTERVAL.into()),
                        (spec::VALUE, text.as_str().into()),
                    ];
                    app.refuse(&named(llamatron_strings::errors::ERR_BAD_ARPEGGIO, &words));
                    return;
                };
                steps
            }
            _ => return,
        };
        let value = Data::List(
            steps
                .into_iter()
                .map(|step| Data::Whole(step as i128))
                .collect(),
        );
        let changed = sound.with_part_value(part, ARPEGGIO, value);
        let name = self.name.clone();
        app.document.change_set(|setlist| {
            if let Some(Item::Instrument(instrument)) =
                setlist.get_item_mut(Section::INSTRUMENTS, &name)
            {
                instrument.set_written(InstrumentSetting::SOUND, Some(changed));
            }
        });
    }

    /// Play the instrument by another engine: its Kind, and its Device where the engine is FluidSynth or an outside MIDI
    /// device, as one step to undo; what the other engines' fields hold is kept.
    fn choose_engine(&self, app: &mut App, device: Option<String>, engine: &str) {
        let kind = match engine {
            OFF => Some(Data::text(OFF)),
            LLAMASYNTH => Some(Data::text(BUILT_IN)),
            _ => None,
        };
        let device = match engine {
            FLUIDSYNTH => Some(Data::text(FLUIDSYNTH_DEVICE)),
            MIDI if device.as_deref() == Some(FLUIDSYNTH_DEVICE) => None,
            _ => device.map(|device| Data::text(&device)),
        };
        let name = self.name.clone();
        app.document.change_set(|setlist| {
            if let Some(Item::Instrument(instrument)) =
                setlist.get_item_mut(Section::INSTRUMENTS, &name)
            {
                instrument.set_written(InstrumentSetting::KIND, kind);
                instrument.set_written(InstrumentSetting::DEVICE, device);
            }
        });
    }

    /// Make the instrument percussion or not: refused while any track plays it, since the track's drums or notes depend
    /// on it; otherwise asked first, starting on NO, since its built-in synth settings give way to the new role's first
    /// engine.
    fn change_percussion(&self, app: &mut App, sound: &Sound, on: bool) {
        let uses = crate::uses::tracks_naming(
            app.document.get_setlist(),
            Section::INSTRUMENTS,
            &self.name,
        );
        if let Some((song, track)) = uses.first() {
            let words = [
                (spec::NAME, self.name.as_str().into()),
                (spec::TRACK, track.as_str().into()),
                (spec::SONG, song.as_str().into()),
            ];
            app.refuse(&named(
                llamatron_strings::errors::ERR_PERCUSSION_IN_USE,
                &words,
            ));
            return;
        }
        let role = if on { PERCUSSION } else { NORMAL };
        let first_engine = ENGINES_OF_ROLE
            .iter()
            .find(|(found, _)| *found == role)
            .and_then(|(_, engines)| engines.first())
            .copied()
            .unwrap_or("");
        let replaced = sound.with_engine(first_engine);
        let name = self.name.clone();
        let title = named(
            messages::MSG_CHANGE_PERCUSSION_TITLE,
            &[(fill::NAME, self.name.as_str().into())],
        );
        let lines = vec![messages::MSG_PERCUSSION_REPLACES_SYNTH.to_string()];
        let dialog = crate::screens::dialogs::ConfirmDialog::new(&title, lines, true, true).then(
            Box::new(move |app: &mut App, _: &crate::screens::dialogs::Answer| {
                app.document.change_set(|setlist| {
                    if let Some(Item::Instrument(instrument)) =
                        setlist.get_item_mut(Section::INSTRUMENTS, &name)
                    {
                        instrument.set_written(InstrumentSetting::ROLE, Some(Data::text(role)));
                        instrument.set_written(InstrumentSetting::SOUND, Some(replaced.clone()));
                    }
                });
            }),
        );
        app.show_page(Box::new(dialog));
    }

    /// The Device field's ENTER, which picks a port of this computer, or no device, and its answer.
    fn choose_device(&self, app: &mut App, edit: Edit) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        let device = instrument
            .get_written(InstrumentSetting::DEVICE)
            .and_then(Data::as_str)
            .map(str::to_string);
        let value = match edit {
            Edit::Enter => {
                // The ports this computer has now, and the instrument's own device among them even when it has gone, so
                // that it can be seen and kept.
                let mut ports = crate::realtime::backend::device_port_names();
                if let Some(device) = device
                    .as_ref()
                    .filter(|device| *device != FLUIDSYNTH_DEVICE && !ports.contains(device))
                {
                    ports.push(device.clone());
                }
                // FluidSynth is an engine of its own on the Engine tab, so it is no device to choose here.
                ports.retain(|port| port != FLUIDSYNTH_DEVICE);
                let devices = crate::settings::sorted_names(&ports);
                crate::screens::arrange::arrange_tabs::ask_name_or_above(
                    app,
                    messages::MSG_DEVICE_TITLE,
                    synths::MSG_NO_DEVICE_SHOWN,
                    devices,
                    device.as_deref(),
                );
                return;
            }
            Edit::Choice(chosen) => crate::screens::arrange::arrange_tabs::chosen_name(&chosen),
            Edit::Clear => None,
            _ => return,
        };
        let name = self.name.clone();
        app.document.change_set(|setlist| {
            if let Some(Item::Instrument(instrument)) =
                setlist.get_item_mut(Section::INSTRUMENTS, &name)
            {
                instrument.set_written(InstrumentSetting::DEVICE, value);
            }
        });
    }

    /// The page's fields, and what each that writes writes.
    /// Open the Keyswitch Map, whose ten slots go into the instrument together on OK, as one undo step; a slot with nothing
    /// in it is written as none, and a map with nothing in any slot leaves the setting out of the file.
    fn open_keyswitch_map(&self, app: &mut App) {
        let keyswitches = crate::keyswitches::keyswitches_of(app, Some(&self.name));
        let title = named(
            messages::MSG_KEYSWITCH_MAP_TITLE,
            &[(spec::INSTRUMENT, self.name.as_str().into())],
        );
        let name = self.name.clone();
        let then = Box::new(
            move |app: &mut App, slots: Vec<crate::keyswitches::Keyswitch>| {
                let written: Vec<Data> = slots
                    .iter()
                    .map(|slot| {
                        let mut pairs = Vec::new();
                        if let Some(named) = &slot.name {
                            pairs.push((Data::text(spec::NAME), Data::text(named)));
                        }
                        if let Some(note) = slot.note {
                            pairs.push((Data::text(spec::NOTE), Data::Whole(note as i128)));
                        }
                        if pairs.is_empty() {
                            Data::Null
                        } else {
                            Data::Map(pairs)
                        }
                    })
                    .collect();
                let value = written
                    .iter()
                    .any(|slot| !slot.is_null())
                    .then_some(Data::List(written));
                app.document.change_set(|setlist| {
                    if let Some(Item::Instrument(held)) =
                        setlist.get_item_mut(Section::INSTRUMENTS, &name)
                    {
                        held.set_written(spec::KEYSWITCHES, value);
                    }
                });
            },
        );
        app.show_page(Box::new(
            crate::screens::keyswitch_map_dialog::KeyswitchMapDialog::new(
                &title,
                keyswitches,
                then,
            ),
        ));
    }

    fn built(&self, app: &App) -> (Vec<Node>, Ids) {
        let Some(instrument) = self.instrument(app) else {
            return (Vec::new(), Ids::default());
        };
        let sound = Sound::of(instrument);
        let mut ids = Ids::default();
        let velocity = instrument.get_default_velocity();
        let accent = instrument.get_accent();
        let percent = instrument
            .get_written(InstrumentSetting::VELOCITY)
            .and_then(Data::as_whole)
            .map(|whole| whole as i64);
        let percent_shown =
            |percent: i64| named(marks::MSG_PERCENT_SHOWN, &[(fill::PERCENT, percent.into())]);
        let accent_shown =
            |accent: i64| named(marks::MSG_ACCENT_SHOWN, &[(fill::ACCENT, accent.into())]);
        let in_effect = velocity.unwrap_or(DEFAULT_VELOCITY);
        let nodes = vec![
            Field::name(NAME, &self.name),
            Field::number(
                ids.at(Write::Setting(InstrumentSetting::DEFAULT_VELOCITY)),
                labels::MSG_DEFAULT_VELOCITY_LABEL,
                Some(in_effect),
                Some(MIN_VELOCITY),
                Some(MAX_VELOCITY),
                DEFAULT_VELOCITY,
                None,
            )
            .with_clear(&DEFAULT_VELOCITY.to_string()),
            Field::number(
                ids.at(Write::Setting(InstrumentSetting::ACCENT)),
                labels::MSG_ACCENT_LABEL,
                Some(accent),
                Some(0),
                Some(MOST_INSTRUMENT_ACCENT),
                DEFAULT_ACCENT,
                Some(accent_shown(accent)),
            )
            .with_clear(&accent_shown(DEFAULT_ACCENT)),
            Field::number(
                ids.at(Write::Setting(InstrumentSetting::VELOCITY)),
                labels::MSG_VELOCITY_PERCENT_LABEL,
                percent,
                Some(MIN_VELOCITY_PERCENT),
                Some(MAX_VELOCITY_PERCENT),
                UNCHANGED,
                Some(percent_shown(percent.unwrap_or(UNCHANGED))),
            )
            .with_clear(&percent_shown(UNCHANGED)),
        ];
        let mut nodes: Vec<Node> = nodes
            .into_iter()
            .map(|field| Node::Field(Box::new(field)))
            .collect();
        // The synth's own tabs follow the Engine tab only where LlamaSynth plays the instrument.
        let mut tabs = vec![self.engine_tab(app, instrument, &sound, &mut ids)];
        if Self::engine_of(instrument) == LLAMASYNTH {
            let ready = false;
            tabs.extend([
                Self::oscillators_tab(&sound, ready, &mut ids),
                Self::envelopes_tab(&sound, ready, &mut ids),
                Self::lfos_tab(&sound, ready, &mut ids),
                Self::filter_tab(&sound, ready, &mut ids),
                Self::amp_tab(&sound, ready, &mut ids),
                Self::effects_tab(&sound, ready, &mut ids),
                Self::matrix_tab(&sound, ready, &mut ids),
            ]);
        }
        nodes.push(Node::TabBox(TabBox {
            label: labels::MSG_TABS_LABEL.to_string(),
            tabs,
        }));
        let buttons = [
            Field::button(
                ids.next(),
                synths::MSG_PREVIEW_PATTERN_LABEL,
                "",
                legends::What::EDIT,
            ),
            Field::button(
                ids.next(),
                synths::MSG_KEYSWITCH_MAP_LABEL,
                Keys::KEYSWITCH_MAP.name,
                Keys::KEYSWITCH_MAP.what,
            ),
            self.listen_button(app, ids.next()),
        ];
        nodes.extend(
            buttons
                .into_iter()
                .map(|field| Node::Field(Box::new(field))),
        );
        (nodes, ids)
    }

    /// The Listen button, which listens to the instrument, or stops it while it plays.
    fn listen_button(&self, app: &App, id: usize) -> Field {
        let key = if self.is_listening(app) {
            crate::screens::listening::ListenKey::Stop
        } else {
            crate::screens::listening::ListenKey::Listen
        };
        crate::screens::listening::listen_button(id, key)
    }

    /// Whether the instrument's preview pattern is being listened to.
    fn is_listening(&self, app: &App) -> bool {
        app.preview.playing_instrument() == Some(self.name.as_str())
    }

    /// L and the Listen button: listen to the instrument's preview pattern through it, or stop while it plays.
    fn listen_or_stop(&self, app: &mut App) {
        if self.is_listening(app) {
            crate::screens::listening::stop_listening_to_pattern(app);
            return;
        }
        crate::screens::listening::listen_to_instrument(app, &self.name);
    }

    /// The Preview pattern button: open the pattern editor on the instrument's preview pattern, made first if it has none,
    /// with this page's crumbs before it, so that ESC comes back here.
    fn open_preview(&self, app: &mut App) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        if instrument.get_preview().is_none() {
            let sound = Sound::of(instrument);
            let drum = self.role(app, instrument, &sound) == spec::PERCUSSION;
            let name = self.name.clone();
            app.document.change_set(|setlist| {
                if let Some(Item::Instrument(instrument)) =
                    setlist.get_item_mut(Section::INSTRUMENTS, &name)
                {
                    instrument.make_preview(drum);
                }
            });
        }
        let key = llamatron_model::objects::instrument_previews::preview_key(&self.name);
        let crumbs = Form::crumbs(self, app);
        app.show_page(crate::screens::pattern::open_preview_pattern(&key, crumbs));
    }

    fn instrument<'a>(&self, app: &'a App) -> Option<&'a Instrument> {
        match app
            .document
            .get_setlist()
            .get_item(Section::INSTRUMENTS, &self.name)
        {
            Some(Item::Instrument(instrument)) => Some(instrument),
            _ => None,
        }
    }

    fn kind(instrument: &Instrument) -> String {
        instrument
            .get_written(InstrumentSetting::KIND)
            .and_then(Data::as_str)
            .unwrap_or(MIDI)
            .to_string()
    }

    /// Whether the instrument is normal or percussion: as written, or as its tracks play it, or by its drum machine.
    fn role(&self, app: &App, instrument: &Instrument, sound: &Sound) -> String {
        if let Some(role) = instrument
            .get_written(InstrumentSetting::ROLE)
            .and_then(Data::as_str)
        {
            return role.to_string();
        }
        let song = app.document.song();
        let tracks: Vec<bool> = song
            .tracks()
            .iter()
            .filter(|(_, track)| track.get_instrument_name().as_deref() == Some(self.name.as_str()))
            .map(|(_, track)| track.is_drum())
            .collect();
        if let Some(drum) = tracks.first() {
            return if *drum { PERCUSSION } else { NORMAL }.to_string();
        }
        if Self::kind(instrument) == BUILT_IN && sound.part_type(spec::OSCILLATORS) == spec::DRUM {
            return PERCUSSION.to_string();
        }
        NORMAL.to_string()
    }

    /// The engine that plays an instrument, from its Kind and Device: off, an outside MIDI device, FluidSynth, or the
    /// built-in synths.
    fn engine_of(instrument: &Instrument) -> &'static str {
        let device = instrument
            .get_written(InstrumentSetting::DEVICE)
            .and_then(Data::as_str);
        match Self::kind(instrument).as_str() {
            OFF => OFF,
            BUILT_IN => LLAMASYNTH,
            _ if device == Some(FLUIDSYNTH_DEVICE) => FLUIDSYNTH,
            _ => MIDI,
        }
    }
}

fn part_label(part: &str, setting: &str) -> String {
    named(
        synths::MSG_PART_SETTING_LABEL,
        &[
            (
                fill::PART,
                named_in(labels::MSG_PART_NAMES, part).as_str().into(),
            ),
            (fill::SETTING, setting.into()),
        ],
    )
}

fn rate_shown(rate: i64) -> String {
    if rate == 0 {
        synths::MSG_RATE_OFF_SHOWN.to_string()
    } else {
        named(synths::MSG_HERTZ_SHOWN, &[(fill::NUMBER, rate.into())])
    }
}

impl Form for InstrumentEditor {
    /// ENTER on the Name field and F2 ask for a new name, refusing an empty one or one already taken.
    fn rename(&self, app: &mut App) -> Option<()> {
        crate::screens::rename::ask_rename(
            app,
            Section::INSTRUMENTS,
            &self.name,
            messages::MSG_RENAME_INSTRUMENT_PROMPT,
        );
        Some(())
    }
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        let section = Section::INSTRUMENTS;
        crate::page::follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        crate::page::named_exists(app, Section::INSTRUMENTS, &self.name)
    }

    fn name(&self) -> &'static str {
        "InstrumentEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::INSTRUMENTS.to_string(),
            named(
                labels::MSG_ITEM_CRUMB,
                &[(fill::NAME, self.name.as_str().into())],
            ),
        ]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::INSTRUMENTS).to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (spec::WHAT, what.as_str().into()),
                (spec::NAME, self.name.as_str().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::INSTRUMENTS)
    }

    fn form(&self, app: &App) -> Vec<Node> {
        self.built(app).0
    }

    fn page_keys(&self, app: &App, _row: Option<&Field>) -> Vec<KeyItem> {
        let listening = if self.is_listening(app) {
            &Keys::STOP_LISTENING
        } else {
            &Keys::LISTEN
        };
        vec![
            KeyItem::of(&Keys::CLASS, &Keys::KEYSWITCH_MAP),
            KeyItem::of(&Keys::CLASS, listening),
        ]
    }

    fn press_own(&mut self, app: &mut App, item: &KeyItem, _key: &str, _row: Option<&Field>) {
        if item.is(&Keys::KEYSWITCH_MAP) {
            self.open_keyswitch_map(app);
        } else if item.is(&Keys::LISTEN) || item.is(&Keys::STOP_LISTENING) {
            self.listen_or_stop(app);
        }
    }

    fn apply(&mut self, app: &mut App, id: usize, edit: Edit) {
        if self.instrument(app).is_none() {
            return;
        }
        if matches!(edit, Edit::Enter) && self.press_button(app, id) {
            return;
        }
        let (nodes, ids) = self.built(app);
        let Some((_, write, strides)) = ids.writes.iter().find(|(found, ..)| *found == id).copied()
        else {
            return;
        };
        let edit = strided(edit, field_at(&nodes, id).as_ref(), strides);
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        let sound = Sound::of(instrument);
        if write == Write::GmSound && matches!(edit, Edit::Enter | Edit::Choice(_)) {
            self.choose_gm_sound(app, edit);
            return;
        }
        if write == Write::Setting(InstrumentSetting::DEVICE) {
            self.choose_device(app, edit);
            return;
        }
        if let Write::Part(part, ARPEGGIO) = write {
            self.edit_arpeggio(app, &sound, part, edit);
            return;
        }
        if let Some((number, name, control)) = controlled_by_cc(write, &edit) {
            let value = Data::text(&format!("{CONTROL_PREFIX}{}", control.clamp(0, HIGHEST_CC)));
            let changed = sound.with_item(spec::MATRIX, number, name, value);
            self.write_setting(app, InstrumentSetting::SOUND, Some(changed));
            return;
        }
        let gm_sound = instrument
            .get_written(InstrumentSetting::GM_SOUND)
            .and_then(Data::as_whole)
            .map_or(0, |whole| whole as i64);
        let Some(value) = value_of(edit, write, gm_sound) else {
            return;
        };
        self.write_value(app, &sound, write, value);
    }
}

/// General MIDI's families for the sound picker, each its name with its sounds, each labeled by its number and name.
fn sound_families() -> Vec<(String, Vec<(String, usize)>)> {
    use llamatron_model::schema::tables::limits::GM_FAMILY_SIZE;
    labels::MSG_GM_FAMILIES
        .iter()
        .enumerate()
        .map(|(place, family)| {
            let first = place as i64 * GM_FAMILY_SIZE + MIN_GM_SOUND;
            let sounds = (first..first + GM_FAMILY_SIZE)
                .map(|sound| {
                    let name = labels::MSG_GM_SOUNDS
                        .get((sound - MIN_GM_SOUND) as usize)
                        .copied()
                        .unwrap_or("");
                    (
                        named(
                            synths::MSG_GM_SOUND_SHOWN,
                            &[(fill::NUMBER, sound.into()), (fill::NAME, name.into())],
                        ),
                        sound as usize,
                    )
                })
                .collect();
            (family.to_string(), sounds)
        })
        .collect()
}

/// A General MIDI sound as its field shows it: its number and its name.
fn gm_sound_shown(sound: i64) -> String {
    let name = labels::MSG_GM_SOUNDS
        .get((sound - MIN_GM_SOUND) as usize)
        .copied()
        .unwrap_or("");
    named(
        synths::MSG_GM_SOUND_SHOWN,
        &[(fill::NUMBER, sound.into()), (fill::NAME, name.into())],
    )
}

/// A part's Arpeggio: its steps in a row, or none, edited in their own editor.
fn arpeggio_field(id: usize, value: &Data) -> Field {
    let steps: Vec<String> = value.as_list().map_or(Vec::new(), |steps| {
        steps.iter().map(|step| whole(step).to_string()).collect()
    });
    let shown = if steps.is_empty() {
        synths::MSG_ARPEGGIO_NONE_SHOWN.to_string()
    } else {
        steps.join(synths::MSG_ARPEGGIO_SEPARATOR)
    };
    Field::custom(id, synths::MSG_ARPEGGIO_LABEL, &shown)
        .with_enter(legends::What::EDIT)
        .with_clear(synths::MSG_ARPEGGIO_NONE_SHOWN)
}

/// The field at an id, wherever it stands, in a tab box or not.
fn field_at(nodes: &[Node], id: usize) -> Option<Field> {
    nodes.iter().find_map(|node| match node {
        Node::Field(field) => field.find(id).cloned(),
        Node::TabBox(tab_box) => tab_box.tabs.iter().find_map(|tab| {
            tab.every_field()
                .into_iter()
                .find_map(|field| field.find(id).cloned())
        }),
    })
}

/// An edit as a gauge takes it: where `[` and `]` step a number, a gauge steps by a stride that grows with it.
fn strided(edit: Edit, field: Option<&Field>, strides: Strides) -> Edit {
    match (edit, field.map(|field| &field.kind)) {
        (
            Edit::Number(number),
            Some(FieldKind::Number {
                number: Some(current),
                lowest,
                highest,
                ..
            }),
        ) if strides != STEPS_OF_ONE => {
            let step = stride(strides, *current) * (number - current).signum();
            Edit::Number(crate::forms::nodes::within(
                current + step,
                *lowest,
                *highest,
            ))
        }
        (edit, _) => edit,
    }
}

/// The Mod Matrix slot, its Source or Via, and the CC an edit makes it read, where it makes it read one: MIDI CC chosen
/// reads the CC its field beside names, 74 at first, and that field typed or cleared changes it.
fn controlled_by_cc(write: Write, edit: &Edit) -> Option<(usize, &'static str, i64)> {
    match (write, edit) {
        (
            Write::Item(spec::MATRIX, number, name @ (spec::SOURCE | spec::VIA)),
            Edit::Choice(chosen),
        ) if chosen == MIDI_CC_CHOICE => Some((number, name, DEFAULT_CC)),
        (Write::Item(spec::MATRIX, number, spec::SOURCE_CC), Edit::Number(control)) => {
            Some((number, spec::SOURCE, *control))
        }
        (Write::Item(spec::MATRIX, number, spec::VIA_CC), Edit::Number(control)) => {
            Some((number, spec::VIA, *control))
        }
        (Write::Item(spec::MATRIX, number, spec::SOURCE_CC), Edit::Clear) => {
            Some((number, spec::SOURCE, DEFAULT_CC))
        }
        (Write::Item(spec::MATRIX, number, spec::VIA_CC), Edit::Clear) => {
            Some((number, spec::VIA, DEFAULT_CC))
        }
        _ => None,
    }
}

/// The value an edit writes, None taking the setting out of the file, or None where the edit writes nothing; `[` and
/// `]` on the General MIDI sound step from the one written, none below the first.
fn value_of(edit: Edit, write: Write, gm_sound: i64) -> Option<Option<Data>> {
    match edit {
        Edit::Number(number) => Some(Some(Data::Whole(number as i128))),
        Edit::Toggle(on) => Some(Some(Data::Bool(on))),
        Edit::Choice(chosen) => Some(Some(Data::text(&chosen))),
        Edit::Clear => Some(None),
        Edit::Adjust(offset) if write == Write::GmSound => {
            let sound = gm_sound + offset;
            Some((sound > 0).then_some(Data::Whole(sound.min(MAX_GM_SOUND) as i128)))
        }
        _ => None,
    }
}

/// The sound with a setting of it changed, or None where the write is not one of the sound's: an effect's rate is a
/// number of hertz, chosen as its text, and an effect turned analog starts from its warm starting point.
fn sound_written(sound: &Sound, write: Write, value: Option<Data>) -> Option<Data> {
    let sound_value = |value: Option<Data>| value.unwrap_or(Data::Null);
    match write {
        Write::Sound(name) => Some(sound.with_value(name, sound_value(value))),
        Write::PartType(part) => {
            let kind = value
                .as_ref()
                .and_then(Data::as_str)
                .unwrap_or("")
                .to_string();
            Some(sound.with_part_type(part, &kind))
        }
        Write::Part(part, name) => Some(sound.with_part_value(part, name, sound_value(value))),
        Write::Oscillator(number, name) => {
            Some(sound.with_oscillator(number, name, sound_value(value)))
        }
        Write::Knob(place) => Some(sound.with_knob(place, sound_value(value))),
        Write::Item(spec::EFFECTS, number, spec::MODE)
            if value.as_ref().and_then(Data::as_str) == Some(ANALOG) =>
        {
            Some(sound.with_item_values(spec::EFFECTS, number, &analog_starting_point()))
        }
        Write::Item(list, number, name) => {
            let value = match (name, value) {
                (spec::RATE, Some(Data::Text(text))) if list == spec::EFFECTS => {
                    text.parse::<i128>().ok().map(Data::Whole)
                }
                (_, value) => value,
            };
            Some(sound.with_item(list, number, name, sound_value(value)))
        }
        Write::Setting(_) | Write::EngineOf | Write::Percussion | Write::GmSound => None,
    }
}
