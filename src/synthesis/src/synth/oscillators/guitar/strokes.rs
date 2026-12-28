// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the plucking hand moves through time: which way each stroke of a line goes, by its place in time as alternate
//! picking does; and how a hand that plays the strings of a chord reaches them one after another. A pick or a thumb
//! crosses them; of the fingers, the thumb plucks the lowest string and a finger each of the highest three, in one
//! motion whose fingers arrive a little apart.

use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;

use crate::synth::note_details::{as_wait, NoteStyle, NoteToPlace, PickStroke, StrumPlace};

/// From how long between two notes, in whole notes, they are no fast line, and every stroke is a downstroke: a dotted
/// eighth.
pub(crate) const ALTERNATE_FROM: Rational = Rational::from_lowest_terms(3, 16);
/// The beat a hand swings to, in whole notes: a quarter note in every meter.
const BEAT: Rational = Rational::from_lowest_terms(1, 4);
/// How long a finger plucks after the finger or the thumb before it, in seconds.
const FINGER_GAP: f64 = 0.003;
/// How many fingers pluck beside the thumb.
const FINGERS: usize = 3;

/// How a hand crosses the strings of a chord: how long it takes from one string to the next, in seconds, and whether an
/// upstroke crosses them from the highest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Crossing {
    pub(crate) gap: f64,
    pub(crate) has_upstrokes: bool,
}

/// How a hand plays the notes of a chord: every one at once; one after another as it crosses their strings; or by the
/// thumb and the fingers, the thumb crossing the strings that the fingers do not reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ChordSpread {
    Together,
    Crossed(Crossing),
    Fingered { thumb: Crossing },
}

/// A key that joins the strum of the keys pressed just before it: how many strings its own is from the first key's, how
/// many keys were pressed before it, and how long after the first it is pressed, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JoiningKey {
    pub strings_apart: usize,
    pub keys_before: usize,
    pub since_first: f64,
}

impl Crossing {
    /// The place of a string so many strings from the first one the hand crosses.
    fn place(self, strings: usize) -> StrumPlace {
        let crossing = as_wait(self.gap * strings as f64);
        StrumPlace { crossed: strings as u8, crossing, ..StrumPlace::FIRST }
    }
}

impl ChordSpread {
    /// Put the notes of one stroke, each with a place, one after another as the hand reaches their strings.
    fn spread(self, stroke: PickStroke, styles: &mut [&mut NoteStyle]) {
        styles.sort_by_key(|style| string_of(style));
        let strings: Vec<usize> = styles.iter().map(|style| string_of(style)).collect();
        let (Some(lowest), Some(highest)) = (strings.first(), strings.last()) else { return };
        match self {
            ChordSpread::Together => {}
            ChordSpread::Crossed(hand) => {
                let is_up = hand.has_upstrokes && stroke == PickStroke::Up;
                let first = if is_up { *highest } else { *lowest };
                for (style, string) in styles.iter_mut().zip(&strings) {
                    style.strum = hand.place(string.abs_diff(first));
                }
            }
            ChordSpread::Fingered { thumb } => {
                let thumbed = strings.len().saturating_sub(FINGERS).max(1);
                let last = strings[thumbed - 1] - lowest;
                for (index, style) in styles.iter_mut().enumerate() {
                    style.strum = match (index + 1).checked_sub(thumbed) {
                        None | Some(0) => thumb.place(strings[index] - lowest),
                        Some(finger) => StrumPlace {
                            crossed: 0,
                            finger: as_wait(FINGER_GAP * finger as f64),
                            ..thumb.place(last)
                        },
                    };
                }
            }
        }
    }

    /// The place in its strum of a key that joins the keys pressed just before it: as long after the first as the hand
    /// takes to reach its string, less the time that has passed.
    pub(crate) fn joining(self, key: JoiningKey) -> StrumPlace {
        let left = |seconds: f64| as_wait((seconds - key.since_first).max(0.0));
        match self {
            ChordSpread::Together => StrumPlace::FIRST,
            ChordSpread::Crossed(hand) => {
                let crossing = left(hand.gap * key.strings_apart as f64);
                StrumPlace { crossing, ..hand.place(key.strings_apart) }
            }
            ChordSpread::Fingered { .. } => {
                let finger = left(FINGER_GAP * key.keys_before as f64);
                StrumPlace { finger, ..StrumPlace::FIRST }
            }
        }
    }
}

/// The string a style places its note on, the lowest where it has no place.
fn string_of(style: &NoteStyle) -> usize {
    style.place.map_or(0, |place| place.lane())
}

/// Which way the hand moves at each of the written starts of a line, each once and in time order: down where no other
/// start is within `ALTERNATE_FROM`, and on every beat; up where the start is the only one between two beats; else by
/// where it is between them (`stroke_between_beats`).
fn strokes_of(starts: &[Rational]) -> Vec<PickStroke> {
    let mut strokes: Vec<PickStroke> = Vec::with_capacity(starts.len());
    for (index, start) in starts.iter().enumerate() {
        let is_near = |other: Option<&Rational>| {
            other.is_some_and(|other| (*other - *start).abs() < ALTERNATE_FROM)
        };
        let has_neighbor = is_near(index.checked_sub(1).map(|before| &starts[before]))
            || is_near(starts.get(index + 1));
        let is_on_a_beat = (*start / BEAT).is_whole();
        let before = strokes.last().copied();
        strokes.push(if !has_neighbor || is_on_a_beat {
            PickStroke::Down
        } else {
            stroke_between_beats(starts, *start, before)
        });
    }
    strokes
}

/// Which way the hand moves at a start between two beats: it swings at the smallest time between neighboring starts from
/// the one beat to the other, down on the even counts of that time from the beat and up on the odd ones, so that a rest
/// does not turn it over; and the other way than at the start before where the start is on no count of it.
fn stroke_between_beats(
    starts: &[Rational],
    start: Rational,
    before: Option<PickStroke>,
) -> PickStroke {
    let beat = BEAT * Rational::whole((start / BEAT).floor());
    let next_beat = beat + BEAT;
    let inside: Vec<Rational> =
        starts.iter().copied().filter(|other| *other > beat && *other < next_beat).collect();
    if inside.len() == 1 {
        return PickStroke::Up;
    }
    let froms = std::iter::once(&beat).chain(&inside);
    let tos = inside.iter().chain(std::iter::once(&next_beat));
    let gap = froms.zip(tos).map(|(from, to)| *to - *from).min().unwrap_or(BEAT);
    let count = (start - beat) / gap;
    let is_up = if count.is_whole() {
        count.floor().rem_euclid(PAIR as i128) != 0
    } else {
        before == Some(PickStroke::Down)
    };
    if is_up {
        PickStroke::Up
    } else {
        PickStroke::Down
    }
}

/// Every note of a list that has no stroke yet given one by its start as it was written, whatever feel has moved it,
/// notes that start together the same; and the notes of a chord whose stroke none of them brought, each plucked, put one
/// after another as a hand of a spread reaches their strings.
pub(crate) fn stroke_notes(
    spread: ChordSpread,
    notes: &mut [NoteToPlace],
    is_plucked: impl Fn(&NoteStyle) -> bool,
) {
    let mut starts: Vec<Rational> = notes.iter().map(|note| note.written).collect();
    starts.sort_unstable();
    starts.dedup();
    let strokes = strokes_of(&starts);
    let mut in_order: Vec<&mut NoteToPlace> = notes.iter_mut().collect();
    in_order.sort_by_key(|note| note.start);
    for chord in in_order.chunk_by_mut(|one, other| one.start == other.start) {
        let is_brought = |note: &&mut NoteToPlace| note.marks.style.stroke != PickStroke::Unset;
        let is_own = !chord.iter().any(is_brought);
        let stroke = strokes[starts.partition_point(|start| *start < chord[0].written)];
        for note in chord.iter_mut() {
            note.marks.style.stroke = note.marks.style.stroke.or(stroke);
        }
        if is_own && chord.iter().all(|note| is_plucked(&note.marks.style)) {
            let mut styles: Vec<&mut NoteStyle> =
                chord.iter_mut().map(|note| &mut note.marks.style).collect();
            spread.spread(stroke, &mut styles);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::note_details::{LanePlace, NoteMarks};

    /// How much later than written a feel plays a line's notes, each its own of these after another, in thousandths of a
    /// whole note: none, and two feels.
    const ON_TIME: &[i128] = &[0];
    const FEELS: [&[i128]; 3] = [ON_TIME, &[0, 9, 4], &[13, 2, 15]];

    /// Notes written at starts, each a count of a part of a whole note, and played as late as a feel moves each; their
    /// strokes chosen by the placer.
    fn strokes_at(part: i128, counts: &[i128], late: &[i128]) -> Vec<PickStroke> {
        let played_late = 1_000;
        let note = |(count, late): (&i128, &i128)| {
            let written = Rational::new(*count, part);
            let start = written + Rational::new(*late, played_late);
            let end = start + Rational::new(1, part);
            let marks = NoteMarks::default();
            NoteToPlace { start, end, written, pitch: 0, marks, stays: None }
        };
        let mut notes: Vec<NoteToPlace> =
            counts.iter().zip(late.iter().cycle()).map(note).collect();
        stroke_notes(ChordSpread::Together, &mut notes, |_| true);
        notes.iter().map(|note| note.marks.style.stroke).collect()
    }

    use PickStroke::{Down, Up};

    #[test]
    fn a_line_is_picked_down_on_its_beats_and_up_between_them_whatever_its_feel() {
        // Each line's starts in parts of a whole note, the last of them in parts of a sixteenth's third.
        let (quarters, eighths, triplets, sixteenths, both) = (4, 8, 12, 16, 48);
        let cases: &[(i128, &[i128], &[PickStroke])] = &[
            (quarters, &[0, 1, 2, 3], &[Down, Down, Down, Down]),
            (eighths, &[0, 1, 2, 3], &[Down, Up, Down, Up]),
            (triplets, &[0, 2, 3, 5], &[Down, Up, Down, Up]),
            (sixteenths, &[0, 1, 2, 3, 4], &[Down, Up, Down, Up, Down]),
            (sixteenths, &[0, 2, 3, 4, 6, 7], &[Down, Down, Up, Down, Down, Up]),
            (triplets, &[0, 1, 2, 3, 4, 5], &[Down, Up, Down, Down, Up, Down]),
            (both, &[0, 3, 6, 9, 12, 16, 20], &[Down, Up, Down, Up, Down, Up, Down]),
            (eighths, &[0, 1, 4, 5, 7, 8], &[Down, Up, Down, Up, Up, Down]),
            (eighths, &[3], &[Down]),
        ];
        for (part, counts, strokes) in cases {
            for late in FEELS {
                let picked = strokes_at(*part, counts, late);
                assert_eq!(picked, *strokes, "{counts:?} of 1/{part}, late by {late:?}");
            }
        }
    }

    #[test]
    fn the_notes_of_a_chord_are_one_stroke() {
        let (eighths, chord_then_note) = (8, [1, 1, 1, 2]);
        assert_eq!(strokes_at(eighths, &chord_then_note, ON_TIME), [Up, Up, Up, Down]);
    }

    #[test]
    fn a_note_that_brings_a_stroke_is_played_with_it() {
        let mut notes = [NoteToPlace {
            start: Rational::ZERO,
            end: Rational::whole(1),
            written: Rational::ZERO,
            pitch: 0,
            marks: NoteMarks::default(),
            stays: None,
        }];
        notes[0].marks.style.stroke = Up;
        stroke_notes(ChordSpread::Together, &mut notes, |_| true);
        assert_eq!(notes[0].marks.style.stroke, Up);
    }

    /// How long a hand takes to reach a note of a chord, in tenths of a millisecond, and the strings it crosses before.
    type Reached = (u16, u8);

    /// How a hand of a spread reaches each note of a chord on strings, the lowest first, with a stroke.
    fn strummed(spread: ChordSpread, stroke: PickStroke, strings: &[usize]) -> Vec<Reached> {
        let style = |string: &usize| NoteStyle {
            place: Some(LanePlace::new(*string, 0)),
            ..NoteStyle::NONE
        };
        let mut styles: Vec<NoteStyle> = strings.iter().map(style).collect();
        spread.spread(stroke, &mut styles.iter_mut().collect::<Vec<_>>());
        let read =
            |style: &NoteStyle| (style.strum.crossing + style.strum.finger, style.strum.crossed);
        styles.iter().map(read).collect()
    }

    const PICK: Crossing = Crossing { gap: 0.007, has_upstrokes: true };
    const THUMB: Crossing = Crossing { gap: 0.010, has_upstrokes: false };

    const WITH_PICK: ChordSpread = ChordSpread::Crossed(PICK);
    const WITH_THUMB: ChordSpread = ChordSpread::Crossed(THUMB);
    const WITH_FINGERS: ChordSpread = ChordSpread::Fingered { thumb: THUMB };

    /// Chords, each the hand that plays it, its stroke, its strings and how the hand reaches each of them.
    const CHORDS: &[(ChordSpread, PickStroke, &[usize], &[Reached])] = &[
        (WITH_PICK, Down, &[0, 1, 2], &[(0, 0), (70, 1), (140, 2)]),
        (WITH_PICK, Up, &[0, 1, 2], &[(140, 2), (70, 1), (0, 0)]),
        (WITH_PICK, Down, &[0, 5], &[(0, 0), (350, 5)]),
        (WITH_THUMB, Up, &[0, 1], &[(0, 0), (100, 1)]),
        (WITH_FINGERS, Down, &[0, 3, 4, 5], &[(0, 0), (30, 0), (60, 0), (90, 0)]),
        (
            WITH_FINGERS,
            Down,
            &[0, 1, 2, 3, 4, 5],
            &[(0, 0), (100, 1), (200, 2), (230, 0), (260, 0), (290, 0)],
        ),
        (ChordSpread::Together, Down, &[0, 1], &[(0, 0), (0, 0)]),
    ];

    #[test]
    fn a_hand_reaches_the_strings_of_a_chord_one_after_another() {
        for (spread, stroke, strings, expected) in CHORDS {
            assert_eq!(strummed(*spread, *stroke, strings), *expected, "{spread:?} {strings:?}");
        }
    }
}
