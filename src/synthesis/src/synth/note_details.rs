// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a note carries to a built-in synth beside its pitch and its velocity: the line of Words it says, its marks,
//! whether it is accented and whether it glides, and what a style marks it with for the synth that reads it, its place
//! among them, which a synth that plays in lanes chooses before the note is played. No MIDI message carries any of it.

use llamatron_math::Rational;

use crate::synth::oscillators::speech::SaidLine;

/// A note's marks: whether its step, its hit or a generator accents it, whether its step glides, whatever its synth's
/// own Glide, and what a style marks it with for the synth that reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct NoteMarks {
    pub accent: bool,
    pub glide: bool,
    pub style: NoteStyle,
}

impl NoteMarks {
    /// These marks with another's added.
    pub fn with(self, added: NoteMarks) -> NoteMarks {
        NoteMarks {
            accent: self.accent || added.accent,
            glide: self.glide || added.glide,
            style: self.style.with(added.style),
        }
    }
}

/// Where a synth whose notes play in lanes of its own plays a note: its lane, counted from the first, and its position
/// in the lane, as the synth reads them (a guitar's string and fret).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct LanePlace {
    lane: u8,
    position: u8,
}

impl LanePlace {
    /// The place in a lane at a position.
    pub fn new(lane: usize, position: i64) -> LanePlace {
        let most = i64::from(u8::MAX);
        LanePlace {
            lane: lane.min(usize::from(u8::MAX)) as u8,
            position: position.clamp(0, most) as u8,
        }
    }

    /// Its lane.
    pub fn lane(self) -> usize {
        usize::from(self.lane)
    }

    /// Its position in the lane.
    pub fn position(self) -> i64 {
        i64::from(self.position)
    }
}

/// A note a synth that plays in lanes is asked to place before it is played: when it starts and ends, in whole notes
/// or any one unit, its MIDI number, and its marks, whose style the synth gives the place it chooses where it has none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoteToPlace {
    pub start: Rational,
    pub end: Rational,
    pub pitch: i64,
    pub marks: NoteMarks,
}

impl NoteToPlace {
    /// Its place, once it has one.
    pub fn place(&self) -> Option<LanePlace> {
        self.marks.style.place
    }

    /// Whether it still sounds when another note starts.
    pub fn is_sounding_at(&self, start: Rational) -> bool {
        self.start < start && self.end > start
    }
}

/// The ways of playing a note that its synth declares, a set of their places in the synth's list, which a step's
/// keyswitches choose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Techniques {
    bits: u16,
}

impl Techniques {
    /// The set of the techniques at the places a step's keyswitch slots name, one a slot; a slot past the set's room
    /// names none.
    pub fn from_slots(slots: &[i64]) -> Techniques {
        let fits = |slot: &&i64| (0..i64::from(u16::BITS)).contains(*slot);
        let places = slots.iter().filter(fits).map(|slot| *slot as usize);
        places.fold(Techniques::default(), Techniques::with)
    }

    /// The set with the technique at a place in the synth's list added.
    pub fn with(self, place: usize) -> Techniques {
        Techniques { bits: self.bits | (1 << place) }
    }

    /// Whether it has the technique at a place in the synth's list.
    pub fn has(self, place: usize) -> bool {
        self.bits & (1 << place) != 0
    }
}

/// What a style marks a note with for the synth that reads it: where it is played, if the style chose, its
/// techniques, and whether it is reached by sliding from the note before in its lane, which glides into it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NoteStyle {
    pub place: Option<LanePlace>,
    pub techniques: Techniques,
    pub slid: bool,
}

impl Default for NoteStyle {
    fn default() -> NoteStyle {
        NoteStyle::NONE
    }
}

impl NoteStyle {
    /// A note no style marks, as a constant where a default cannot be called.
    pub const NONE: NoteStyle =
        NoteStyle { place: None, techniques: Techniques { bits: 0 }, slid: false };

    /// This style with another's added: its place where it has one, its techniques beside these, and slid where
    /// either is.
    pub fn with(self, added: NoteStyle) -> NoteStyle {
        NoteStyle {
            place: added.place.or(self.place),
            techniques: Techniques { bits: self.techniques.bits | added.techniques.bits },
            slid: self.slid || added.slid,
        }
    }
}

/// What a note carries to a built-in synth: the line of Words a pass of a pattern starts, on the note that says it,
/// which only a speech synth hears, and the note's marks. Ordered by its line first, so that at one moment a note that
/// steers a speech synth comes before the note that says a line, whatever their marks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct NoteDetails {
    pub words_line: Option<SaidLine>,
    pub marks: NoteMarks,
}

impl From<NoteMarks> for NoteDetails {
    /// What a note that says no line carries.
    fn from(marks: NoteMarks) -> NoteDetails {
        NoteDetails { marks, ..NoteDetails::default() }
    }
}
