// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Phrasing generator's settings: how long a line lasts, the breath after it, how far its loudness rises and falls,
//! and whether its notes run together or apart. Each getter gives the setting's default where the generator leaves it
//! out.

use llamatron_description::plain::{AsPlain, Plain};
use llamatron_description::refusal::Refusal;
use llamatron_names::file_format::SetlistSetting;
use llamatron_names::generator_names;
use llamatron_strings::generator_texts::phrasing;

use crate::file::data::Data;
use crate::objects::generators::GeneratorSettings;

/// The bars a two-bar and a four-bar line last.
const TWO_BARS: i64 = 2;
const FOUR_BARS: i64 = 4;

/// How many bars a Phrasing's line lasts, as a page offers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineLength {
    OneBar,
    TwoBars,
    FourBars,
}

impl LineLength {
    /// Every line length, in the order a page lists them.
    pub const ALL: [LineLength; 3] = [
        LineLength::OneBar,
        LineLength::TwoBars,
        LineLength::FourBars,
    ];

    pub fn bars(self) -> i64 {
        match self {
            LineLength::OneBar => 1,
            LineLength::TwoBars => TWO_BARS,
            LineLength::FourBars => FOUR_BARS,
        }
    }

    /// The name a page shows the line length by.
    pub fn shown_name(self) -> &'static str {
        match self {
            LineLength::OneBar => phrasing::MSG_N_1_BAR_NAME,
            LineLength::TwoBars => phrasing::MSG_N_2_BARS_NAME,
            LineLength::FourBars => phrasing::MSG_N_4_BARS_NAME,
        }
    }

    /// The line length of a number of bars; None for a number no line length has.
    pub fn of_bars(bars: i64) -> Option<LineLength> {
        LineLength::ALL
            .into_iter()
            .find(|length| length.bars() == bars)
    }
}

/// How many bars a line lasts where the Phrasing names none.
const DEFAULT_LINE_BARS: i64 = 2;

/// The breath taken after a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Breath {
    NoBreath,
    Quick,
    Deep,
}

impl Breath {
    /// The breath a word of the file names; any word but none and deep is a quick breath.
    fn of_word(word: &str) -> Breath {
        match word {
            generator_names::NONE => Breath::NoBreath,
            generator_names::DEEP => Breath::Deep,
            _ => Breath::Quick,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Breath::NoBreath => generator_names::NONE,
            Breath::Quick => generator_names::QUICK,
            Breath::Deep => generator_names::DEEP,
        }
    }
}

/// How far a line's loudness rises toward its main note and falls away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiseAndFall {
    Flat,
    ALittle,
    ALot,
}

impl RiseAndFall {
    /// The rise and fall a word of the file names; any word but none and a lot is a little.
    fn of_word(word: &str) -> RiseAndFall {
        match word {
            generator_names::NONE => RiseAndFall::Flat,
            generator_names::A_LOT => RiseAndFall::ALot,
            _ => RiseAndFall::ALittle,
        }
    }

    fn word(self) -> &'static str {
        match self {
            RiseAndFall::Flat => generator_names::NONE,
            RiseAndFall::ALittle => generator_names::A_LITTLE,
            RiseAndFall::ALot => generator_names::A_LOT,
        }
    }
}

/// Whether a line's notes run apart, as written, or together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteJoin {
    Choppy,
    AsWritten,
    Flowing,
}

impl NoteJoin {
    /// The join a word of the file names; any word but choppy and flowing is as written.
    fn of_word(word: &str) -> NoteJoin {
        match word {
            generator_names::CHOPPY => NoteJoin::Choppy,
            generator_names::FLOWING => NoteJoin::Flowing,
            _ => NoteJoin::AsWritten,
        }
    }

    fn word(self) -> &'static str {
        match self {
            NoteJoin::Choppy => generator_names::CHOPPY,
            NoteJoin::AsWritten => generator_names::AS_WRITTEN,
            NoteJoin::Flowing => generator_names::FLOWING,
        }
    }
}

/// The Breath as a page shows and edits it: its word in the file, and only a word one of its values has.
impl AsPlain for Breath {
    fn to_plain(&self) -> Plain {
        Plain::Text(self.word().to_string())
    }

    fn from_plain(plain: &Plain) -> Option<Breath> {
        let Plain::Text(word) = plain else {
            return None;
        };
        [Breath::NoBreath, Breath::Quick, Breath::Deep]
            .into_iter()
            .find(|value| value.word() == word)
    }
}

/// The RiseAndFall as a page shows and edits it: its word in the file, and only a word one of its values has.
impl AsPlain for RiseAndFall {
    fn to_plain(&self) -> Plain {
        Plain::Text(self.word().to_string())
    }

    fn from_plain(plain: &Plain) -> Option<RiseAndFall> {
        let Plain::Text(word) = plain else {
            return None;
        };
        [RiseAndFall::Flat, RiseAndFall::ALittle, RiseAndFall::ALot]
            .into_iter()
            .find(|value| value.word() == word)
    }
}

/// The NoteJoin as a page shows and edits it: its word in the file, and only a word one of its values has.
impl AsPlain for NoteJoin {
    fn to_plain(&self) -> Plain {
        Plain::Text(self.word().to_string())
    }

    fn from_plain(plain: &Plain) -> Option<NoteJoin> {
        let Plain::Text(word) = plain else {
            return None;
        };
        [NoteJoin::Choppy, NoteJoin::AsWritten, NoteJoin::Flowing]
            .into_iter()
            .find(|value| value.word() == word)
    }
}

/// A Phrasing's settings, through its generator's settings.
pub trait PhrasingSettings {
    /// How many bars a line lasts; None where the Phrasing leaves it out.
    fn own_line_bars(&self) -> Option<i64>;
    fn line_bars(&self) -> i64;
    fn set_line_bars(&mut self, bars: Option<i64>) -> Result<(), Refusal>;
    /// The breath after a line; None where the Phrasing leaves it out.
    fn own_breath(&self) -> Option<Breath>;
    fn breath(&self) -> Breath;
    fn set_breath(&mut self, breath: Option<Breath>) -> Result<(), Refusal>;
    /// How far a line's loudness rises and falls; None where the Phrasing leaves it out.
    fn own_rise_and_fall(&self) -> Option<RiseAndFall>;
    fn rise_and_fall(&self) -> RiseAndFall;
    fn set_rise_and_fall(&mut self, rise: Option<RiseAndFall>) -> Result<(), Refusal>;
    /// Whether a line's notes run apart or together; None where the Phrasing leaves it out.
    fn own_note_join(&self) -> Option<NoteJoin>;
    fn note_join(&self) -> NoteJoin;
    fn set_note_join(&mut self, join: Option<NoteJoin>) -> Result<(), Refusal>;
}

impl PhrasingSettings for GeneratorSettings {
    fn own_line_bars(&self) -> Option<i64> {
        self.stored_value(generator_names::LINE_BARS)
            .and_then(Data::as_i64)
    }

    fn line_bars(&self) -> i64 {
        self.own_line_bars().unwrap_or(DEFAULT_LINE_BARS)
    }

    fn set_line_bars(&mut self, bars: Option<i64>) -> Result<(), Refusal> {
        self.put(generator_names::LINE_BARS, Data::optional_whole(bars))
    }

    fn own_breath(&self) -> Option<Breath> {
        self.written_text(generator_names::BREATH)
            .map(|word| Breath::of_word(&word))
    }

    fn breath(&self) -> Breath {
        self.own_breath().unwrap_or(Breath::Quick)
    }

    fn set_breath(&mut self, breath: Option<Breath>) -> Result<(), Refusal> {
        let word = breath.map(|breath| Data::text(breath.word()));
        self.put(generator_names::BREATH, word)
    }

    fn own_rise_and_fall(&self) -> Option<RiseAndFall> {
        self.written_text(generator_names::RISE_AND_FALL)
            .map(|word| RiseAndFall::of_word(&word))
    }

    fn rise_and_fall(&self) -> RiseAndFall {
        self.own_rise_and_fall().unwrap_or(RiseAndFall::ALittle)
    }

    fn set_rise_and_fall(&mut self, rise: Option<RiseAndFall>) -> Result<(), Refusal> {
        let word = rise.map(|rise| Data::text(rise.word()));
        self.put(generator_names::RISE_AND_FALL, word)
    }

    fn own_note_join(&self) -> Option<NoteJoin> {
        self.written_text(SetlistSetting::NOTES)
            .map(|word| NoteJoin::of_word(&word))
    }

    fn note_join(&self) -> NoteJoin {
        self.own_note_join().unwrap_or(NoteJoin::AsWritten)
    }

    fn set_note_join(&mut self, join: Option<NoteJoin>) -> Result<(), Refusal> {
        let word = join.map(|join| Data::text(join.word()));
        self.put(SetlistSetting::NOTES, word)
    }
}
