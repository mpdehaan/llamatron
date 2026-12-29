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

/// Where a synth whose notes play in lanes of its own plays a note: its lane, counted from the first, its position in the
/// lane, as the synth reads them (a guitar's string and fret), and how far the lane is tuned from the instrument's own
/// tuning, in half steps, 0 where it is as the instrument tunes it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct LanePlace {
    lane: u8,
    position: u8,
    retuned: i8,
}

impl LanePlace {
    /// The place in a lane at a position, the lane tuned as the instrument tunes it.
    pub fn new(lane: usize, position: i64) -> LanePlace {
        let most = i64::from(u8::MAX);
        LanePlace {
            lane: lane.min(usize::from(u8::MAX)) as u8,
            position: position.clamp(0, most) as u8,
            retuned: 0,
        }
    }

    /// The same place in a lane that is tuned a number of half steps from the instrument's own tuning.
    pub fn retuned_by(self, half_steps: i64) -> LanePlace {
        let (lowest, highest) = (i64::from(i8::MIN), i64::from(i8::MAX));
        LanePlace { retuned: half_steps.clamp(lowest, highest) as i8, ..self }
    }

    /// How far its lane is tuned from the instrument's own tuning, in half steps.
    pub fn retuned(self) -> i64 {
        i64::from(self.retuned)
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
/// or any one unit, the start it was written at, before any feel moved it, its MIDI number, its marks, whose style the
/// synth gives the place it chooses where it has none, and the place it stays at unless the notes starting with it need
/// it elsewhere, where it sounds already.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoteToPlace {
    pub start: Rational,
    pub end: Rational,
    pub written: Rational,
    pub pitch: i64,
    pub marks: NoteMarks,
    pub stays: Option<LanePlace>,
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

/// Which way the picking hand moves as it plays a note, on a synth whose strings a hand plays: unset until whoever
/// writes the note, or the synth that places it, says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum PickStroke {
    #[default]
    Unset,
    Down,
    Up,
}

impl PickStroke {
    /// This stroke, or another where it is unset.
    pub fn or(self, other: PickStroke) -> PickStroke {
        if self == PickStroke::Unset {
            other
        } else {
            self
        }
    }
}

/// How long a note cut short takes to fall to nothing, and one that moves to another lane to come in there as it falls
/// in its old one, in seconds.
pub const CUT_FADE_SECONDS: f64 = 0.003;

/// The unit a strum's waits and a moved note's time since its pluck are written in, as a part of a second: a tenth of a
/// millisecond.
const WAITS_A_SECOND: f64 = 10_000.0;

/// A time in seconds in the unit of a strum's waits.
pub(crate) fn as_wait(seconds: f64) -> u16 {
    (seconds * WAITS_A_SECOND).round() as u16
}

/// How much more or less than a strum's time to cross the strings before a note's the hand takes, and than the time its
/// finger takes to follow, as shares, at the most: no two strums are alike.
pub(crate) const CROSSING_SPREAD: f64 = 0.1;
pub(crate) const FINGER_SPREAD: f64 = 0.5;

/// When the hand that plays a chord's strings one after another reaches a note's string: the strings it has crossed
/// before it, which leave it softer; how long after the chord's start it has crossed them; and how long after that the
/// finger that plucks it follows; both times in tenths of a millisecond.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct StrumPlace {
    pub crossed: u8,
    pub crossing: u16,
    pub finger: u16,
}

impl StrumPlace {
    /// The place of a note the hand reaches first, or alone.
    pub const FIRST: StrumPlace = StrumPlace { crossed: 0, crossing: 0, finger: 0 };

    /// How long after the chord's start the note's string is to be plucked, in seconds.
    pub fn seconds(self) -> f64 {
        self.seconds_moved(0.0, 0.0)
    }

    /// The soonest after the chord's start that the note's string is plucked, in seconds.
    pub fn earliest_seconds(self) -> f64 {
        self.seconds_moved(-CROSSING_SPREAD, -FINGER_SPREAD)
    }

    /// The latest after the chord's start that the note's string is plucked, in seconds.
    pub fn latest_seconds(self) -> f64 {
        self.seconds_moved(CROSSING_SPREAD, FINGER_SPREAD)
    }

    /// How long after the chord's start the note's string is plucked, in seconds, the time the hand takes and the time
    /// its finger takes each moved by a share of it.
    pub(crate) fn seconds_moved(self, crossing_moved: f64, finger_moved: f64) -> f64 {
        let crossing = f64::from(self.crossing) * (1.0 + crossing_moved);
        let finger = f64::from(self.finger) * (1.0 + finger_moved);
        (crossing + finger) / WAITS_A_SECOND
    }

    /// The same place counted from so many seconds after the chord's start.
    pub fn counted_from(self, seconds: f64) -> StrumPlace {
        let passed = as_wait(seconds);
        StrumPlace {
            crossing: self.crossing.saturating_sub(passed),
            finger: self.finger.saturating_sub(passed.saturating_sub(self.crossing)),
            ..self
        }
    }
}

/// What a style marks a note with for the synth that reads it: where it is played, if the style chose, its
/// techniques, whether it is reached by sliding from the note before in its lane, which glides into it, the stroke that
/// plays it, its place in the strum of the notes that start with it, and, of the end and the start by which a sounding
/// note moves to another lane, that it moves, with how long before the start it was plucked, in tenths of a millisecond,
/// 0 where it is still to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NoteStyle {
    pub place: Option<LanePlace>,
    pub techniques: Techniques,
    pub slid: bool,
    pub stroke: PickStroke,
    pub strum: StrumPlace,
    pub moved: bool,
    pub moved_since: u16,
}

impl Default for NoteStyle {
    fn default() -> NoteStyle {
        NoteStyle::NONE
    }
}

impl NoteStyle {
    /// A note no style marks, as a constant where a default cannot be called.
    pub const NONE: NoteStyle = NoteStyle {
        place: None,
        techniques: Techniques { bits: 0 },
        slid: false,
        stroke: PickStroke::Unset,
        strum: StrumPlace::FIRST,
        moved: false,
        moved_since: 0,
    };

    /// This style of a note that moves to its place from another lane, so many seconds after it was plucked there; none
    /// where it is still to be plucked.
    pub fn moved_after(self, plucked: Option<f64>) -> NoteStyle {
        let moved_since = plucked.map_or(0, |seconds| as_wait(seconds).max(1));
        NoteStyle { moved: true, moved_since, ..self }
    }

    /// How long ago its note was plucked in the lane it moves from, in seconds; none where it is still to be, or does
    /// not move.
    pub fn plucked_before(self) -> Option<f64> {
        (self.moved_since > 0).then(|| f64::from(self.moved_since) / WAITS_A_SECOND)
    }

    /// This style with another's added: its place and its stroke where it has one, its techniques beside these, slid or
    /// moved where either is, and its place in a strum where it is not the first.
    pub fn with(self, added: NoteStyle) -> NoteStyle {
        let is_strummed = added.strum != StrumPlace::FIRST;
        NoteStyle {
            place: added.place.or(self.place),
            techniques: Techniques { bits: self.techniques.bits | added.techniques.bits },
            slid: self.slid || added.slid,
            stroke: added.stroke.or(self.stroke),
            strum: if is_strummed { added.strum } else { self.strum },
            moved: self.moved || added.moved,
            moved_since: self.moved_since.max(added.moved_since),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_style_added_to_another_brings_its_stroke_where_it_has_one() {
        use PickStroke::{Down, Unset, Up};
        let cases = [(Unset, Down, Down), (Down, Up, Up), (Up, Unset, Up), (Unset, Unset, Unset)];
        for (own, added, played) in cases {
            let with = |stroke: PickStroke| NoteStyle { stroke, ..NoteStyle::NONE };
            assert_eq!(with(own).with(with(added)).stroke, played, "{own:?} with {added:?}");
        }
    }
}
