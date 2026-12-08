// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Accompaniment generator's settings: its Mode and keys/band style, and its guitar's bar of strokes, accents, cell,
//! strings, capo, tuning, hand and strum. Each getter gives the setting's default where the generator leaves it out.

use llamatron_description::plain::{AsPlain, Plain};
use llamatron_description::refusal::Refusal;
use llamatron_names::file_format::{
    AccompanimentSetting, Approach, ChordColor, SingleNotes, Stroke, StrumDirection, Tuning,
};
use llamatron_names::generator_names;

use crate::file::data::Data;
use crate::objects::generators::GeneratorSettings;
use crate::schema::validation::{time_length, InvalidValue, TimeLength};

/// A guitar's strings, and how many the Accompaniment plays where it names none.
pub const GUITAR_STRINGS: usize = 6;
/// The milliseconds a strum spreads over, the top strings an upstroke catches, the share a stroke fades by and how
/// loose its timing is, where the Accompaniment names none.
const DEFAULT_SPREAD: i64 = 8;
const DEFAULT_UPSTROKE: i64 = 4;
const DEFAULT_FADE: i64 = 20;
const DEFAULT_LOOSE_TIMING: i64 = 10;
/// How long each stroke of the bar lasts where the Accompaniment names none.
const DEFAULT_CELL: &str = "1/8";
/// The bar of strokes, and which of them are accented, where the Accompaniment names none.
const DEFAULT_BAR: &[&str] = &[
    Stroke::DOWN,
    Stroke::NOTHING,
    Stroke::DOWN,
    Stroke::UP,
    Stroke::NOTHING,
    Stroke::UP,
    Stroke::DOWN,
    Stroke::UP,
];
const DEFAULT_ACCENTS: &[bool] = &[true, false, false, false, false, false, true, false];

/// How an Accompaniment plays a clip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccompanimentMode {
    Guitar,
    Strum,
    KeysBand,
}

impl AccompanimentMode {
    pub(crate) fn word(self) -> &'static str {
        match self {
            AccompanimentMode::Guitar => generator_names::GUITAR,
            AccompanimentMode::Strum => generator_names::STRUM,
            AccompanimentMode::KeysBand => generator_names::KEYS_BAND,
        }
    }
}

/// The AccompanimentMode as a page shows and edits it: its word in the file, and only a word one of its values has.
impl AsPlain for AccompanimentMode {
    fn to_plain(&self) -> Plain {
        Plain::Text(self.word().to_string())
    }

    fn from_plain(plain: &Plain) -> Option<AccompanimentMode> {
        let Plain::Text(word) = plain else {
            return None;
        };
        [
            AccompanimentMode::Guitar,
            AccompanimentMode::Strum,
            AccompanimentMode::KeysBand,
        ]
        .into_iter()
        .find(|value| value.word() == word)
    }
}

/// An Accompaniment's settings, through its generator's settings.
pub trait AccompanimentSettings {
    fn own_mode(&self) -> Option<AccompanimentMode>;
    /// How long each stroke lasts, as written; None where it is an eighth.
    fn own_cell(&self) -> Option<String>;
    fn own_strum_direction(&self) -> Option<String>;
    fn set_strum_direction(&mut self, value: Option<String>) -> Result<(), Refusal>;
    fn own_tuning(&self) -> Option<String>;
    fn set_tuning(&mut self, value: Option<String>) -> Result<(), Refusal>;
    fn own_single_notes(&self) -> Option<String>;
    fn set_single_notes(&mut self, value: Option<String>) -> Result<(), Refusal>;
    fn own_color(&self) -> Option<String>;
    fn set_color(&mut self, value: Option<String>) -> Result<(), Refusal>;
    fn own_approach(&self) -> Option<String>;
    fn set_approach(&mut self, value: Option<String>) -> Result<(), Refusal>;
    fn own_position(&self) -> Option<i64>;
    fn set_position(&mut self, value: Option<i64>) -> Result<(), Refusal>;
    fn own_capo(&self) -> Option<i64>;
    fn set_capo(&mut self, value: Option<i64>) -> Result<(), Refusal>;
    fn own_strings(&self) -> Option<i64>;
    fn set_strings(&mut self, value: Option<i64>) -> Result<(), Refusal>;
    fn own_fade(&self) -> Option<i64>;
    fn set_fade(&mut self, value: Option<i64>) -> Result<(), Refusal>;
    fn own_upstroke(&self) -> Option<i64>;
    fn set_upstroke(&mut self, value: Option<i64>) -> Result<(), Refusal>;
    fn own_spread(&self) -> Option<i64>;
    fn own_loose_timing(&self) -> Option<i64>;
    fn own_holds_shape(&self) -> Option<bool>;
    fn own_strikes(&self) -> Option<bool>;
    fn own_lets_ring(&self) -> Option<bool>;
    /// How it plays, a fretted and struck guitar where it says nothing.
    fn mode(&self) -> AccompanimentMode;
    /// Its keys/band style, as written; None where it names none.
    fn style_word(&self) -> Option<String>;
    /// Its guitar's bar of strokes, by name.
    fn bar(&self) -> Vec<String>;
    /// Its guitar's bar of strokes as written; None where it writes none.
    fn own_bar(&self) -> Option<Vec<String>>;
    /// Which of the bar's strokes are accented, one for each stroke.
    fn accents(&self) -> Vec<bool>;
    /// How long each stroke lasts, or why it cannot be read.
    fn cell(&self) -> Result<TimeLength, InvalidValue>;
    fn strings(&self) -> i64;
    fn capo(&self) -> i64;
    fn tuning(&self) -> String;
    /// How many milliseconds a strum spreads over.
    fn spread(&self) -> i64;
    /// How many top strings an upstroke catches, nothing for every string.
    fn upstroke(&self) -> i64;
    fn fade(&self) -> i64;
    fn loose_timing(&self) -> i64;
    /// Whether the guitar holds the chord's shape, yes unless it says not.
    fn holds_shape(&self) -> bool;
    fn position(&self) -> i64;
    fn single_notes(&self) -> String;
    fn color(&self) -> String;
    fn approach(&self) -> String;
    /// Whether the guitar strikes its bar of strokes, yes unless it says not.
    fn strikes(&self) -> bool;
    fn lets_ring(&self) -> bool;
    /// The way a strum runs across the strings, by the beat where it names none.
    fn strum_direction(&self) -> String;
    fn set_mode(&mut self, mode: Option<AccompanimentMode>) -> Result<(), Refusal>;
    fn set_style_word(&mut self, style: Option<String>) -> Result<(), Refusal>;
    fn set_holds_shape(&mut self, holds: Option<bool>) -> Result<(), Refusal>;
    fn set_strikes(&mut self, strikes: Option<bool>) -> Result<(), Refusal>;
    fn set_bar(&mut self, strokes: Option<Vec<String>>) -> Result<(), Refusal>;
    /// Stores which of the bar's strokes are accented, one for each stroke.
    fn set_bar_accents(&mut self, accents: Option<Vec<bool>>) -> Result<(), Refusal>;
    /// Stores how long each stroke lasts, written as the file writes a length, such as 1/8.
    fn set_cell(&mut self, length: Option<String>) -> Result<(), Refusal>;
    fn set_lets_ring(&mut self, rings: Option<bool>) -> Result<(), Refusal>;
    fn set_spread(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal>;
    fn set_loose_timing(&mut self, looseness: Option<i64>) -> Result<(), Refusal>;
}

/// A setting's value, where the Accompaniment writes one.
fn written<'s>(settings: &'s GeneratorSettings, name: &str) -> Option<&'s Data> {
    settings.stored_value(name).filter(|value| !value.is_null())
}

/// A setting's text, else a default where the Accompaniment writes none or writes it empty.
fn text_or(settings: &GeneratorSettings, name: &str, default: &str) -> String {
    settings
        .written_text(name)
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| default.to_string())
}

/// A setting's whole number, else a default.
fn whole_or(settings: &GeneratorSettings, name: &str, default: i64) -> i64 {
    written(settings, name)
        .and_then(Data::as_i64)
        .unwrap_or(default)
}

/// The bar of strokes the Accompaniment writes, where it writes one that is not empty.
fn written_bar(settings: &GeneratorSettings) -> Option<&[Data]> {
    written(settings, AccompanimentSetting::BAR)
        .and_then(Data::as_list)
        .filter(|bar| !bar.is_empty())
}

impl AccompanimentSettings for GeneratorSettings {
    fn own_mode(&self) -> Option<AccompanimentMode> {
        let word = self.written_text(AccompanimentSetting::MODE)?;
        AccompanimentMode::from_plain(&Plain::Text(word))
    }

    fn own_cell(&self) -> Option<String> {
        self.written_text(AccompanimentSetting::CELL)
    }

    fn own_strum_direction(&self) -> Option<String> {
        self.written_text(AccompanimentSetting::DIRECTION)
    }

    fn set_strum_direction(&mut self, value: Option<String>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::DIRECTION, Data::optional_text(value))
    }

    fn own_tuning(&self) -> Option<String> {
        self.written_text(AccompanimentSetting::TUNING)
    }

    fn set_tuning(&mut self, value: Option<String>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::TUNING, Data::optional_text(value))
    }

    fn own_single_notes(&self) -> Option<String> {
        self.written_text(AccompanimentSetting::SINGLE_NOTES)
    }

    fn set_single_notes(&mut self, value: Option<String>) -> Result<(), Refusal> {
        self.put(
            AccompanimentSetting::SINGLE_NOTES,
            Data::optional_text(value),
        )
    }

    fn own_color(&self) -> Option<String> {
        self.written_text(AccompanimentSetting::COLOR)
    }

    fn set_color(&mut self, value: Option<String>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::COLOR, Data::optional_text(value))
    }

    fn own_approach(&self) -> Option<String> {
        self.written_text(AccompanimentSetting::APPROACH)
    }

    fn set_approach(&mut self, value: Option<String>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::APPROACH, Data::optional_text(value))
    }

    fn own_position(&self) -> Option<i64> {
        written(self, AccompanimentSetting::POSITION).and_then(Data::as_i64)
    }

    fn set_position(&mut self, value: Option<i64>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::POSITION, Data::optional_whole(value))
    }

    fn own_capo(&self) -> Option<i64> {
        written(self, AccompanimentSetting::CAPO).and_then(Data::as_i64)
    }

    fn set_capo(&mut self, value: Option<i64>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::CAPO, Data::optional_whole(value))
    }

    fn own_strings(&self) -> Option<i64> {
        written(self, AccompanimentSetting::STRINGS).and_then(Data::as_i64)
    }

    fn set_strings(&mut self, value: Option<i64>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::STRINGS, Data::optional_whole(value))
    }

    fn own_fade(&self) -> Option<i64> {
        written(self, AccompanimentSetting::FADE).and_then(Data::as_i64)
    }

    fn set_fade(&mut self, value: Option<i64>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::FADE, Data::optional_whole(value))
    }

    fn own_upstroke(&self) -> Option<i64> {
        written(self, AccompanimentSetting::UPSTROKE).and_then(Data::as_i64)
    }

    fn set_upstroke(&mut self, value: Option<i64>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::UPSTROKE, Data::optional_whole(value))
    }

    fn own_spread(&self) -> Option<i64> {
        written(self, AccompanimentSetting::SPREAD).and_then(Data::as_i64)
    }

    fn own_loose_timing(&self) -> Option<i64> {
        written(self, AccompanimentSetting::LOOSE_TIMING).and_then(Data::as_i64)
    }

    fn own_holds_shape(&self) -> Option<bool> {
        written(self, AccompanimentSetting::SHAPE).map(Data::is_true)
    }

    fn own_strikes(&self) -> Option<bool> {
        written(self, AccompanimentSetting::STROKES).map(Data::is_true)
    }

    fn own_lets_ring(&self) -> Option<bool> {
        written(self, AccompanimentSetting::LET_RING).map(Data::is_true)
    }

    fn mode(&self) -> AccompanimentMode {
        match self.written_text(AccompanimentSetting::MODE).as_deref() {
            Some(generator_names::KEYS_BAND) => AccompanimentMode::KeysBand,
            Some(generator_names::STRUM) => AccompanimentMode::Strum,
            _ => AccompanimentMode::Guitar,
        }
    }

    fn style_word(&self) -> Option<String> {
        self.written_text(AccompanimentSetting::STYLE)
    }

    fn bar(&self) -> Vec<String> {
        match written_bar(self) {
            Some(bar) => bar.iter().map(Data::as_written).collect(),
            None => DEFAULT_BAR
                .iter()
                .map(|stroke| stroke.to_string())
                .collect(),
        }
    }

    fn own_bar(&self) -> Option<Vec<String>> {
        let bar = written(self, AccompanimentSetting::BAR).and_then(Data::as_list)?;
        Some(bar.iter().map(Data::as_written).collect())
    }

    fn accents(&self) -> Vec<bool> {
        let accents = written(self, AccompanimentSetting::ACCENTS);
        if written_bar(self).is_none() && accents.is_none() {
            return DEFAULT_ACCENTS.to_vec();
        }
        let listed: Vec<bool> = accents
            .and_then(Data::as_list)
            .unwrap_or(&[])
            .iter()
            .map(Data::is_true)
            .collect();
        (0..self.bar().len())
            .map(|place| listed.get(place).is_some_and(|accented| *accented))
            .collect()
    }

    fn cell(&self) -> Result<TimeLength, InvalidValue> {
        let cell = written(self, AccompanimentSetting::CELL)
            .filter(|cell| cell.as_str() != Some(""))
            .cloned()
            .unwrap_or(Data::text(DEFAULT_CELL));
        time_length(&cell)
    }

    fn strings(&self) -> i64 {
        whole_or(self, AccompanimentSetting::STRINGS, GUITAR_STRINGS as i64)
    }

    fn capo(&self) -> i64 {
        whole_or(self, AccompanimentSetting::CAPO, 0)
    }

    fn tuning(&self) -> String {
        text_or(self, AccompanimentSetting::TUNING, Tuning::STANDARD)
    }

    fn spread(&self) -> i64 {
        whole_or(self, AccompanimentSetting::SPREAD, DEFAULT_SPREAD)
    }

    fn upstroke(&self) -> i64 {
        whole_or(self, AccompanimentSetting::UPSTROKE, DEFAULT_UPSTROKE)
    }

    fn fade(&self) -> i64 {
        whole_or(self, AccompanimentSetting::FADE, DEFAULT_FADE)
    }

    fn loose_timing(&self) -> i64 {
        whole_or(
            self,
            AccompanimentSetting::LOOSE_TIMING,
            DEFAULT_LOOSE_TIMING,
        )
    }

    fn holds_shape(&self) -> bool {
        written(self, AccompanimentSetting::SHAPE) != Some(&Data::Bool(false))
    }

    fn position(&self) -> i64 {
        whole_or(self, AccompanimentSetting::POSITION, 0)
    }

    fn single_notes(&self) -> String {
        text_or(self, AccompanimentSetting::SINGLE_NOTES, SingleNotes::LEAVE)
    }

    fn color(&self) -> String {
        text_or(self, AccompanimentSetting::COLOR, ChordColor::AS_WRITTEN)
    }

    fn approach(&self) -> String {
        text_or(self, AccompanimentSetting::APPROACH, Approach::OFF)
    }

    fn strikes(&self) -> bool {
        written(self, AccompanimentSetting::STROKES) != Some(&Data::Bool(false))
    }

    fn lets_ring(&self) -> bool {
        written(self, AccompanimentSetting::LET_RING).is_some_and(Data::is_true)
    }

    fn strum_direction(&self) -> String {
        text_or(
            self,
            AccompanimentSetting::DIRECTION,
            StrumDirection::BY_THE_BEAT,
        )
    }

    fn set_mode(&mut self, mode: Option<AccompanimentMode>) -> Result<(), Refusal> {
        let word = mode.map(|mode| Data::text(mode.word()));
        self.put(AccompanimentSetting::MODE, word)
    }

    fn set_style_word(&mut self, style: Option<String>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::STYLE, Data::optional_text(style))
    }

    fn set_holds_shape(&mut self, holds: Option<bool>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::SHAPE, holds.map(Data::Bool))
    }

    fn set_strikes(&mut self, strikes: Option<bool>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::STROKES, strikes.map(Data::Bool))
    }

    fn set_bar(&mut self, strokes: Option<Vec<String>>) -> Result<(), Refusal> {
        let listed =
            strokes.map(|strokes| Data::List(strokes.into_iter().map(Data::Text).collect()));
        self.put(AccompanimentSetting::BAR, listed)
    }

    fn set_bar_accents(&mut self, accents: Option<Vec<bool>>) -> Result<(), Refusal> {
        let listed =
            accents.map(|accents| Data::List(accents.into_iter().map(Data::Bool).collect()));
        self.put(AccompanimentSetting::ACCENTS, listed)
    }

    fn set_cell(&mut self, length: Option<String>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::CELL, Data::optional_text(length))
    }

    fn set_lets_ring(&mut self, rings: Option<bool>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::LET_RING, rings.map(Data::Bool))
    }

    fn set_spread(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.put(
            AccompanimentSetting::SPREAD,
            Data::optional_whole(milliseconds),
        )
    }

    fn set_loose_timing(&mut self, looseness: Option<i64>) -> Result<(), Refusal> {
        self.put(
            AccompanimentSetting::LOOSE_TIMING,
            Data::optional_whole(looseness),
        )
    }
}
