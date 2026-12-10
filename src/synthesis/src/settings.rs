// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A part's settings as its object holds them, written once for every part: each a whole number, a switch or a choice,
//! stored or left out, read from the set's data (a value that cannot be read playing the default), checked against its
//! description's limits, written back with a value held at its default left out, and described as a row of the part's
//! page from its description.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::{Allowed, Choice};
use llamatron_core::editing::control::{Control as Hint, Gauge, Strides};
use llamatron_core::editing::format::{Format, MeasureKind};
use llamatron_core::editing::plain::AsPlain;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::Row;
use llamatron_core::editing::shown::Shown;
use llamatron_core::editing::value::Value;
use llamatron_core::editing::word::Word;
use llamatron_midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_strings::shown::listed;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named, synths};

use crate::synth::speeds as lfo_speed;
use crate::{Control, Part, Preset, Setting, Unit, FULL_PERCENT};

/// A part's settings as data: each setting's key and value, in the description's order.
pub type Written = Vec<(&'static str, Data)>;

impl Setting {
    /// The whole number the setting starts on.
    pub fn whole_default(&self) -> i64 {
        self.default.whole().unwrap_or_default()
    }

    /// Whether the setting starts on.
    pub fn flag_default(&self) -> bool {
        self.default == Preset::Flag(true)
    }

    /// The lowest and highest whole number the setting takes; None for a setting that is not a range of numbers.
    pub fn limits(&self) -> Option<(i64, i64)> {
        match self.control {
            Control::Number { lowest, highest }
            | Control::Bounded { lowest, highest, .. }
            | Control::Gauge { lowest, highest, .. }
            | Control::Milliseconds { lowest, highest }
            | Control::Scaled { lowest, highest, .. } => Some((lowest, highest)),
            Control::Zoned { highest, .. }
            | Control::TimeOrOff { highest, .. }
            | Control::SidTime { highest, .. } => Some((0, highest)),
            Control::Rate { .. } => Some((0, lfo_speed::MOST_PERCENT as i64)),
            Control::NarrowPercent { .. } => Some((0, FULL_PERCENT)),
            Control::Gauges { highest, .. } => Some((0, highest)),
            Control::Note => Some((MIN_MIDI_NUMBER, MAX_MIDI_NUMBER)),
            Control::Shelf { most, steps_a_decibel } => {
                Some((-most * steps_a_decibel, most * steps_a_decibel))
            }
            _ => None,
        }
    }

    /// The numbers the setting offers one of, where it is a choice among numbers.
    fn steps(&self) -> Option<&'static [i64]> {
        match self.control {
            Control::Steps { values, .. } => Some(values),
            _ => None,
        }
    }

    /// The words the setting offers one of, where it is a choice among words.
    fn words(&self) -> &'static [&'static str] {
        match self.control {
            Control::Choice { choices, .. } | Control::Named { choices, .. } => choices,
            _ => &[],
        }
    }

    /// A whole number the setting takes, or the refusal of one past its limits or not among its steps.
    pub(crate) fn checked_whole(&self, value: i64) -> Result<i64, Refusal> {
        if let Some(steps) = self.steps() {
            let written: Vec<String> = steps.iter().map(i64::to_string).collect();
            return steps.contains(&value).then_some(value).ok_or_else(|| {
                self.refusal(errors::ERR_NOT_A_CHOICE, &listed(&written), value.into())
            });
        }
        let Some((lowest, highest)) = self.limits() else {
            return Ok(value);
        };
        if (lowest..=highest).contains(&value) {
            return Ok(value);
        }
        let words = [
            (fill::NAME, self.key.into()),
            (fill::LOWEST, lowest.into()),
            (fill::HIGHEST, highest.into()),
            (fill::VALUE, value.into()),
        ];
        Err(Refusal::new(named(errors::ERR_BAD_VALUE, &words)))
    }

    /// Every word the setting offers: its choices, or its divisions of the beat by name.
    fn offered_words(&self) -> Vec<&'static str> {
        match self.control {
            Control::Division { divisions, .. } => {
                divisions.iter().map(|(name, _)| *name).collect()
            }
            _ => self.words().to_vec(),
        }
    }

    /// The setting's own copy of a word it offers; None for a word it does not.
    fn offered_word(&self, word: &str) -> Option<&'static str> {
        self.offered_words().into_iter().find(|offered| *offered == word)
    }

    /// A word the setting offers, or the refusal of one it does not.
    fn checked_word(&self, word: &str) -> Result<(), Refusal> {
        let offered = self.offered_words();
        if offered.contains(&word) {
            return Ok(());
        }
        Err(self.refusal(errors::ERR_NOT_A_CHOICE, &listed(&offered), word.into()))
    }

    /// The value of a closed set a word names, where the setting offers it, or the refusal of a word it does not
    /// offer; None for no word.
    fn chosen<W: Word>(&self, word: Option<String>) -> Result<Option<W>, Refusal> {
        let Some(word) = word else {
            return Ok(None);
        };
        self.checked_word(&word)?;
        Ok(W::from_word(&word))
    }

    fn refusal(&self, template: &str, choices: &str, value: llamatron_strings::Value) -> Refusal {
        let words =
            [(fill::NAME, self.key.into()), (fill::CHOICES, choices.into()), (fill::VALUE, value)];
        Refusal::new(named(template, &words))
    }

    /// The values the setting allows, as its page offers them.
    fn allowed<O>(&self) -> Allowed<O, ()> {
        if let Some((lowest, highest)) = self.limits() {
            return Allowed::Between(lowest, highest);
        }
        match self.control {
            Control::Choice { choices, names } => {
                let named = choices.iter().zip(names.iter());
                Allowed::Listed(
                    named
                        .map(|(word, name)| Choice {
                            value: word.to_string().to_plain(),
                            shown: name.to_string(),
                        })
                        .collect(),
                )
            }
            Control::Steps { values, format } => Allowed::Listed(
                values
                    .iter()
                    .map(|number| Choice { value: number.to_plain(), shown: format.shown(*number) })
                    .collect(),
            ),
            Control::Named { choices, shown } => Allowed::Listed(named_choices(choices, shown)),
            Control::Division { divisions, shown } => {
                let words: Vec<&str> = divisions.iter().map(|(word, _)| *word).collect();
                Allowed::Listed(named_choices(&words, shown))
            }
            Control::Toggle => Allowed::YesOrNo,
            _ => Allowed::Text,
        }
    }

    /// The control that suits the setting on its page.
    fn hint(&self) -> Hint {
        match self.control {
            Control::Gauge { unit, .. } => {
                Hint::Gauge(Gauge { growth: unit.growth(), strides: unit.strides() })
            }
            Control::Bounded { unit, .. } | Control::Scaled { unit, .. } => {
                Hint::Gauge(Gauge::even(bounded_strides(unit)))
            }
            Control::TimeOrOff { .. } | Control::Milliseconds { .. } => {
                let time = Unit::Milliseconds;
                Hint::Gauge(Gauge { growth: time.growth(), strides: time.strides() })
            }
            Control::Zoned { .. }
            | Control::Rate { .. }
            | Control::Gauges { .. }
            | Control::Number { .. }
            | Control::Shelf { .. } => Hint::Gauge(Gauge::even(Strides::ONES)),
            Control::NarrowPercent { .. } => Hint::Gauge(Gauge::even(Strides::PERCENT)),
            Control::Choice { .. }
            | Control::Named { .. }
            | Control::Division { .. }
            | Control::Steps { .. } => Hint::Chosen,
            Control::Toggle => Hint::Toggle,
            Control::Arpeggio => Hint::Prompted,
            _ => Hint::Stepped,
        }
    }

    /// How the setting's page shows its number.
    fn format(&self) -> Format {
        match self.control {
            Control::Gauge { unit, .. } => {
                Format::filled(unit.template(), fill::NUMBER).divided_by(unit.divisor())
            }
            Control::Bounded { unit, zero, .. } => {
                Format::filled(unit, fill::NUMBER).with_zero(zero)
            }
            Control::Scaled { unit, divisor, .. } => {
                Format::filled(unit, fill::NUMBER).divided_by(divisor)
            }
            Control::TimeOrOff { off, .. } => {
                Format::filled(Unit::Milliseconds.template(), fill::NUMBER).with_zero(Some(off))
            }
            Control::Milliseconds { .. } => {
                let time = Unit::Milliseconds;
                Format::filled(time.template(), fill::NUMBER).divided_by(time.divisor())
            }
            Control::Number { .. } => Format::filled(synths::MSG_NUMBER_SHOWN, fill::NUMBER),
            Control::NarrowPercent { .. } => {
                Format::filled(synths::MSG_SOUND_PERCENT_SHOWN, fill::NUMBER)
            }
            Control::Shelf { steps_a_decibel, .. } => {
                let decibels = if steps_a_decibel == 1 {
                    synths::MSG_DB_SHOWN
                } else {
                    synths::MSG_TENTHS_DB_SHOWN
                };
                Format::filled(decibels, fill::NUMBER).divided_by(steps_a_decibel).with_plus_sign()
            }
            Control::Zoned { zones, .. } => Format::zoned(zones, fill::NUMBER),
            Control::Rate { .. } => Format::filled(synths::MSG_LFO_RATE_SHOWN, fill::PERCENT)
                .measured(fill::HERTZ, MeasureKind::Hertz),
            Control::SidTime { milliseconds, .. } => {
                Format::filled(synths::MSG_SID_RATE_SHOWN, fill::NUMBER)
                    .measured(fill::MILLISECONDS, MeasureKind::Listed(milliseconds))
            }
            _ => Format::plain(),
        }
    }

    /// The setting's row, with its value, as the description says it is shown.
    pub fn row<O>(&'static self, value: Value<O>) -> Row<O, ()> {
        Row {
            label: self.label,
            short_label: self.shown,
            setting: Some(self.key),
            line: None,
            number: None,
            value,
            allowed: self.allowed(),
            control: self.hint(),
            format: self.format(),
            measured: None,
            prompt: None,
            shown: Shown::Always,
            locked: None,
            above: None,
        }
    }
}

/// Words offered as choices, each shown by the name its table gives it, or by itself where the table names it not.
fn named_choices(words: &[&str], shown: &[(&str, &str)]) -> Vec<Choice> {
    words
        .iter()
        .map(|word| Choice { value: word.to_string().to_plain(), shown: name_in(shown, word) })
        .collect()
}

/// The name a table gives a word, or the word itself where the table names it not.
fn name_in(shown: &[(&str, &str)], word: &str) -> String {
    shown.iter().find(|(named, _)| *named == word).map_or(word, |(_, name)| name).to_string()
}

/// How a gauge of a bounded number steps: a percentage, signed or not, by fives, and anything else by ones.
pub fn bounded_strides(unit: &str) -> Strides {
    let percentages = [synths::MSG_SOUND_PERCENT_SHOWN, synths::MSG_SIGNED_PERCENT_SHOWN];
    if percentages.contains(&unit) {
        Strides::PERCENT
    } else {
        Strides::ONES
    }
}

/// A whole-number setting as its object holds it: what the data stores, if anything, and the description that gives
/// its default and limits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Whole {
    setting: &'static Setting,
    own: Option<i64>,
    /// What a part starts the setting on, where the part names its own start for it.
    start: Option<i64>,
}

impl Whole {
    /// The setting as the data holds it; nothing where it is left out or not a whole number.
    pub fn read(setting: &'static Setting, data: &Data) -> Whole {
        Whole { setting, own: data.get(setting.key).and_then(Data::as_i64), start: None }
    }

    /// The setting of a part as the data holds it, starting where the part starts it, such as an effect's own Mix.
    pub fn read_in(part: &Part, setting: &'static Setting, data: &Data) -> Whole {
        let start = part.starts_on.iter().find(|(key, _)| *key == setting.key);
        Whole { start: start.and_then(|(_, preset)| preset.whole()), ..Whole::read(setting, data) }
    }

    pub fn own(&self) -> Option<i64> {
        self.own
    }

    /// What the setting plays where the object holds nothing: its part's start, else its default.
    fn starting(&self) -> i64 {
        self.start.unwrap_or_else(|| self.setting.whole_default())
    }

    /// What the object holds, else what the setting starts on.
    pub fn played(&self) -> i64 {
        self.own.unwrap_or_else(|| self.starting())
    }

    /// Stores a number, refused past the setting's limits; None leaves the setting out.
    pub fn set(&mut self, value: Option<i64>) -> Result<(), Refusal> {
        self.own = value.map(|value| self.setting.checked_whole(value)).transpose()?;
        Ok(())
    }

    /// The number as the sound reads it: what it plays, divided as its description's `Read` says, such as a time in
    /// milliseconds read in seconds or a percentage read as a share.
    pub fn as_read(&self) -> f64 {
        let played = self.played() as f64;
        self.setting.read.divisor().map_or(played, |divisor| played / divisor)
    }

    /// The setting's default as the sound reads it, whatever the object holds, as a setting a part ignores in some
    /// state plays.
    pub fn default_as_read(&self) -> f64 {
        Whole { own: None, ..*self }.as_read()
    }

    /// Adds the setting to the data where the object holds anything but what it starts on.
    pub fn write(&self, written: &mut Written) {
        let held = self.own.filter(|own| *own != self.starting());
        written.extend(held.map(|own| (self.setting.key, Data::whole(own))));
    }

    /// The setting's row, reading it in the object through `get` and storing it through the object's setter.
    pub fn row<O: 'static>(
        &self,
        get: impl Fn(&O) -> &Whole + Clone + 'static,
        set: impl Fn(&mut O, Option<i64>) -> Result<(), Refusal> + 'static,
    ) -> Row<O, ()> {
        let played = get.clone();
        let value = Value::of(
            move |object: &O| get(object).own(),
            set,
            move |object: &O| played(object).played(),
        );
        self.setting.row(value)
    }
}

/// A switch as its object holds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flag {
    setting: &'static Setting,
    own: Option<bool>,
}

impl Flag {
    /// The setting as the data holds it; nothing where it is left out or not true or false.
    pub fn read(setting: &'static Setting, data: &Data) -> Flag {
        Flag { setting, own: data.get(setting.key).and_then(Data::as_bool) }
    }

    pub fn own(&self) -> Option<bool> {
        self.own
    }

    /// What the object holds, else the setting's default.
    pub fn played(&self) -> bool {
        self.own.unwrap_or_else(|| self.setting.flag_default())
    }

    /// Stores whether the switch is on; None leaves it out.
    pub fn set(&mut self, value: Option<bool>) {
        self.own = value;
    }

    /// Adds the setting to the data where the object holds anything but its default.
    pub fn write(&self, written: &mut Written) {
        let held = self.own.filter(|own| *own != self.setting.flag_default());
        written.extend(held.map(|own| (self.setting.key, Data::Bool(own))));
    }

    /// The setting's row, reading it in the object through `get` and storing it through the object's setter.
    pub fn row<O: 'static>(
        &self,
        get: impl Fn(&O) -> &Flag + Clone + 'static,
        set: impl Fn(&mut O, Option<bool>) + 'static,
    ) -> Row<O, ()> {
        let played = get.clone();
        let value = Value::of(
            move |object: &O| get(object).own(),
            move |object: &mut O, on| {
                set(object, on);
                Ok(())
            },
            move |object: &O| played(object).played(),
        );
        self.setting.row(value)
    }
}

/// A choice among the values of a closed set, as its object holds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chosen<W: Word> {
    setting: &'static Setting,
    own: Option<W>,
}

impl<W: Word> Chosen<W> {
    /// The setting as the data holds it; nothing where it is left out or holds a word the setting does not offer.
    pub fn read(setting: &'static Setting, data: &Data) -> Chosen<W> {
        let word = data.get(setting.key).and_then(Data::as_str);
        let offered = word.filter(|word| setting.words().contains(word));
        Chosen { setting, own: offered.and_then(W::from_word) }
    }

    pub fn own(&self) -> Option<W> {
        self.own
    }

    /// What the object holds, else the setting's default.
    pub fn played(&self) -> W {
        let default = self.setting.default.text().and_then(W::from_word);
        self.own.or(default).unwrap_or(W::ALL[0])
    }

    /// Stores a value, refused where the setting does not offer it; None leaves the setting out.
    pub fn set(&mut self, value: Option<W>) -> Result<(), Refusal> {
        if let Some(value) = value {
            self.setting.checked_word(value.word())?;
        }
        self.own = value;
        Ok(())
    }

    /// Adds the setting to the data where the object holds anything but its default.
    pub fn write(&self, written: &mut Written) {
        let default = self.setting.default.text();
        let held = self.own.map(W::word).filter(|word| Some(*word) != default);
        written.extend(held.map(|word| (self.setting.key, Data::text(word))));
    }

    /// The setting's row, its values by their words, reading it in the object through `get` and storing it through the
    /// object's setter.
    pub fn row<O: 'static>(
        &self,
        get: impl Fn(&O) -> &Chosen<W> + Clone + 'static,
        set: impl Fn(&mut O, Option<W>) -> Result<(), Refusal> + 'static,
    ) -> Row<O, ()> {
        let played = get.clone();
        let setting = self.setting;
        let value = Value::of(
            move |object: &O| get(object).own().map(|value| value.word().to_string()),
            move |object: &mut O, word: Option<String>| set(object, setting.chosen(word)?),
            move |object: &O| played(object).played().word().to_string(),
        );
        self.setting.row(value)
    }
}

/// A choice among the words of a table its setting offers, as its object holds it, for a table whose entries carry
/// more than a word, which the sound looks up by its word, such as an LFO's Speeds with their spans of hertz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listed {
    setting: &'static Setting,
    own: Option<&'static str>,
}

impl Listed {
    /// The setting as the data holds it; nothing where it is left out or holds a word the setting does not offer.
    pub fn read(setting: &'static Setting, data: &Data) -> Listed {
        let word = data.get(setting.key).and_then(Data::as_str);
        Listed { setting, own: word.and_then(|word| setting.offered_word(word)) }
    }

    pub fn own(&self) -> Option<&'static str> {
        self.own
    }

    /// What the object holds, else the setting's default.
    pub fn played(&self) -> &'static str {
        self.own.or(self.setting.default.text()).unwrap_or_default()
    }

    /// Stores a word, refused where the setting does not offer it; None leaves the setting out.
    pub fn set(&mut self, word: Option<&str>) -> Result<(), Refusal> {
        let Some(word) = word else {
            self.own = None;
            return Ok(());
        };
        self.setting.checked_word(word)?;
        self.own = self.setting.offered_word(word);
        Ok(())
    }

    /// Adds the setting to the data where the object holds anything but its default.
    pub fn write(&self, written: &mut Written) {
        let held = self.own.filter(|word| Some(*word) != self.setting.default.text());
        written.extend(held.map(|word| (self.setting.key, Data::text(word))));
    }

    /// The setting's row, its values by their words, reading it in the object through `get` and storing it through the
    /// object's setter.
    pub fn row<O: 'static>(
        &self,
        get: impl Fn(&O) -> &Listed + Clone + 'static,
        set: impl Fn(&mut O, Option<&str>) -> Result<(), Refusal> + 'static,
    ) -> Row<O, ()> {
        let played = get.clone();
        let value = Value::of(
            move |object: &O| get(object).own().map(str::to_string),
            move |object: &mut O, word: Option<String>| set(object, word.as_deref()),
            move |object: &O| played(object).played().to_string(),
        );
        self.setting.row(value)
    }
}

/// The part's data: its type's word first, then each setting it writes.
pub fn part_data(kind: &'static str, written: Written) -> Data {
    let mut pairs = vec![(crate::constants::spec::TYPE, Data::text(kind))];
    pairs.extend(written);
    Data::map_of(pairs)
}
