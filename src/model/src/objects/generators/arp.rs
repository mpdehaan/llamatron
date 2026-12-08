// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Arp generator's settings: the step each note lasts, the order it plays a chord's notes in, how many octaves it
//! climbs and when, and the offsets that move each note along the scale. Each getter gives the setting's default where
//! the generator leaves it out.

use llamatron_description::refusal::Refusal;
use llamatron_names::file_format::{ChipDirection, Direction, StrumDirection};
use llamatron_names::generator_names;

use crate::file::data::Data;
use crate::objects::named::GeneratorSettings;
use crate::schema::validation::{time_length, TimeLength};

/// How many octaves an Arp climbs where it names none.
const DEFAULT_OCTAVE_RANGE: i64 = 1;

/// The order an Arp plays a chord's notes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArpOrder {
    Up,
    Down,
    UpDown,
    DownUp,
    Random,
}

impl ArpOrder {
    /// The order a word of the file names; random for any word no other order has.
    fn of_word(word: &str) -> ArpOrder {
        match word {
            ChipDirection::UP => ArpOrder::Up,
            ChipDirection::DOWN => ArpOrder::Down,
            generator_names::UP_DOWN => ArpOrder::UpDown,
            StrumDirection::DOWN_UP => ArpOrder::DownUp,
            _ => ArpOrder::Random,
        }
    }

    fn word(self) -> &'static str {
        match self {
            ArpOrder::Up => ChipDirection::UP,
            ArpOrder::Down => ChipDirection::DOWN,
            ArpOrder::UpDown => generator_names::UP_DOWN,
            ArpOrder::DownUp => StrumDirection::DOWN_UP,
            ArpOrder::Random => Direction::RANDOM,
        }
    }
}

/// When an Arp climbs to its next octave: after the whole chord, or after each note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OctaveJump {
    AfterChord,
    AfterEachNote,
}

impl OctaveJump {
    /// The jump a word of the file names; after the chord for any word but after each note.
    fn of_word(word: &str) -> OctaveJump {
        match word {
            generator_names::AFTER_EACH_NOTE => OctaveJump::AfterEachNote,
            _ => OctaveJump::AfterChord,
        }
    }

    fn word(self) -> &'static str {
        match self {
            OctaveJump::AfterChord => generator_names::AFTER_CHORD,
            OctaveJump::AfterEachNote => generator_names::AFTER_EACH_NOTE,
        }
    }
}

/// An Arp's settings, through its generator's settings.
pub trait ArpSettings {
    /// The step each note lasts; None where the Arp plays its clip's pattern's step.
    fn step(&self) -> Option<TimeLength>;
    /// The order it plays a chord's notes in; None where the Arp leaves it out.
    fn own_order(&self) -> Option<ArpOrder>;
    fn order(&self) -> ArpOrder;
    fn set_order(&mut self, order: Option<ArpOrder>) -> Result<(), Refusal>;
    /// How many octaves it climbs; None where the Arp leaves it out.
    fn own_octave_range(&self) -> Option<i64>;
    fn octave_range(&self) -> i64;
    fn set_octave_range(&mut self, range: Option<i64>) -> Result<(), Refusal>;
    /// When it climbs to its next octave; None where the Arp leaves it out.
    fn own_octave_jump(&self) -> Option<OctaveJump>;
    fn octave_jump(&self) -> OctaveJump;
    fn set_octave_jump(&mut self, jump: Option<OctaveJump>) -> Result<(), Refusal>;
    /// The offsets that move each note along the scale, a silent one a rest; None where it has none.
    fn offsets(&self) -> Option<Vec<Option<i64>>>;
}

impl ArpSettings for GeneratorSettings {
    fn step(&self) -> Option<TimeLength> {
        let written = self.stored_value(generator_names::STEP)?;
        if written.is_null() {
            return None;
        }
        time_length(written).ok()
    }

    fn own_order(&self) -> Option<ArpOrder> {
        self.written_text(generator_names::ORDER)
            .map(|word| ArpOrder::of_word(&word))
    }

    fn order(&self) -> ArpOrder {
        self.own_order().unwrap_or(ArpOrder::Up)
    }

    fn set_order(&mut self, order: Option<ArpOrder>) -> Result<(), Refusal> {
        let word = order.map(|order| Data::text(order.word()));
        self.put(generator_names::ORDER, word)
    }

    fn own_octave_range(&self) -> Option<i64> {
        self.stored_value(generator_names::OCTAVE_RANGE)
            .and_then(Data::as_i64)
    }

    fn octave_range(&self) -> i64 {
        self.own_octave_range().unwrap_or(DEFAULT_OCTAVE_RANGE)
    }

    fn set_octave_range(&mut self, range: Option<i64>) -> Result<(), Refusal> {
        self.put(generator_names::OCTAVE_RANGE, Data::optional_whole(range))
    }

    fn own_octave_jump(&self) -> Option<OctaveJump> {
        self.written_text(generator_names::OCTAVE_JUMP)
            .map(|word| OctaveJump::of_word(&word))
    }

    fn octave_jump(&self) -> OctaveJump {
        self.own_octave_jump().unwrap_or(OctaveJump::AfterChord)
    }

    fn set_octave_jump(&mut self, jump: Option<OctaveJump>) -> Result<(), Refusal> {
        let word = jump.map(|jump| Data::text(jump.word()));
        self.put(generator_names::OCTAVE_JUMP, word)
    }

    fn offsets(&self) -> Option<Vec<Option<i64>>> {
        let written = self.stored_value(generator_names::OFFSETS)?;
        if written.is_null() {
            return None;
        }
        let offsets = written.as_list()?;
        Some(offsets.iter().map(Data::as_i64).collect())
    }
}
