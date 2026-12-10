// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every built-in synth and effect part in one subtree a part: its description, its settings, each with its kind on the
//! instrument page, its default, its label and how its sound reads it, its layout, its own keys, limits and texts, and
//! its sound. The parts are registered in the lists of their kinds, which a reader sees whole; nothing is found by
//! searching folders, and no part is added from outside the program. The tracker builds the page, the defaults and the
//! spec from the descriptions, and the engine plays each part's sound.

use llamatron_core::data::Data;
use llamatron_core::editing::control::{Growth, Strides};
use llamatron_core::editing::format::Zone;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{shown, synths};

use crate::dsp::{MILLISECONDS_A_SECOND, PERCENT};

pub mod constants;
pub mod drums;
pub mod dsp;
pub mod effects;
pub mod registry;
pub mod settings;
pub mod synth;
pub mod values;

/// A value a setting starts on, as a table of a part's defaults holds it: nothing, a switch, a whole number, a text, a
/// list or a mapping of names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Preset {
    Null,
    Flag(bool),
    Whole(i64),
    Text(&'static str),
    List(&'static [Preset]),
    Map(&'static [(&'static str, Preset)]),
}

impl Preset {
    /// The default as the set's data: what a setting holds before anything is written to it.
    pub fn to_data(self) -> Data {
        match self {
            Preset::Null => Data::Null,
            Preset::Flag(flag) => Data::Bool(flag),
            Preset::Whole(number) => Data::whole(number),
            Preset::Text(text) => Data::text(text),
            Preset::List(items) => Data::List(items.iter().copied().map(Preset::to_data).collect()),
            Preset::Map(pairs) => Data::Map(
                pairs.iter().map(|(name, item)| (Data::text(name), item.to_data())).collect(),
            ),
        }
    }

    /// The text it holds, where it is a text.
    pub fn text(self) -> Option<&'static str> {
        match self {
            Preset::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The whole number it holds, where it is one.
    pub fn whole(self) -> Option<i64> {
        match self {
            Preset::Whole(whole) => Some(whole),
            _ => None,
        }
    }

    /// The value a mapping holds under a name, where it is a mapping that holds one.
    pub fn get(self, name: &str) -> Option<Preset> {
        match self {
            Preset::Map(pairs) => lookup(pairs, &name).copied(),
            _ => None,
        }
    }
}

/// What a setting is on the instrument page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Control {
    /// A whole number between its ends, typed or stepped.
    Number { lowest: i64, highest: i64 },
    /// A MIDI note, shown by its name.
    Note,
    /// A whole number between its ends drawn as a gauge, its value shown in its unit, or by a word where it is zero.
    Bounded { lowest: i64, highest: i64, unit: &'static str, zero: Option<&'static str> },
    /// A number between its ends drawn as a gauge, shown in its unit.
    Gauge { lowest: i64, highest: i64, unit: Unit },
    /// A lift or a cut in decibels, up to a most either way, drawn as a gauge from its middle, written in steps of
    /// which a number make a decibel, such as two for half decibels.
    Shelf { most: i64, steps_a_decibel: i64 },
    /// On or off.
    Toggle,
    /// One of a list of choices, each shown by the name at its place.
    Choice { choices: &'static [&'static str], names: &'static [&'static str] },
    /// One of a list of names, each shown by its table; the first where the one written is none of them.
    Named { choices: &'static [&'static str], shown: &'static [(&'static str, &'static str)] },
    /// One of a list of numbers, stored as its number and shown through its format; 0, first where it is offered,
    /// is shown by a word of its own, such as Off.
    Steps { values: &'static [i64], format: StepFormat },
    /// One of the parts its kind registers, the empty one first, then each by its name.
    Part,
    /// A time in milliseconds between its ends, stepped coarser as it grows.
    Milliseconds { lowest: i64, highest: i64 },
    /// A share from none to all, drawn as a gauge of a few cells, narrow enough to share a row.
    NarrowPercent { cells: usize },
    /// One of the divisions of the beat, each the first of its pair, shown by its table.
    Division {
        divisions: &'static [(&'static str, f64)],
        shown: &'static [(&'static str, &'static str)],
    },
    /// A rate of the SID chip's envelope, 0 to its highest, shown with the milliseconds it takes, which the list holds
    /// for each step.
    SidTime { highest: i64, milliseconds: &'static [i64] },
    /// A Rate in percent at the Speed of the setting of this key, shown with the hertz it gives there.
    Rate { speed: &'static str },
    /// The half steps an arpeggio steps through, typed as a list of numbers.
    Arpeggio,
    /// A value its tab draws with fields of its own, such as Basic's oscillators or a drum's knobs.
    ByTab,
    /// A whole number between its ends drawn as a gauge, shown in its unit once divided by the divisor, such as a
    /// time held in tenths of a minute.
    Scaled { lowest: i64, highest: i64, unit: &'static str, divisor: i64 },
    /// A time in milliseconds from none to its highest drawn as a gauge growing finer near none, shown by a word at
    /// none.
    TimeOrOff { highest: i64, off: &'static str },
    /// A list of whole numbers from none to its highest, each a gauge under its own label, as many as its labels.
    Gauges { highest: i64, labels: &'static [&'static str] },
    /// A whole number from none to its highest drawn as a gauge, shown as the zone that it is in says.
    Zoned { highest: i64, zones: &'static [Zone] },
}

/// The unit a gauge's number is shown in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Percent,
    Milliseconds,
    TenthMilliseconds,
    TenthCents,
    TenthSeconds,
    Hertz,
}

/// How many tenths make a whole, for a unit held in tenths.
const TENTHS: i64 = 10;

impl Unit {
    /// The text a number in the unit is filled into.
    pub fn template(self) -> &'static str {
        match self {
            Unit::Milliseconds => synths::MSG_MILLISECONDS_SHOWN,
            Unit::TenthMilliseconds => synths::MSG_TENTH_MILLISECONDS_SHOWN,
            Unit::TenthCents => synths::MSG_TENTH_CENTS_SHOWN,
            Unit::TenthSeconds => synths::MSG_TENTH_SECONDS_SHOWN,
            Unit::Hertz => synths::MSG_HERTZ_SHOWN,
            Unit::Percent => synths::MSG_SOUND_PERCENT_SHOWN,
        }
    }

    /// How a gauge of the unit grows: times and rates as they are heard, on a logarithmic scale.
    pub fn growth(self) -> Growth {
        match self {
            Unit::Milliseconds | Unit::TenthMilliseconds | Unit::TenthSeconds | Unit::Hertz => {
                Growth::Logarithmic
            }
            Unit::TenthCents | Unit::Percent => Growth::Even,
        }
    }

    /// What a number held in the unit is divided by where it is shown.
    pub fn divisor(self) -> i64 {
        match self {
            Unit::TenthMilliseconds | Unit::TenthCents | Unit::TenthSeconds => TENTHS,
            Unit::Milliseconds | Unit::Hertz | Unit::Percent => 1,
        }
    }

    /// How far a step moves a number in the unit.
    pub fn strides(self) -> Strides {
        match self {
            Unit::TenthSeconds => Strides::TENTH_SECONDS,
            Unit::Milliseconds => Strides::TIME,
            Unit::Hertz => Strides::HERTZ,
            Unit::Percent => Strides::PERCENT,
            Unit::TenthMilliseconds | Unit::TenthCents => Strides::ONES,
        }
    }
}

/// How a choice among numbers shows its numbers: a frequency in hertz or kilohertz, a slope in decibels an octave, an
/// organ's footage, a sub's octaves under its oscillator, a plain count, or a sample rate in hertz. Each shows 0, where
/// offered, by its word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepFormat {
    Frequency,
    Slope,
    Footage,
    SubOctaves,
    Count,
    SampleRate,
}

impl StepFormat {
    /// A number as the format shows it.
    pub fn shown(self, number: i64) -> String {
        match self {
            StepFormat::Frequency => shown::frequency(number),
            StepFormat::Slope => shown::slope(number),
            StepFormat::Footage => shown::footage(number),
            StepFormat::SubOctaves => shown::sub_octaves(number),
            StepFormat::Count => shown::count(number),
            StepFormat::SampleRate if number == 0 => synths::MSG_RATE_OFF_SHOWN.to_string(),
            StepFormat::SampleRate => shown::hertz(number),
        }
    }
}

/// What decides whether a layout's item shows, or which setting a cell holds.
#[derive(Clone, Copy, Debug)]
pub enum Condition {
    /// The setting of this key is on, as it is unless set off.
    On(&'static str),
    /// The setting of this key holds this value.
    Is(&'static str, &'static str),
    /// The setting of this key holds anything but this value.
    IsNot(&'static str, &'static str),
    /// The setting of this key is off.
    Off(&'static str),
    /// Every one of these holds.
    All(&'static [Condition]),
    /// Any one of these holds.
    Any(&'static [Condition]),
}

/// One cell of a row: a setting, padded to a width where one is given, or one of two settings, by a condition, each
/// padded to its own width.
#[derive(Clone, Copy, Debug)]
pub enum Cell {
    Setting(&'static Setting),
    Either {
        when: Condition,
        then: &'static Setting,
        then_width: usize,
        otherwise: &'static Setting,
        otherwise_width: usize,
    },
}

/// A row of cells under one label, as a MultiTap tap's; its labels are filled with its place, counted from 1.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub label: &'static str,
    pub shown_label: &'static str,
    pub place: usize,
    pub cells: &'static [Cell],
}

/// One item of a part's layout, top to bottom: a setting, a setting shown only by a condition, or a row of cells.
#[derive(Clone, Copy, Debug)]
pub enum LayoutItem {
    Setting(&'static Setting),
    When(Condition, &'static Setting),
    Row(Row),
}

impl LayoutItem {
    /// The setting the item lays out; None for a row of several.
    pub fn setting(&self) -> Option<&'static Setting> {
        match self {
            LayoutItem::Setting(setting) | LayoutItem::When(_, setting) => Some(*setting),
            LayoutItem::Row(_) => None,
        }
    }
}

/// Where a part's settings start when one of them takes a value: the value, and every setting set with it.
#[derive(Clone, Copy, Debug)]
pub struct Change {
    pub key: &'static str,
    pub value: &'static str,
    pub sets: &'static [(&'static str, Preset)],
}

/// How the backend reads a setting: as it is written, a percentage as a fraction, or milliseconds or tenths of one
/// as seconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Read {
    AsWritten,
    Fraction,
    Seconds,
    SecondsFromTenths,
}

const TENTHS_OF_MILLISECONDS: f64 = 10000.0;

impl Read {
    /// What the written number is divided by for the backend, where it is read as a number of another unit.
    pub fn divisor(self) -> Option<f64> {
        match self {
            Read::AsWritten => None,
            Read::Fraction => Some(PERCENT),
            Read::Seconds => Some(MILLISECONDS_A_SECOND),
            Read::SecondsFromTenths => Some(TENTHS_OF_MILLISECONDS),
        }
    }
}

/// The most a percent holds, and the longest time a time's gauge reaches, in milliseconds.
pub const FULL_PERCENT: i64 = 100;
const LONGEST_TIME_MS: i64 = 10_000;

impl Control {
    /// A number between its ends drawn as a gauge, shown in its unit.
    pub const fn gauge(lowest: i64, highest: i64, unit: Unit) -> Control {
        Control::Gauge { lowest, highest, unit }
    }

    /// A whole number between its ends drawn as a gauge, its value shown in its unit, zero as any other value.
    pub const fn bounded(lowest: i64, highest: i64, unit: &'static str) -> Control {
        Control::Bounded { lowest, highest, unit, zero: None }
    }

    /// One of a list of choices, each shown by the name at its place.
    pub const fn choice(
        choices: &'static [&'static str],
        names: &'static [&'static str],
    ) -> Control {
        Control::Choice { choices, names }
    }

    /// One of a list of names, each shown by its table.
    pub const fn named(
        choices: &'static [&'static str],
        shown: &'static [(&'static str, &'static str)],
    ) -> Control {
        Control::Named { choices, shown }
    }

    /// A time in milliseconds between its ends, stepped coarser as it grows.
    pub const fn milliseconds(lowest: i64, highest: i64) -> Control {
        Control::Milliseconds { lowest, highest }
    }

    /// One of the divisions of the beat, each shown by its table.
    pub const fn division(
        divisions: &'static [(&'static str, f64)],
        shown: &'static [(&'static str, &'static str)],
    ) -> Control {
        Control::Division { divisions, shown }
    }
}

impl Setting {
    /// A setting of a control, starting at its default: read as it is written, with no short label.
    pub const fn new(
        key: &'static str,
        label: &'static str,
        control: Control,
        default: Preset,
    ) -> Setting {
        Setting { key, label, shown: None, control, default, read: Read::AsWritten }
    }

    /// A share from none to all, in percent, drawn as a gauge and read as a fraction.
    pub const fn percent(key: &'static str, label: &'static str, default: i64) -> Setting {
        Setting {
            read: Read::Fraction,
            ..Setting::new(
                key,
                label,
                Control::gauge(0, FULL_PERCENT, Unit::Percent),
                Preset::Whole(default),
            )
        }
    }

    /// A time from none to ten seconds, in milliseconds, drawn as a gauge and read as seconds.
    pub const fn time(key: &'static str, label: &'static str, default: i64) -> Setting {
        Setting {
            read: Read::Seconds,
            ..Setting::new(
                key,
                label,
                Control::gauge(0, LONGEST_TIME_MS, Unit::Milliseconds),
                Preset::Whole(default),
            )
        }
    }

    /// A setting that is on or off, and starts on.
    pub const fn on(key: &'static str, label: &'static str) -> Setting {
        Setting::new(key, label, Control::Toggle, Preset::Flag(true))
    }

    /// A setting that is on or off, and starts off.
    pub const fn off(key: &'static str, label: &'static str) -> Setting {
        Setting::new(key, label, Control::Toggle, Preset::Flag(false))
    }
}

/// One setting of a part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setting {
    /// Its key in the set file and the spec.
    pub key: &'static str,
    /// Its label, filled with the number of the slot it is in, and the short label its tab shows beside it, where it
    /// shows one.
    pub label: &'static str,
    pub shown: Option<&'static str>,
    pub control: Control,
    pub default: Preset,
    pub read: Read,
}

/// How a part's settings are laid out on its tab: each in order, by a layout of its own, its items in order, in
/// columns side by side, each its items in order, or by the part's own object.
#[derive(Clone, Copy, Debug)]
pub enum Layout {
    InOrder,
    Items(&'static [LayoutItem]),
    Columns(&'static [Column]),
    /// The items of a list setting one at a time: a column of their names, then the columns of the chosen one.
    OneOfList(OneOfList),
    /// The part's own object lays out its page, as its tabs.
    Object,
}

/// A list setting whose items are shown one at a time: its key, the heading of the column of names, the setting of an
/// item that renames it, the name each item starts with, and the columns of an item's settings, the first of which is
/// under the item's name where it has no heading.
#[derive(Clone, Copy, Debug)]
pub struct OneOfList {
    pub key: &'static str,
    pub heading: &'static str,
    pub name_key: &'static str,
    pub names: &'static [&'static str],
    pub columns: &'static [Column],
}

/// One column of a part's layout: its heading, the part's own where it has none, and its items top to bottom.
#[derive(Clone, Copy, Debug)]
pub struct Column {
    pub heading: Option<&'static str>,
    pub items: &'static [LayoutItem],
}

/// One part, such as an effect: its name in the set file, its settings, its layout, the settings it starts on where they
/// differ from the same setting of the other parts of its kind, and where its settings start when one takes a value.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    /// Its name in the set file, and its name as a picker shows it.
    pub name: &'static str,
    pub shown_name: &'static str,
    pub settings: &'static [&'static Setting],
    pub layout: Layout,
    pub starts_on: &'static [(&'static str, Preset)],
    pub changes: &'static [Change],
    /// What the part gives the Mod Matrix to read and to move.
    pub offers: Offers,
    /// The voice's connections the type switches off while it stands in its place, each a sound's setting that
    /// unhooks one, such as Env 2's to the filter: what a low-pass gate in its place makes another part's job.
    pub unhooks: &'static [Unhook],
}

/// A connection that a type switches off, always or while a condition holds of its own settings.
#[derive(Clone, Copy, Debug)]
pub struct Unhook {
    pub connection: &'static str,
    pub condition: Option<Condition>,
}

impl Unhook {
    pub const fn always(connection: &'static str) -> Unhook {
        Unhook { connection, condition: None }
    }

    pub const fn when(connection: &'static str, condition: Condition) -> Unhook {
        Unhook { connection, condition: Some(condition) }
    }
}

/// What a part's type gives the Mod Matrix to read and to move, beyond what every instrument has: an oscillator type's
/// names whole, such as `osc1`, a Modulators slot type's each after its slot's name, such as `_rate` after `lfo1`.
#[derive(Clone, Copy, Debug)]
pub struct Offers {
    pub sources: &'static [&'static str],
    pub destinations: &'static [&'static str],
}

impl Offers {
    /// Nothing beyond what every instrument has.
    pub const NOTHING: Offers = Offers { sources: &[], destinations: &[] };
}

impl Part {
    /// One of the part's settings, by its key; None for a key the part has no setting of.
    pub fn setting(&self, key: &str) -> Option<&'static Setting> {
        self.settings.iter().copied().find(|setting| setting.key == key)
    }

    /// The default of one of the part's settings: what it starts on, else the setting's own default.
    pub fn default_of(&self, key: &str) -> Option<Preset> {
        let own = self.starts_on.iter().find(|(name, _)| *name == key);
        own.map(|(_, preset)| *preset).or_else(|| self.setting(key).map(|setting| setting.default))
    }

    /// The part's data after one of its settings takes a value, moved to where the part starts on that value, such as
    /// a delay starting a warm echo when it becomes analog; the data as it is where the value starts nowhere new.
    pub fn started(&self, key: &str, value: Option<&Data>, mut data: Data) -> Data {
        let given = value.and_then(Data::as_str);
        let change =
            self.changes.iter().find(|change| change.key == key && Some(change.value) == given);
        for (name, preset) in change.map_or(&[][..], |change| change.sets) {
            data.set(name, preset.to_data());
        }
        data
    }
}
