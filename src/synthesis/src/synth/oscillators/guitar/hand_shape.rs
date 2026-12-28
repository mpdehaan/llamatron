// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The search for the shape of the hand that plays notes starting together beside the notes that still sound: every
//! way of giving each new note a string that reaches it is tried, a string that sounds included, and the way that costs
//! the hand the least wins. A note joins the sounding shape on a free string within the hand's reach; where none is, it
//! takes the string of a sounding note, as a hand that moves plays that string again; and only where neither reaches it
//! is the hand stretched.

use super::fingering::{FrettingHand, MOST_STRINGS, REACH, STAYED_HIGHEST};
use crate::synth::note_details::LanePlace;

/// How many frets outside the reach of the hand's position a note may be before a chord that has begun to sound is
/// moved to other strings for it.
const FAR_FRETS: i64 = 2;

/// A note the hand is to fret: its pitch, the lowest fret it may be at, whether a tapping finger plays it, and the place
/// it sounds at already, where it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct NoteToFret {
    pub(super) pitch: i64,
    pub(super) lowest: i64,
    pub(super) is_tapped: bool,
    pub(super) stays: Option<LanePlace>,
}

/// A note as it is played on its string: its fret, and whether a tapping finger plays it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FrettedNote {
    pub(super) fret: i64,
    pub(super) is_tapped: bool,
}

/// What a string plays as new notes start: nothing; a note that still sounds, with its place in the order that the
/// sounding notes started in; or one of the new notes, placed already.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum StringUse {
    #[default]
    Free,
    Sounding {
        note: FrettedNote,
        order: usize,
    },
    Placed(FrettedNote),
}

impl StringUse {
    /// The note it plays, where it plays one.
    fn note(self) -> Option<FrettedNote> {
        match self {
            StringUse::Free => None,
            StringUse::Sounding { note, .. } | StringUse::Placed(note) => Some(note),
        }
    }
}

/// What every string plays as new notes start, the lowest string first.
pub(super) type StringUses = [StringUse; MOST_STRINGS];

/// What a way of placing notes costs the hand, the first field that differs deciding between two: the notes left with no
/// string; the frets the shape spans beyond the hand's reach; of a chord with a note that sounds already, the frets by
/// which its notes are far outside the reach of the hand's position, and the sounding notes of it that move to another
/// place, so that one moves only where the chord cannot be played otherwise; the new notes tapped above the highest fret
/// that a tapped line stays on its string at, where a string sounds dull; the sounding notes whose string is taken; the
/// new notes on an open string that is away from the hand; the frets each new note is outside the reach of the hand's
/// position, the lowest note's first, since a player puts that one where the hand is and fits the others to it; the taken
/// notes' places in the order they started in, so that the one that has sounded longest gives way; and the new notes'
/// frets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct ShapeCost {
    left_out: usize,
    beyond_reach: i64,
    far: i64,
    moved: usize,
    tapped_too_high: usize,
    taken: usize,
    opens_away: usize,
    outside_position: [i64; MOST_STRINGS],
    taken_order: usize,
    frets: i64,
}

/// The search as it goes: the hand, the notes to place, what the strings play, the places tried now for the notes so
/// far, and the cheapest way found.
struct ShapeSearch<'a> {
    hand: &'a FrettingHand,
    notes: &'a [NoteToFret],
    strings: &'a StringUses,
    tried: Vec<Option<LanePlace>>,
    best: Option<(ShapeCost, Vec<Option<LanePlace>>)>,
}

/// The places of the cheapest shape for notes, given lowest first, beside what the strings play: none for a note that no
/// string is left for.
pub(super) fn cheapest_shape(
    hand: &FrettingHand,
    notes: &[NoteToFret],
    strings: &StringUses,
) -> Vec<Option<LanePlace>> {
    let mut search = ShapeSearch { hand, notes, strings, tried: Vec::new(), best: None };
    search.place_the_rest();
    search.best.map_or_else(Vec::new, |(_, places)| places)
}

impl ShapeSearch<'_> {
    /// Try every place of the first note not placed yet, with every way of placing the notes after it.
    fn place_the_rest(&mut self) {
        let left_out = self.tried.iter().filter(|place| place.is_none()).count();
        if self.best.as_ref().is_some_and(|(cost, _)| left_out > cost.left_out) {
            return;
        }
        let Some(note) = self.notes.get(self.tried.len()).copied() else {
            return self.weigh_tried();
        };
        for string in 0..self.hand.tuning.strings() {
            let place = self.hand.on_string(string, note.pitch, note.lowest);
            if place.is_some() && self.is_open_to_new(string) {
                self.try_place(place);
            }
        }
        self.try_place(None);
    }

    /// Try one place of the next note, with every way of placing the notes after it.
    fn try_place(&mut self, place: Option<LanePlace>) {
        self.tried.push(place);
        self.place_the_rest();
        self.tried.pop();
    }

    /// Whether a string plays none of the notes that start now.
    fn is_open_to_new(&self, string: usize) -> bool {
        let is_tried = self.tried.iter().flatten().any(|place| place.lane() == string);
        !is_tried && !matches!(self.strings[string], StringUse::Placed(_))
    }

    /// Remember the way tried now where it costs less than every way before it.
    fn weigh_tried(&mut self) {
        let cost = self.cost_of_tried();
        if self.best.as_ref().is_none_or(|(least, _)| cost < *least) {
            self.best = Some((cost, self.tried.clone()));
        }
    }

    /// What the way tried now costs.
    fn cost_of_tried(&self) -> ShapeCost {
        let mut cost = ShapeCost::default();
        let mut shape = *self.strings;
        for (order, (note, place)) in self.notes.iter().zip(&self.tried).enumerate() {
            let Some(place) = place else {
                cost.left_out += 1;
                continue;
            };
            if let StringUse::Sounding { order, .. } = shape[place.lane()] {
                cost.taken += 1;
                cost.taken_order += order;
            }
            let is_too_high = note.is_tapped && place.position() > STAYED_HIGHEST;
            cost.tapped_too_high += usize::from(is_too_high);
            cost.outside_position[order.min(MOST_STRINGS - 1)] +=
                self.hand.distance(place.position());
            cost.frets += place.position();
            let fretted = FrettedNote { fret: place.position(), is_tapped: note.is_tapped };
            shape[place.lane()] = StringUse::Placed(fretted);
        }
        cost.beyond_reach = self.beyond_reach(&shape);
        (cost.far, cost.moved) = self.moves_of_tried();
        cost.opens_away = self.opens_away(&shape);
        cost
    }

    /// Of a chord with a note that sounds already, the frets by which its fretted notes are more than `FAR_FRETS` outside
    /// the reach of the hand's position in the way tried now, together, and how many of the sounding ones it moves; none
    /// of either for any other chord.
    fn moves_of_tried(&self) -> (i64, usize) {
        if self.notes.iter().all(|note| note.stays.is_none()) {
            return (0, 0);
        }
        let fretted = self.tried.iter().flatten().map(|place| place.position());
        let far = fretted
            .filter(|fret| *fret > self.hand.capo)
            .map(|fret| (self.hand.distance(fret) - FAR_FRETS).max(0));
        let sounding = self.notes.iter().zip(&self.tried);
        let moved = sounding.filter(|(note, place)| note.stays.is_some() && note.stays != **place);
        (far.sum(), moved.count())
    }

    /// The new notes on an open string, where any note of the shape is above the frets that a hand at the nut reaches:
    /// beside the nut the open strings are part of the hand's shape, and up the neck one sounds unlike the stopped strings
    /// around it.
    fn opens_away(&self, shape: &StringUses) -> usize {
        let is_away = |note: FrettedNote| note.fret - self.hand.capo > REACH;
        if !shape.iter().filter_map(|string| string.note()).any(is_away) {
            return 0;
        }
        let new = self.tried.iter().flatten();
        new.filter(|place| place.position() <= self.hand.capo).count()
    }

    /// The frets a shape spans beyond the reach of the hand, open strings not counted; of the two hands, where a tapping
    /// finger plays any of it: the least over every way of dividing its frets into a lower and a higher hand's.
    fn beyond_reach(&self, shape: &StringUses) -> i64 {
        let notes: Vec<FrettedNote> = shape.iter().filter_map(|string| string.note()).collect();
        let mut frets: Vec<i64> =
            notes.iter().map(|note| note.fret).filter(|fret| *fret > self.hand.capo).collect();
        frets.sort_unstable();
        if !notes.iter().any(|note| note.is_tapped) {
            return beyond_one_hand(&frets);
        }
        let divided = (0..=frets.len()).map(|at| {
            let (lower, higher) = frets.split_at(at);
            beyond_one_hand(lower) + beyond_one_hand(higher)
        });
        divided.min().unwrap_or(0)
    }
}

/// The frets that frets, in rising order, span beyond one hand's reach.
fn beyond_one_hand(frets: &[i64]) -> i64 {
    match (frets.first(), frets.last()) {
        (Some(lowest), Some(highest)) => (highest - lowest - REACH).max(0),
        _ => 0,
    }
}
