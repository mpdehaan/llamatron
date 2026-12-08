// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Arp generator's settings: the step each note lasts, the order it plays a chord's notes in, how many octaves it
//! climbs and when, and the offsets that move each note along the scale. Each getter gives the setting's default where
//! the generator leaves it out.

use llamatron_description::plain::{AsPlain, Plain};
use llamatron_description::refusal::Refusal;
use llamatron_names::file_format::{ChipDirection, Direction, StrumDirection};
use llamatron_names::generator_names;
use llamatron_strings::generator_texts::arp;

use crate::file::data::Data;
use crate::objects::generators::GeneratorSettings;
use crate::objects::named_choice::NamedChoice;
use crate::schema::validation::{time_length, TimeLength};

/// One step's offset as the file writes it: its number, or nothing for a step left where it is.
fn offset_data(offset: Option<i64>) -> Data {
    offset.map_or(Data::Null, Data::whole)
}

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
}

/// The ArpOrder as a page shows and edits it: its word in the file, and only a word one of its values has.
impl AsPlain for ArpOrder {
    fn to_plain(&self) -> Plain {
        Plain::Text(self.word().to_string())
    }

    fn from_plain(plain: &Plain) -> Option<ArpOrder> {
        let Plain::Text(word) = plain else {
            return None;
        };
        [
            ArpOrder::Up,
            ArpOrder::Down,
            ArpOrder::UpDown,
            ArpOrder::DownUp,
            ArpOrder::Random,
        ]
        .into_iter()
        .find(|value| value.word() == word)
    }
}

/// The OctaveJump as a page shows and edits it: its word in the file, and only a word one of its values has.
impl AsPlain for OctaveJump {
    fn to_plain(&self) -> Plain {
        Plain::Text(self.word().to_string())
    }

    fn from_plain(plain: &Plain) -> Option<OctaveJump> {
        let Plain::Text(word) = plain else {
            return None;
        };
        [OctaveJump::AfterChord, OctaveJump::AfterEachNote]
            .into_iter()
            .find(|value| value.word() == word)
    }
}

impl NamedChoice for OctaveJump {
    fn every() -> &'static [OctaveJump] {
        &[OctaveJump::AfterChord, OctaveJump::AfterEachNote]
    }

    fn word(self) -> &'static str {
        match self {
            OctaveJump::AfterChord => generator_names::AFTER_CHORD,
            OctaveJump::AfterEachNote => generator_names::AFTER_EACH_NOTE,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            OctaveJump::AfterChord => arp::MSG_AFTER_CHORD_NAME,
            OctaveJump::AfterEachNote => arp::MSG_AFTER_EACH_NOTE_NAME,
        }
    }
}

/// An Arp's settings, through its generator's settings.
pub trait ArpSettings {
    /// The step each note lasts, as written; None where it plays the pattern's step.
    fn own_step(&self) -> Option<String>;
    /// Stores the step each note lasts, written as the file writes a length, such as 1/16.
    fn set_step(&mut self, length: Option<String>) -> Result<(), Refusal>;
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
    /// Stores the offsets, one for each step, None leaving a step where it is; None takes the row out.
    fn set_offsets(&mut self, offsets: Option<Vec<Option<i64>>>) -> Result<(), Refusal>;
}

impl ArpSettings for GeneratorSettings {
    fn set_offsets(&mut self, offsets: Option<Vec<Option<i64>>>) -> Result<(), Refusal> {
        let listed =
            offsets.map(|offsets| Data::List(offsets.into_iter().map(offset_data).collect()));
        self.put(generator_names::OFFSETS, listed)
    }

    fn own_step(&self) -> Option<String> {
        self.written_text(generator_names::STEP)
    }

    fn set_step(&mut self, length: Option<String>) -> Result<(), Refusal> {
        self.put(generator_names::STEP, Data::optional_text(length))
    }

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
