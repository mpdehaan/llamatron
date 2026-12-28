// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a guitar plays a note: the tunings of its open strings, and the fretting hand that places notes before they
//! are played, its first finger staying at its position. A note alone goes on the string that reaches it from there, the
//! lower fret winning where two do, and a note out of reach on the string whose fret is nearest the hand; notes that
//! sound together in the shape that costs the hand the least (`hand_shape.rs`); a note the note before glides into, or
//! a note slurred from it, on that note's string; a tapped note that leaps from the last note of a string soon after it,
//! once that has ended, on that string, and the first note of a tapped line on the string that plays the most of it; a
//! harmonic on the open string that sounds it; and a squeal two octaves below its pitch.

use std::cmp::Reverse;
use std::ops::RangeInclusive;

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

use super::constants as words;
use super::hand_shape::{cheapest_shape, FrettedNote, NoteToFret, StringUse, StringUses};
use super::strokes::ALTERNATE_FROM;
use super::touches::{harmonic_partial, squeal_semitones, GuitarTechnique, TechniqueSlots};
use crate::synth::note_details::{LanePlace, NoteMarks, NoteToPlace};
use crate::synth::oscillators::PlacedNote;

/// The most strings a tuning has: a guitar's six.
pub const MOST_STRINGS: usize = 6;
/// The highest fret a note is played at.
pub const HIGHEST_FRET: i64 = 22;
/// How many frets past its position the hand reaches without moving.
pub const REACH: i64 = 4;
/// A whole step, in half steps.
const WHOLE_STEP: i64 = 2;
/// The lowest fret a note that needs a fret is played at.
const FIRST_FRET: i64 = 1;
/// The fewest half steps a tapped note leaps from a note it follows along its string, where it is not the same note.
const FEWEST_LEAPT: i64 = 3;
/// The highest fret a tapped line stays on its string at.
pub(super) const STAYED_HIGHEST: i64 = 17;

/// The open strings of each tuning, by MIDI number, lowest first: a guitar's six, a bass's four or five.
pub(crate) const STANDARD_STRINGS: &[i64] = &[40, 45, 50, 55, 59, 64];
const DROP_D_STRINGS: &[i64] = &[38, 45, 50, 55, 59, 64];
const OPEN_G_STRINGS: &[i64] = &[38, 43, 50, 55, 59, 62];
const OPEN_D_STRINGS: &[i64] = &[38, 45, 50, 54, 57, 62];
const DADGAD_STRINGS: &[i64] = &[38, 45, 50, 55, 57, 62];
const HALF_STEP_DOWN_STRINGS: &[i64] = &[39, 44, 49, 54, 58, 63];
const WHOLE_STEP_DOWN_STRINGS: &[i64] = &[38, 43, 48, 53, 57, 62];
const DROP_C_SHARP_STRINGS: &[i64] = &[37, 44, 49, 54, 58, 63];
const DROP_C_STRINGS: &[i64] = &[36, 43, 48, 53, 57, 62];
const OPEN_E_STRINGS: &[i64] = &[40, 47, 52, 56, 59, 64];
const FOUR_STRINGS: &[i64] = &[28, 33, 38, 43];
const FOUR_STRINGS_DROP_D: &[i64] = &[26, 33, 38, 43];
const FOUR_STRINGS_HALF_STEP_DOWN: &[i64] = &[27, 32, 37, 42];
const FIVE_STRINGS: &[i64] = &[23, 28, 33, 38, 43];

/// The tuning of the open strings: a guitar's, or a bass's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OpenTuning {
    Standard,
    DropD,
    OpenG,
    OpenD,
    Dadgad,
    HalfStepDown,
    WholeStepDown,
    DropCSharp,
    DropC,
    OpenE,
    FourString,
    FourStringDropD,
    FourStringHalfStepDown,
    FiveString,
}

impl ClosedSet for OpenTuning {
    const ALL: &'static [OpenTuning] = &[
        OpenTuning::Standard,
        OpenTuning::DropD,
        OpenTuning::OpenG,
        OpenTuning::OpenD,
        OpenTuning::Dadgad,
        OpenTuning::HalfStepDown,
        OpenTuning::WholeStepDown,
        OpenTuning::DropCSharp,
        OpenTuning::DropC,
        OpenTuning::OpenE,
        OpenTuning::FourString,
        OpenTuning::FourStringDropD,
        OpenTuning::FourStringHalfStepDown,
        OpenTuning::FiveString,
    ];
    const WORDS: &'static [&'static str] = &[
        words::STANDARD,
        words::DROP_D,
        words::OPEN_G,
        words::OPEN_D,
        words::DADGAD,
        words::HALF_STEP_DOWN,
        words::WHOLE_STEP_DOWN,
        words::DROP_C_SHARP,
        words::DROP_C,
        words::OPEN_E,
        words::FOUR_STRING,
        words::FOUR_STRING_DROP_D,
        words::FOUR_STRING_HALF_STEP_DOWN,
        words::FIVE_STRING,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

impl OpenTuning {
    /// The open strings' notes, by MIDI number, lowest first, one a string.
    pub const fn open_strings(self) -> &'static [i64] {
        match self {
            OpenTuning::Standard => STANDARD_STRINGS,
            OpenTuning::DropD => DROP_D_STRINGS,
            OpenTuning::OpenG => OPEN_G_STRINGS,
            OpenTuning::OpenD => OPEN_D_STRINGS,
            OpenTuning::Dadgad => DADGAD_STRINGS,
            OpenTuning::HalfStepDown => HALF_STEP_DOWN_STRINGS,
            OpenTuning::WholeStepDown => WHOLE_STEP_DOWN_STRINGS,
            OpenTuning::DropCSharp => DROP_C_SHARP_STRINGS,
            OpenTuning::DropC => DROP_C_STRINGS,
            OpenTuning::OpenE => OPEN_E_STRINGS,
            OpenTuning::FourString => FOUR_STRINGS,
            OpenTuning::FourStringDropD => FOUR_STRINGS_DROP_D,
            OpenTuning::FourStringHalfStepDown => FOUR_STRINGS_HALF_STEP_DOWN,
            OpenTuning::FiveString => FIVE_STRINGS,
        }
    }

    /// The open strings' notes of its instrument in standard tuning, lowest first, whatever it tunes them to.
    pub(crate) const fn standard_strings(self) -> &'static [i64] {
        match self {
            OpenTuning::Standard
            | OpenTuning::DropD
            | OpenTuning::OpenG
            | OpenTuning::OpenD
            | OpenTuning::Dadgad
            | OpenTuning::HalfStepDown
            | OpenTuning::WholeStepDown
            | OpenTuning::DropCSharp
            | OpenTuning::DropC
            | OpenTuning::OpenE => STANDARD_STRINGS,
            OpenTuning::FourString
            | OpenTuning::FourStringDropD
            | OpenTuning::FourStringHalfStepDown => FOUR_STRINGS,
            OpenTuning::FiveString => FIVE_STRINGS,
        }
    }

    /// How many strings it tunes.
    pub const fn strings(self) -> usize {
        self.open_strings().len()
    }

    /// The notes an instrument in the tuning plays, by MIDI number: from its lowest open string to its highest string's
    /// highest fret.
    pub const fn range(self) -> RangeInclusive<i64> {
        let open = self.open_strings();
        open[0]..=open[open.len() - 1] + HIGHEST_FRET
    }
}

/// The fretting hand: the tuning it plays in, the fret a capo stops every string at (0 for none), and the fret its
/// first finger stays at, counted from the capo, from which it reaches REACH frets higher (at 0, the open strings to the
/// fourth fret), and its instrument's techniques in slot order, by which it reads a note's. A place's fret is counted
/// from the nut, the capo's frets in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrettingHand {
    pub tuning: OpenTuning,
    pub capo: i64,
    pub position: i64,
    pub techniques: TechniqueSlots,
    /// Whether every note is tapped, the hand that would pick tapping the strings beside the fretting hand.
    pub taps_all: bool,
}

/// The last note placed on a string, sounding or ended: its pitch, by MIDI number, its start, and whether it is of a
/// chord: written on the same step as another note, or still sounding as another starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RecentNote {
    pitch: i64,
    start: Rational,
    in_chord: bool,
}

impl RecentNote {
    /// Whether a note of a pitch that starts at a time is the next of one fast line along a string: no note of a chord
    /// before it, soon after it, and the same note or a leap from it.
    fn is_followed_by(&self, pitch: i64, start: Rational) -> bool {
        !self.in_chord && start - self.start < ALTERNATE_FROM && is_same_or_leap(self.pitch, pitch)
    }
}

/// The starts of a list's notes as they were written, in time order, which say the notes that share a step.
struct WrittenStarts(Vec<Rational>);

impl WrittenStarts {
    fn from_notes(notes: &[NoteToPlace]) -> WrittenStarts {
        let mut starts: Vec<Rational> = notes.iter().map(|note| note.written).collect();
        starts.sort_unstable();
        WrittenStarts(starts)
    }

    /// Whether more than one note was written at a start.
    fn is_shared(&self, start: Rational) -> bool {
        let before = self.0.partition_point(|other| *other < start);
        self.0[before..].partition_point(|other| *other == start) > 1
    }
}

/// Whether two notes are the same or a leap apart.
fn is_same_or_leap(one: i64, other: i64) -> bool {
    one == other || (one - other).abs() >= FEWEST_LEAPT
}

/// The last notes placed before a time: the last of every string's, and the last of all.
#[derive(Clone, Copy, Debug, Default)]
struct LastNotes {
    of_strings: [Option<RecentNote>; MOST_STRINGS],
    of_all: Option<NoteToPlace>,
}

impl LastNotes {
    /// The same after a note, the last of its string, as given, where it has one.
    fn remember(&mut self, note: &NoteToPlace, recent: RecentNote) {
        self.of_all = Some(*note);
        if let Some(place) = note.place() {
            self.of_strings[place.lane().min(MOST_STRINGS - 1)] = Some(recent);
        }
    }
}

/// Whether a note comes soon after another as the next of a line: once that has ended, and soon after its start.
fn is_soon_after(note: &NoteToPlace, next: &NoteToPlace) -> bool {
    next.start >= note.end && next.start > note.start && next.start - note.start < ALTERNATE_FROM
}

/// What a note's string is chosen beside: what the strings play as it starts, the last note of each, the note before, the
/// place it glides from where the note before glides into it, whether it shares its step with another note, and the string
/// that plays the most of the tapped line it starts.
#[derive(Clone, Copy, Debug, Default)]
struct StringsInUse {
    strings: StringUses,
    recent: [Option<RecentNote>; MOST_STRINGS],
    before: Option<NoteToPlace>,
    slid: Option<LanePlace>,
    is_chord: bool,
    line: Option<usize>,
}

impl StringsInUse {
    /// The strings the placed notes still sounding as a chord starts use, a string another note took over playing the
    /// later one, the last notes of the strings, the note before, and the place it glides from.
    fn at(
        hand: &FrettingHand,
        notes: &[NoteToPlace],
        start: Rational,
        last: &LastNotes,
    ) -> StringsInUse {
        let mut in_use = StringsInUse {
            recent: last.of_strings,
            before: last.of_all,
            slid: last.of_all.filter(|before| before.marks.glide).and_then(|before| before.place()),
            ..StringsInUse::default()
        };
        let mut sounding: Vec<&NoteToPlace> =
            notes.iter().filter(|note| note.is_sounding_at(start)).collect();
        sounding.sort_by_key(|note| note.start);
        for (order, note) in sounding.into_iter().enumerate() {
            in_use.set(hand, note, |note| StringUse::Sounding { note, order });
        }
        in_use
    }

    /// The same with a note that starts now on its string, where it has one.
    fn place(&mut self, hand: &FrettingHand, note: &NoteToPlace) {
        self.set(hand, note, StringUse::Placed);
    }

    /// The same with a note's string, where it has one, in a use.
    fn set(
        &mut self,
        hand: &FrettingHand,
        note: &NoteToPlace,
        in_use: impl FnOnce(FrettedNote) -> StringUse,
    ) {
        if let Some(place) = note.place() {
            let fretted = FrettedNote { fret: place.position(), is_tapped: hand.is_tapped(note) };
            self.strings[place.lane().min(MOST_STRINGS - 1)] = in_use(fretted);
        }
    }

    /// Whether a string plays nothing.
    fn is_free(&self, string: usize) -> bool {
        self.strings[string] == StringUse::Free
    }

    /// Whether one of the notes that start now is on a string.
    fn is_placed_on(&self, string: usize) -> bool {
        matches!(self.strings[string], StringUse::Placed(_))
    }

    /// Whether a place is on the string the note before glides from, so that the note is reached by sliding.
    fn is_slid_to(&self, place: Option<LanePlace>) -> bool {
        self.slid.zip(place).is_some_and(|(slid, place)| slid.lane() == place.lane())
    }
}

impl FrettingHand {
    /// Every note of a list that has no place yet given one, in time order, so that a note's string follows from its
    /// pitch, the notes sounding with it and the note before it, and nothing else: the notes that start together are
    /// placed as one chord.
    pub fn place_notes(&self, notes: &mut [NoteToPlace]) {
        let starts: Vec<Rational> = notes.iter().map(|note| note.start).collect();
        let written = WrittenStarts::from_notes(notes);
        let mut order: Vec<usize> = (0..notes.len()).collect();
        order.sort_by_key(|index| starts[*index]);
        let mut last = LastNotes::default();
        let mut placed = 0;
        for chord in order.chunk_by(|one, other| starts[*one] == starts[*other]) {
            let first = notes[chord[0]];
            let mut in_use = StringsInUse::at(self, notes, first.start, &last);
            in_use.is_chord = chord.len() > 1 || written.is_shared(first.written);
            in_use.line = self.line_string(notes, &order[placed..], &in_use);
            self.place_chord(notes, chord, &mut in_use);
            placed += chord.len();
            let next = order.get(placed).map(|index| starts[*index]);
            for note in chord.iter().map(|index| &notes[*index]) {
                let sounds_into_next = next.is_some_and(|next| next < note.end);
                let in_chord = in_use.is_chord || sounds_into_next;
                last.remember(note, RecentNote { pitch: note.pitch, start: note.start, in_chord });
            }
        }
    }

    /// The string of the first of some notes, given in time order, where it is tapped, is of no chord, follows no string's
    /// last note and starts a line, one note after another, that a string plays more of: the free string that plays the
    /// most of the notes after it, those until the first that would not follow it there; where two do, the one it is
    /// nearest the hand on, then the thinner.
    fn line_string(
        &self,
        notes: &[NoteToPlace],
        order: &[usize],
        in_use: &StringsInUse,
    ) -> Option<usize> {
        let first = &notes[*order.first()?];
        let is_line_note = self.is_tapped(first) && !in_use.is_chord;
        if !is_line_note || self.followed_string(first, in_use).is_some() {
            return None;
        }
        let pairs = order.windows(PAIR).map(|pair| (&notes[pair[0]], &notes[pair[1]]));
        let line: Vec<i64> = pairs
            .take_while(|(note, next)| self.is_tapped(next) && is_soon_after(note, next))
            .map(|(_, next)| next.pitch)
            .collect();
        let plays = |string: usize| {
            let from = std::iter::once(&first.pitch).chain(&line);
            let is_followed = |(from, to): &(&i64, &i64)| {
                is_same_or_leap(**from, **to) && self.stayed_place(string, **to).is_some()
            };
            from.zip(&line).take_while(is_followed).count()
        };
        let played_from = |string: usize| {
            let fret = self.stayed_place(string, first.pitch)?.position();
            let played = plays(string);
            (played > 0).then(|| (played, Reverse(self.distance(fret)), string))
        };
        let free = (0..self.tuning.strings()).filter(|string| in_use.is_free(*string));
        free.filter_map(played_from).max().map(|(.., string)| string)
    }

    /// The place of a tapped note of a pitch on a string where a fast line stays on it.
    fn stayed_place(&self, string: usize, pitch: i64) -> Option<LanePlace> {
        let place = self.on_string(string, pitch, FIRST_FRET);
        place.filter(|place| place.position() <= STAYED_HIGHEST)
    }

    /// The string whose last note a tapped note follows: a free one, that note the one before it in a fast line along the
    /// string; where more than one is, the one whose last note is nearest in pitch, then the thinner. None for a note of a
    /// chord, and for one a step from the one before it, whatever string that is on, since a scale goes across the strings.
    fn followed_string(&self, note: &NoteToPlace, in_use: &StringsInUse) -> Option<usize> {
        let is_step =
            in_use.before.is_some_and(|before| !is_same_or_leap(before.pitch, note.pitch));
        if in_use.is_chord || is_step {
            return None;
        }
        let followed = (0..self.tuning.strings()).filter_map(|string| {
            let recent = in_use.recent[string].filter(|_| in_use.is_free(string))?;
            let is_followed = recent.is_followed_by(note.pitch, note.start)
                && self.stayed_place(string, note.pitch).is_some();
            is_followed.then_some(((recent.pitch - note.pitch).abs(), Reverse(string)))
        });
        followed.min().map(|(_, Reverse(string))| string)
    }

    /// The notes of a chord that have no place given one: a harmonic, or a note that stays on the string of the note
    /// before, first; the others, lowest first, by the shape that costs the hand the least; and a note no string is left
    /// for on the string it would have alone, which it plays again.
    fn place_chord(&self, notes: &mut [NoteToPlace], chord: &[usize], in_use: &mut StringsInUse) {
        let (mut unplaced, brought): (Vec<usize>, Vec<usize>) =
            chord.iter().partition(|index| notes[**index].place().is_none());
        for index in brought {
            in_use.place(self, &notes[index]);
        }
        unplaced.sort_by_key(|index| notes[*index].pitch);
        for index in &unplaced {
            let own = self.own_place(&notes[*index], in_use);
            notes[*index].marks.style.place = own;
            notes[*index].marks.style.slid = in_use.is_slid_to(own);
            in_use.place(self, &notes[*index]);
        }
        unplaced.retain(|index| notes[*index].place().is_none());
        let to_fret: Vec<NoteToFret> =
            unplaced.iter().map(|index| self.note_to_fret(&notes[*index])).collect();
        let shape = cheapest_shape(self, &to_fret, &in_use.strings);
        for ((index, note), place) in unplaced.into_iter().zip(to_fret).zip(shape) {
            let alone = || cheapest_shape(self, &[note], &StringUses::default())[0];
            notes[index].marks.style.place = place.or(note.stays).or_else(alone);
        }
        for index in chord {
            let before = in_use.before.and_then(|before| before.place());
            let shift = self.shift_to(&notes[*index], before);
            notes[*index].marks.style.shift = shift;
        }
    }

    /// How many frets the fretting finger moves along its string to a placed note from the place of the note before: none
    /// from or to an open string, and none where the string itself takes the finger there, by a slide or a slur.
    fn shift_to(&self, note: &NoteToPlace, before: Option<LanePlace>) -> i8 {
        let style = note.marks.style;
        let is_connected =
            style.slid || self.techniques.has(style.techniques, GuitarTechnique::Legato);
        let is_fretted = |place: &LanePlace| place.position() > self.capo;
        let places = style.place.filter(is_fretted).zip(before.filter(is_fretted));
        places
            .filter(|(place, before)| place.lane() == before.lane() && !is_connected)
            .map_or(0, |(place, before)| (place.position() - before.position()) as i8)
    }

    /// The place a note has by its techniques or by the note before it, whatever the hand's shape: a harmonic on a free
    /// string whose open length sounds it; a note slurred from the note before and a note it glides into on its string,
    /// and a tapped note on the string whose last note it follows or whose line it starts, where that reaches it and none
    /// of the notes that start now is on it.
    fn own_place(&self, note: &NoteToPlace, in_use: &StringsInUse) -> Option<LanePlace> {
        let marked = note.marks.style.techniques;
        let natural = self.techniques.has(marked, GuitarTechnique::Harmonic);
        let natural = natural.then(|| self.natural_harmonic(note.pitch, in_use)).flatten();
        let slid = in_use.slid.map(|place| place.lane());
        let follows = if self.techniques.has(marked, GuitarTechnique::Legato) {
            in_use.before.and_then(|before| before.place()).map(|place| place.lane())
        } else if self.is_tapped(note) {
            slid.or_else(|| self.followed_string(note, in_use)).or(in_use.line)
        } else {
            slid
        };
        let follows = follows.filter(|string| !in_use.is_placed_on(*string));
        let NoteToFret { pitch, lowest, .. } = self.note_to_fret(note);
        natural.or_else(|| self.on_string(follows?, pitch, lowest))
    }

    /// Whether a tapping finger plays a note.
    fn is_tapped(&self, note: &NoteToPlace) -> bool {
        self.taps_all || self.techniques.has(note.marks.style.techniques, GuitarTechnique::Tap)
    }

    /// What the hand frets to play a note: its pitch, or for a squeal, where a string reaches it, two octaves below,
    /// where the pinched harmonic sounds it; never open where a technique needs a fret.
    fn note_to_fret(&self, note: &NoteToPlace) -> NoteToFret {
        let marked = note.marks.style.techniques;
        let needs_a_fret = self.taps_all || self.techniques.needs_a_fret(marked);
        let lowest = if needs_a_fret { FIRST_FRET } else { 0 };
        let pinched = note.pitch - squeal_semitones();
        let is_reached = |pitch: i64| {
            (0..self.tuning.strings()).any(|string| self.on_string(string, pitch, lowest).is_some())
        };
        let is_pinched =
            self.techniques.has(marked, GuitarTechnique::Squeal) && is_reached(pinched);
        let pitch = if is_pinched { pinched } else { note.pitch };
        NoteToFret { pitch, lowest, is_tapped: self.is_tapped(note), stays: note.stays }
    }

    /// The open place of a free string whose open length sounds a pitch as a natural harmonic, the lowest partial
    /// winning, as the clearest; none where no free string does.
    fn natural_harmonic(&self, pitch: i64, in_use: &StringsInUse) -> Option<LanePlace> {
        let open = self.open_strings();
        let free = (0..self.tuning.strings()).filter(|string| in_use.is_free(*string));
        let partials =
            free.filter_map(|string| Some((harmonic_partial(pitch - open[string])?, string)));
        let (_, string) = partials.min()?;
        Some(LanePlace::new(string, self.capo))
    }

    /// The place of a pitch on a string, where the string reaches it at a lowest fret above the capo or higher.
    pub(super) fn on_string(&self, string: usize, pitch: i64, lowest: i64) -> Option<LanePlace> {
        let open = self.tuning.open_strings().get(string)? + self.capo;
        let fret = pitch - open;
        let reached = (lowest..=HIGHEST_FRET - self.capo).contains(&fret);
        reached.then_some(LanePlace::new(string, fret + self.capo))
    }

    /// How many frets a place's fret is outside the hand's reach.
    pub(super) fn distance(&self, fret: i64) -> i64 {
        let above_capo = fret - self.capo;
        (self.position - above_capo).max(above_capo - (self.position + REACH)).max(0)
    }

    /// The notes the strings sound with nothing fretted: the tuning's open strings raised by the capo, lowest first.
    pub fn open_strings(&self) -> Vec<i64> {
        self.tuning.open_strings().iter().map(|open| open + self.capo).collect()
    }

    /// The places of notes that sound together, alone, in the order given, each on a string of its own where the strings
    /// allow: none for a note no string reaches.
    pub fn places_of(&self, pitches: &[i64]) -> Vec<Option<LanePlace>> {
        let (start, end) = (Rational::ZERO, Rational::whole(1));
        let to_place = |pitch: &i64| {
            let marks = NoteMarks::default();
            NoteToPlace { start, end, written: start, pitch: *pitch, marks, stays: None }
        };
        let mut notes: Vec<NoteToPlace> = pitches.iter().map(to_place).collect();
        self.place_notes(&mut notes);
        notes.iter().map(NoteToPlace::place).collect()
    }
}

/// Whether a string whose note has ended is stopped by a later note on another string: one a step from it, which it
/// would clash with; or one fretted beyond the hand's reach from it, so that the hand has moved and its finger has left
/// the string. An open string has no finger to leave it.
pub(crate) fn is_string_stopped_by(earlier: &PlacedNote, later: &PlacedNote) -> bool {
    is_step(earlier.pitch, later.pitch)
        || is_out_of_reach(earlier.place.position(), later.place.position())
}

/// Whether two pitches are a half step or a whole step apart, in any octaves.
fn is_step(one: f64, other: f64) -> bool {
    let apart = ((one - other).round() as i64).rem_euclid(HALF_STEPS_PER_OCTAVE);
    let nearest = apart.min(HALF_STEPS_PER_OCTAVE - apart);
    (1..=WHOLE_STEP).contains(&nearest)
}

/// Whether two frets, neither of them an open string, are too far apart for a hand in one place.
fn is_out_of_reach(one: i64, other: i64) -> bool {
    one > 0 && other > 0 && (one - other).abs() > REACH
}

#[cfg(test)]
mod tests {
    use super::super::touches::{BASS_TECHNIQUES, BEND, ELECTRIC_TECHNIQUES};
    use super::*;
    use crate::synth::note_details::Techniques;

    const MIDDLE_C: i64 = 60;
    const LOW_E: usize = 0;
    const A_STRING: usize = 1;
    const D_STRING: usize = 2;
    const G_STRING: usize = 3;
    const B_STRING: usize = 4;
    const HIGH_E: usize = 5;
    /// Sixteenths in a whole note.
    const SIXTEENTHS: i128 = 16;

    fn hand(position: i64) -> FrettingHand {
        FrettingHand {
            tuning: OpenTuning::Standard,
            capo: 0,
            position,
            techniques: TechniqueSlots::ELECTRIC,
            taps_all: false,
        }
    }

    /// A note of a pitch from one step to another, counted in sixteenths.
    fn note(start: i128, end: i128, pitch: i64) -> NoteToPlace {
        let step = Rational::new(1, SIXTEENTHS);
        let (start, end) = (step * Rational::whole(start), step * Rational::whole(end));
        let marks = NoteMarks::default();
        NoteToPlace { start, end, written: start, pitch, marks, stays: None }
    }

    /// The places the hand at a position gives a list of notes.
    fn placed(position: i64, mut notes: Vec<NoteToPlace>) -> Vec<Option<LanePlace>> {
        hand(position).place_notes(&mut notes);
        notes.iter().map(NoteToPlace::place).collect()
    }

    /// The place the hand at a position gives one note of a pitch with techniques, alone.
    fn alone(position: i64, pitch: i64, techniques: Techniques) -> Option<LanePlace> {
        let mut played = note(0, 1, pitch);
        played.marks.style.techniques = techniques;
        placed(position, vec![played])[0]
    }

    #[test]
    fn middle_c_at_position_0_is_on_the_b_string_at_the_first_fret() {
        let first_fret = 1;
        let place = alone(0, MIDDLE_C, Techniques::default());
        assert_eq!(place, Some(LanePlace::new(B_STRING, first_fret)));
    }

    #[test]
    fn middle_c_at_position_7_is_on_the_d_string_at_the_tenth_fret() {
        let (position, tenth_fret) = (7, 10);
        let place = alone(position, MIDDLE_C, Techniques::default());
        assert_eq!(place, Some(LanePlace::new(D_STRING, tenth_fret)));
    }

    #[test]
    fn an_open_string_is_played_at_position_0() {
        let open_g = 55;
        let place = alone(0, open_g, Techniques::default());
        assert_eq!(place, Some(LanePlace::new(G_STRING, 0)));
    }

    #[test]
    fn a_bent_note_is_never_played_on_an_open_string() {
        let (open_g, fifth_fret) = (55, 5);
        let bent = Techniques::default().with(BEND);
        assert_eq!(alone(0, open_g, bent), Some(LanePlace::new(D_STRING, fifth_fret)));
    }

    #[test]
    fn above_position_0_a_note_an_open_string_plays_is_fretted_on_the_string_below() {
        let (high_e, position, fifth_fret) = (64, 5, 5);
        let place = alone(position, high_e, Techniques::default());
        assert_eq!(place, Some(LanePlace::new(B_STRING, fifth_fret)));
    }

    #[test]
    fn where_two_strings_reach_a_note_the_lower_fret_wins() {
        let b_below_middle_c = 59;
        let place = alone(0, b_below_middle_c, Techniques::default());
        assert_eq!(place, Some(LanePlace::new(B_STRING, 0)));
    }

    #[test]
    fn a_tune_climbing_past_position_0_goes_up_the_thinnest_string() {
        let (high_c, eighth_fret) = (72, 8);
        let place = alone(0, high_c, Techniques::default());
        assert_eq!(place, Some(LanePlace::new(HIGH_E, eighth_fret)));
    }

    #[test]
    fn a_note_below_the_lowest_string_has_no_place() {
        let below_low_e = 39;
        assert_eq!(alone(0, below_low_e, Techniques::default()), None);
    }

    #[test]
    fn a_note_above_the_highest_fret_has_no_place() {
        let above_the_highest_fret = STANDARD_STRINGS[HIGH_E] + HIGHEST_FRET + 1;
        assert_eq!(alone(0, above_the_highest_fret, Techniques::default()), None);
    }

    #[test]
    fn standard_tuning_plays_from_the_open_low_e_to_the_high_e_strings_highest_fret() {
        let (low_e, high_d) = (40, 86);
        assert_eq!(OpenTuning::Standard.range(), low_e..=high_d);
    }

    /// The hand of a bass tuning at Position 0.
    fn bass_hand(tuning: OpenTuning) -> FrettingHand {
        FrettingHand {
            tuning,
            capo: 0,
            position: 0,
            techniques: TechniqueSlots::new(BASS_TECHNIQUES),
            taps_all: false,
        }
    }

    #[test]
    fn a_five_string_bass_plays_its_low_b_on_the_b_string_and_a_four_string_cannot() {
        let low_b = 23;
        let five = bass_hand(OpenTuning::FiveString).places_of(&[low_b]);
        assert_eq!(five, vec![Some(LanePlace::new(0, 0))]);
        assert_eq!(bass_hand(OpenTuning::FourString).places_of(&[low_b]), vec![None]);
    }

    /// A bass's open strings: the low B, E, D of drop D, and its highest, G; how many strings a four-string and a
    /// five-string bass have.
    const BASS_LOW_B: i64 = 23;
    const BASS_LOW_E: i64 = 28;
    const BASS_LOW_D: i64 = 26;
    const BASS_G: i64 = 43;
    const FOUR: usize = 4;
    const FIVE: usize = 5;

    #[test]
    fn each_bass_tuning_has_its_own_count_of_strings_and_range() {
        let top = BASS_G + HIGHEST_FRET;
        assert_eq!(OpenTuning::FourString.strings(), FOUR);
        assert_eq!(OpenTuning::FourString.range(), BASS_LOW_E..=top);
        assert_eq!(OpenTuning::FourStringDropD.range(), BASS_LOW_D..=top);
        assert_eq!(OpenTuning::FiveString.strings(), FIVE);
        assert_eq!(OpenTuning::FiveString.range(), BASS_LOW_B..=top);
    }

    #[test]
    fn a_four_note_chord_on_a_four_string_bass_takes_all_four_strings() {
        let open_strings = OpenTuning::FourString.open_strings();
        let places = bass_hand(OpenTuning::FourString).places_of(open_strings);
        let strings: Vec<usize> = places.iter().flatten().map(|place| place.lane()).collect();
        assert_eq!(strings, (0..FOUR).collect::<Vec<usize>>());
    }

    #[test]
    fn a_note_a_glide_runs_into_on_the_same_string_is_marked_slid() {
        let (low_a, b, third_step) = (57, 59, 2);
        let mut gliding = note(0, 1, low_a);
        gliding.marks.glide = true;
        let mut notes = vec![gliding, note(1, third_step, b)];
        hand(0).place_notes(&mut notes);
        assert!(!notes[0].marks.style.slid);
        assert!(notes[1].marks.style.slid);
    }

    #[test]
    fn a_drop_tuning_plays_down_to_its_dropped_string() {
        let low_d = 38;
        assert_eq!(*OpenTuning::DropD.range().start(), low_d);
    }

    #[test]
    fn a_hand_written_chord_plays_each_note_on_a_string_of_its_own_within_the_hands_reach() {
        let position = 3;
        let c_major_barre = [48, 55, 60, 64, 67];
        let chord = c_major_barre.iter().map(|pitch| note(0, 1, *pitch)).collect();
        let places: Vec<LanePlace> = placed(position, chord).into_iter().flatten().collect();
        let mut strings: Vec<usize> = places.iter().map(|place| place.lane()).collect();
        strings.sort_unstable();
        strings.dedup();
        assert_eq!(strings.len(), c_major_barre.len(), "{places:?}");
        let reached = |place: &LanePlace| hand(position).distance(place.position()) == 0;
        assert!(places.iter().all(reached), "{places:?}");
    }

    /// The same hand where every note is tapped.
    fn tapping_hand(position: i64) -> FrettingHand {
        FrettingHand { taps_all: true, ..hand(position) }
    }

    /// Where a hand plays keys pressed one after another, every one of them still down: each note's string and fret.
    fn pressed(hand: FrettingHand, pitches: &[i64]) -> Vec<(usize, i64)> {
        let mut down: Vec<NoteToPlace> = Vec::new();
        for pitch in pitches {
            let (second, end) = (1, 2);
            let mut keys: Vec<NoteToPlace> =
                down.iter().map(|key| NoteToPlace { start: Rational::ZERO, ..*key }).collect();
            keys.push(note(second, end, *pitch));
            hand.place_notes(&mut keys);
            down = keys;
        }
        frets_of(&down)
    }

    /// Where a hand plays notes written a step after another, each lasting so many steps, or until the last has ended.
    fn written(hand: FrettingHand, pitches: &[i64], lasts: Option<i128>) -> Vec<(usize, i64)> {
        let end = pitches.len() as i128;
        let ends = |step: i128| lasts.map_or(end, |steps| step + steps);
        let mut notes: Vec<NoteToPlace> =
            (0..end).zip(pitches).map(|(step, pitch)| note(step, ends(step), *pitch)).collect();
        hand.place_notes(&mut notes);
        frets_of(&notes)
    }

    /// Where a hand plays chords written a step after another, each ending as the next starts.
    fn written_chords(hand: FrettingHand, chords: &[&[i64]]) -> Vec<(usize, i64)> {
        let chord = |(step, pitches): (i128, &&[i64])| -> Vec<NoteToPlace> {
            pitches.iter().map(|pitch| note(step, step + 1, *pitch)).collect()
        };
        let mut notes: Vec<NoteToPlace> = (0..).zip(chords).flat_map(chord).collect();
        hand.place_notes(&mut notes);
        frets_of(&notes)
    }

    /// The string and the fret of each placed note.
    fn frets_of(notes: &[NoteToPlace]) -> Vec<(usize, i64)> {
        let place = |note: &NoteToPlace| note.place().expect("a string reaches it");
        notes.iter().map(place).map(|place| (place.lane(), place.position())).collect()
    }

    /// C major, D minor and E major, three notes each around middle C, and where the hand at the fifth fret plays them:
    /// each note on the string of the chord before's, the shape moved up.
    const THREE_CHORDS: [i64; 9] = [60, 64, 67, 62, 65, 69, 64, 68, 71];
    const THREE_SHAPES: [(usize, i64); 9] = [
        (G_STRING, 5),
        (B_STRING, 5),
        (HIGH_E, 3),
        (G_STRING, 7),
        (B_STRING, 6),
        (HIGH_E, 5),
        (G_STRING, 9),
        (B_STRING, 9),
        (HIGH_E, 7),
    ];
    const FIFTH_FRET: i64 = 5;
    /// How many notes each of those chords has.
    const TRIAD: usize = 3;

    #[test]
    fn chords_that_ring_into_each_other_move_the_hands_shape_up_the_same_strings() {
        assert_eq!(pressed(hand(FIFTH_FRET), &THREE_CHORDS), THREE_SHAPES, "as keys");
        assert_eq!(written(hand(FIFTH_FRET), &THREE_CHORDS, None), THREE_SHAPES, "as steps");
        let chords: Vec<&[i64]> = THREE_CHORDS.chunks(TRIAD).collect();
        assert_eq!(written_chords(hand(FIFTH_FRET), &chords), THREE_SHAPES, "as chords");
    }

    #[test]
    fn a_close_chord_at_the_nut_is_one_shape_up_the_neck_and_its_keys_one_by_one_share_a_string() {
        let c_major = &THREE_CHORDS[..TRIAD];
        assert_eq!(written_chords(hand(0), &[c_major]), THREE_SHAPES[..TRIAD]);
        let expected = [(B_STRING, 1), (HIGH_E, 0), (HIGH_E, 3)];
        assert_eq!(pressed(hand(0), c_major), expected);
    }

    /// A chord's notes by MIDI number, the hand's positions it is played at, and its shape there: the letter of each
    /// note's string, the lowest E and the highest e, and its fret.
    type ChordShape = (&'static [i64], &'static [i64], &'static str);

    /// The common chords in the shapes that players use, beside the nut and up the neck, and close chords, which have no
    /// open string among the stopped ones.
    const CHORD_SHAPES: &[ChordShape] = &[
        (&[40, 47, 52, 56, 59, 64], &[0, 3, 5, 7], "E0 A2 D2 G1 B0 e0"),
        (&[40, 47, 52, 55, 59, 64], &[0, 3, 5, 7], "E0 A2 D2 G0 B0 e0"),
        (&[45, 52, 57, 61, 64], &[0], "A0 D2 G2 B2 e0"),
        (&[45, 52, 57, 61, 64], &[3, 5, 7], "E5 A7 D7 G6 B5"),
        (&[45, 52, 57, 60, 64], &[0], "A0 D2 G2 B1 e0"),
        (&[45, 52, 57, 60, 64], &[3, 5, 7], "E5 A7 D7 G5 B5"),
        (&[50, 57, 62, 66], &[0], "D0 G2 B3 e2"),
        (&[50, 57, 62, 66], &[3, 5], "A5 D7 G7 B7"),
        (&[50, 57, 62, 66], &[7], "E10 D7 G7 B7"),
        (&[50, 57, 62, 65], &[0], "D0 G2 B3 e1"),
        (&[50, 57, 62, 65], &[3, 5], "A5 D7 G7 B6"),
        (&[50, 57, 62, 65], &[7], "E10 D7 G7 B6"),
        (&[43, 47, 50, 55, 59, 67], &[0, 3, 5, 7], "E3 A2 D0 G0 B0 e3"),
        (&[48, 52, 55, 60, 64], &[0, 3], "A3 D2 G0 B1 e0"),
        (&[48, 52, 55, 60, 64], &[5, 7], "E8 A7 D5 G5 B5"),
        (&[41, 48, 53, 57, 60, 65], &[0, 3, 5, 7], "E1 A3 D3 G2 B1 e1"),
        (&[43, 50, 55, 59, 62, 67], &[0, 3, 5, 7], "E3 A5 D5 G4 B3 e3"),
        (&[45, 52, 57, 61, 64, 69], &[0, 3, 5, 7], "E5 A7 D7 G6 B5 e5"),
        (&[47, 54, 59, 62, 66], &[0], "A2 D4 G4 B3 e2"),
        (&[47, 54, 59, 62, 66], &[3, 5, 7], "E7 A9 D9 G7 B7"),
        (&[48, 55, 60, 64, 67], &[0, 3], "A3 D5 G5 B5 e3"),
        (&[48, 55, 60, 64, 67], &[5, 7], "E8 A10 D10 G9 B8"),
        (&[40, 47, 52], &[0, 3, 5, 7], "E0 A2 D2"),
        (&[45, 52, 57], &[0], "A0 D2 G2"),
        (&[45, 52, 57], &[3, 5, 7], "E5 A7 D7"),
        (&[43, 50, 55], &[0], "E3 D0 G0"),
        (&[43, 50, 55], &[3, 5, 7], "E3 A5 D5"),
        (&[48, 55, 60], &[0], "A3 G0 B1"),
        (&[48, 55, 60], &[3], "A3 D5 G5"),
        (&[48, 55, 60], &[5], "E8 D5 G5"),
        (&[48, 55, 60], &[7], "E8 A10 D10"),
        (&[45, 52, 55, 61, 64], &[0], "A0 D2 G0 B2 e0"),
        (&[45, 52, 55, 61, 64], &[3, 5, 7], "E5 A7 D5 G6 B5"),
        (&[60, 64, 67, 71], &[0, 3, 5, 7], "D10 G9 B8 e7"),
        (&[57, 60, 64, 67], &[0, 3, 5, 7], "D7 G5 B5 e3"),
        (&[59, 67], &[0], "B0 e3"),
        (&[59, 67], &[3], "G4 e3"),
        (&[59, 67], &[5, 7], "D9 B8"),
        (&[57, 69], &[0], "G2 e5"),
        (&[57, 69], &[3, 5], "D7 e5"),
        (&[57, 69], &[7], "D7 B10"),
        (&[60, 64, 67], &[0, 3, 5], "G5 B5 e3"),
        (&[60, 64, 67], &[7], "D10 G9 B8"),
        (&[62, 65, 69], &[0, 3, 5, 7], "G7 B6 e5"),
        (&[64, 68, 71], &[0, 3, 5, 7], "G9 B9 e7"),
    ];

    /// The string and the fret of each note of a chord's shape.
    fn places_in(shape: &str) -> Vec<(usize, i64)> {
        let place = |note: &str| {
            let (string, fret) = note.split_at(1);
            let index = "EADGBe".find(string).expect("a string's letter");
            (index, fret.parse().expect("a fret"))
        };
        shape.split_whitespace().map(place).collect()
    }

    #[test]
    fn a_chord_is_the_shape_players_use_at_the_nut_and_up_the_neck() {
        for (chord, positions, shape) in CHORD_SHAPES {
            for position in *positions {
                let played = written_chords(hand(*position), &[chord]);
                assert_eq!(played, places_in(shape), "{chord:?} at fret {position}");
            }
        }
    }

    #[test]
    fn a_tune_over_an_open_string_that_rings_stays_where_the_hand_is() {
        let tune_over_low_e = [40, 62, 64, 67, 69];
        let places = pressed(hand(FIFTH_FRET), &tune_over_low_e);
        assert_eq!(places, places_in("E0 G7 B5 e3 e5"));
    }

    #[test]
    fn a_note_joins_the_notes_that_sound_on_a_string_of_its_own_within_the_hands_reach() {
        let (low_g, high_c) = (43, 72);
        let bass_and_tune = pressed(hand(0), &[low_g, high_c]);
        assert_eq!(bass_and_tune, places_in("E3 e8"), "the bass goes on");
        let broken_chord = [45, 52, 57, MIDDLE_C, 64];
        let expected = [(A_STRING, 0), (D_STRING, 2), (G_STRING, 2), (B_STRING, 1), (HIGH_E, 0)];
        assert_eq!(pressed(hand(0), &broken_chord), expected);
        let half_step = pressed(hand(0), &[MIDDLE_C, MIDDLE_C + 1]);
        assert_eq!(half_step, places_in("B1 B2"), "no other string is in reach");
    }

    #[test]
    fn a_tapped_arpeggio_goes_along_one_string_and_a_tapped_chord_lies_under_two_hands() {
        let (arpeggio, frets) = ([69, 72, 76, 81, 84], [5, 8, 12, 17, 20]);
        let one_by_one = written(tapping_hand(FIFTH_FRET), &arpeggio, Some(1));
        assert_eq!(one_by_one, frets.map(|fret| (HIGH_E, fret)));
        let ringing = written(tapping_hand(FIFTH_FRET), &arpeggio, None);
        // No string that is free reaches the third note within the two hands' reach, so the hand takes one that sounds.
        let two_hands = [(HIGH_E, 5), (B_STRING, 13), (HIGH_E, 12), (HIGH_E, 17), (HIGH_E, 20)];
        assert_eq!(ringing, two_hands);
        let wide = [MIDDLE_C, 79];
        let two_hands = [(G_STRING, 5), (HIGH_E, 15)];
        assert_eq!(written_chords(tapping_hand(FIFTH_FRET), &[&wide]), two_hands);
        let picked = written_chords(hand(FIFTH_FRET), &[&wide]);
        assert_ne!(picked[0].0, picked[1].0, "both notes have a string: {picked:?}");
    }

    /// Tapped lines, each its notes one after another, each ending as the next starts, how many sixteenths each lasts,
    /// and its places from the fifth fret, by its strings' letters: a figure of leaps, on one string; a leaping line down,
    /// on the string that plays it all; a scale, across the strings in the hand's place; the figure slow, where the hand
    /// is; one note over and over; and a leap past the highest fret a line stays on its string at.
    const TAPPED_LINES: [(&[i64], i128, &str); 6] = [
        (&[76, 69, 72, 76, 69, 72], 1, "e12 e5 e8 e12 e5 e8"),
        (&[76, 71, 67, 64], 1, "B17 B12 B8 B5"),
        (&[60, 62, 64, 65, 67, 69, 71, 72], 1, "G5 G7 B5 B6 B8 e5 e7 e8"),
        (&[76, 69, 72], 4, "e12 e5 e8"),
        (&[81, 81, 81, 81], 1, "e17 e17 e17 e17"),
        (&[64, 86], 1, "B5 e22"),
    ];

    #[test]
    fn a_fast_tapped_line_of_leaps_goes_along_one_string_and_any_other_across_them() {
        for (pitches, lasts, places) in TAPPED_LINES {
            let line = |step: usize, pitch: &i64| {
                let start = step as i128 * lasts;
                note(start, start + lasts, *pitch)
            };
            let mut notes: Vec<NoteToPlace> =
                pitches.iter().enumerate().map(|(step, pitch)| line(step, pitch)).collect();
            tapping_hand(FIFTH_FRET).place_notes(&mut notes);
            assert_eq!(frets_of(&notes), places_in(places), "{pitches:?}, {lasts} sixteenths each");
        }
    }

    /// A figure of three leaping notes.
    const LEAPS: [i64; 3] = [76, 69, 72];

    #[test]
    fn a_tapped_scale_and_a_slow_tapped_tune_have_the_places_that_a_pick_plays_them_at() {
        let scale = [60, 62, 64, 65, 67, 69, 71, 72];
        let (tapped, picked) = (tapping_hand(FIFTH_FRET), hand(FIFTH_FRET));
        assert_eq!(written(tapped, &scale, Some(1)), written(picked, &scale, Some(1)));
        let quarter = 4;
        let tune = |hand: FrettingHand| {
            let mut notes: Vec<NoteToPlace> = (0..)
                .step_by(quarter)
                .zip(LEAPS)
                .map(|(start, pitch)| note(start, start + quarter as i128, pitch))
                .collect();
            hand.place_notes(&mut notes);
            frets_of(&notes)
        };
        assert_eq!(tune(tapped), tune(picked));
    }

    #[test]
    fn a_tapped_chord_has_one_shape_whatever_came_before_and_no_line_follows_its_strings() {
        let mut triads = THREE_CHORDS.chunks(TRIAD);
        let [c_major, d_minor, e_major] =
            std::array::from_fn(|_| triads.next().expect("three chords"));
        let chords = [c_major, d_minor, c_major, e_major, c_major];
        let shapes = "G5 B5 e3 G7 B6 e5 G5 B5 e3 G9 B9 e7 G5 B5 e3";
        assert_eq!(written_chords(tapping_hand(FIFTH_FRET), &chords), places_in(shapes));
        let then_a_note = [d_minor, &[MIDDLE_C]];
        let places = written_chords(tapping_hand(FIFTH_FRET), &then_a_note);
        assert_eq!(places, places_in("G7 B6 e5 G5"));
    }

    #[test]
    fn a_tapped_tune_stays_on_its_string_over_a_tapped_bass() {
        let (low_a, bar) = (45, SIXTEENTHS);
        let tune = (0..bar).zip(LEAPS.iter().cycle());
        let tune = tune.map(|(step, pitch)| note(step, step + 1, *pitch));
        let mut notes: Vec<NoteToPlace> =
            std::iter::once(note(0, bar, low_a)).chain(tune).collect();
        tapping_hand(FIFTH_FRET).place_notes(&mut notes);
        let places = frets_of(&notes);
        assert_eq!(places[0], (LOW_E, FIFTH_FRET), "the bass");
        let figure = places_in("e12 e5 e8");
        for (step, place) in places[1..].iter().enumerate() {
            assert_eq!(*place, figure[step % figure.len()], "the tune's note {step}");
        }
    }

    #[test]
    fn a_note_after_one_that_has_ended_is_placed_by_its_pitch_alone() {
        let (c, c_sharp) = (MIDDLE_C, MIDDLE_C + 1);
        let (first_fret, second_fret) = (1, 2);
        let third_step = 2;
        let (first, second) = (note(0, 1, c), note(1, third_step, c_sharp));
        let places = placed(0, vec![first, second]);
        let expected = [
            Some(LanePlace::new(B_STRING, first_fret)),
            Some(LanePlace::new(B_STRING, second_fret)),
        ];
        assert_eq!(places, expected);
    }

    /// The techniques of a note marked with one of the electric guitar's.
    fn marked(technique: GuitarTechnique) -> Techniques {
        let slot = ELECTRIC_TECHNIQUES.iter().position(|own| *own == technique);
        Techniques::default().with(slot.expect("the electric guitar plays it"))
    }

    #[test]
    fn a_harmonic_is_played_on_the_open_string_whose_lowest_partial_sounds_it() {
        let (low_a, e_above_middle_c, middle_c) = (57, 64, 60);
        let harmonic = marked(GuitarTechnique::Harmonic);
        assert_eq!(alone(0, low_a, harmonic), Some(LanePlace::new(A_STRING, 0)));
        assert_eq!(alone(0, e_above_middle_c, harmonic), Some(LanePlace::new(A_STRING, 0)));
        let fretted = alone(0, middle_c, Techniques::default());
        assert_eq!(alone(0, middle_c, harmonic), fretted, "no open string sounds middle C");
    }

    #[test]
    fn a_squeal_is_fretted_two_octaves_below_its_pitch_where_a_string_reaches_it() {
        let (high_g, high_c, third_fret) = (79, 72, 3);
        let squeal = marked(GuitarTechnique::Squeal);
        assert_eq!(alone(0, high_g, squeal), Some(LanePlace::new(G_STRING, 0)));
        assert_eq!(alone(0, high_c, squeal), Some(LanePlace::new(A_STRING, third_fret)));
        let below_every_string = OpenTuning::Standard.open_strings()[0] + squeal_semitones() - 1;
        let plain = alone(0, below_every_string, Techniques::default());
        assert_eq!(alone(0, below_every_string, squeal), plain);
    }

    /// A note's pitch and its fret.
    type FrettedPitch = (f64, i64);

    /// Two notes one after the other, and whether the second stops the first one's string.
    const NEXT_NOTES: [(FrettedPitch, FrettedPitch, bool); 9] = [
        ((57.0, 2), (59.0, 0), true),
        ((57.0, 2), (46.0, 1), true),
        ((60.0, 1), (71.0, 0), true),
        ((57.0, 2), (64.0, 0), false),
        ((57.0, 2), (60.0, 1), false),
        ((45.0, 0), (57.0, 2), false),
        ((57.0, 2), (64.0, 7), true),
        ((57.0, 2), (64.0, 6), false),
        ((57.0, 0), (64.0, 9), false),
    ];

    #[test]
    fn a_next_note_stops_a_string_a_step_from_it_or_fretted_out_of_the_hands_reach() {
        let on = |string: usize, (pitch, fret): FrettedPitch| PlacedNote {
            place: LanePlace::new(string, fret),
            pitch,
            ..PlacedNote::default()
        };
        for (earlier, later, stops) in NEXT_NOTES {
            let read = is_string_stopped_by(&on(G_STRING, earlier), &on(B_STRING, later));
            assert_eq!(read, stops, "{earlier:?}, then {later:?}");
        }
    }

    #[test]
    fn a_legato_note_stays_on_the_string_of_the_note_before() {
        let (low_a, high_e) = (57, 64);
        let (second_fret, ninth_fret) = (2, 9);
        let (second_step, third_step) = (1, 2);
        let mut slurred = note(second_step, third_step, high_e);
        slurred.marks.style.techniques = marked(GuitarTechnique::Legato);
        let places = placed(0, vec![note(0, second_step, low_a), slurred]);
        let expected = [
            Some(LanePlace::new(G_STRING, second_fret)),
            Some(LanePlace::new(G_STRING, ninth_fret)),
        ];
        assert_eq!(places, expected);
    }

    #[test]
    fn a_tapped_note_is_never_played_on_an_open_string() {
        let (open_g, fifth_fret) = (55, 5);
        let tapped = marked(GuitarTechnique::Tap);
        assert_eq!(alone(0, open_g, tapped), Some(LanePlace::new(D_STRING, fifth_fret)));
    }

    #[test]
    fn a_note_a_glide_runs_into_stays_on_the_string_it_glides_from() {
        let (low_a, high_e) = (57, 64);
        let (second_fret, ninth_fret) = (2, 9);
        let (third_step, fourth_step) = (2, 3);
        let mut gliding = note(0, third_step, low_a);
        gliding.marks.glide = true;
        let after = note(1, fourth_step, high_e);
        let places = placed(0, vec![gliding, after]);
        let expected = [
            Some(LanePlace::new(G_STRING, second_fret)),
            Some(LanePlace::new(G_STRING, ninth_fret)),
        ];
        assert_eq!(places, expected);
    }

    #[test]
    fn a_note_that_brings_a_place_keeps_it_and_its_string_is_taken() {
        let (low_g, low_c) = (43, 48);
        let third_fret = 3;
        let mut brought = note(0, 1, low_g);
        brought.marks.style.place = Some(LanePlace::new(LOW_E, third_fret));
        let places = placed(0, vec![brought, note(0, 1, low_c)]);
        let expected =
            [Some(LanePlace::new(LOW_E, third_fret)), Some(LanePlace::new(A_STRING, third_fret))];
        assert_eq!(places, expected);
    }

    #[test]
    fn a_clips_notes_are_placed_the_same_whatever_comes_before_them() {
        let tune = [64, 67, 69, 71, 72, 71, 69, 67];
        let second_bar = tune.len() as i128;
        let bar = |first: i128| {
            tune.iter().zip(first..).map(|(pitch, step)| note(step, step + 1, *pitch)).collect()
        };
        let once = placed(0, bar(0));
        let looped: Vec<NoteToPlace> = [bar(0), bar(second_bar)].concat();
        let twice = placed(0, looped);
        assert_eq!(twice[..tune.len()], twice[tune.len()..]);
        assert_eq!(once, twice[..tune.len()]);
    }
}
