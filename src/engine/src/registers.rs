// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's draws as a scene plays. A draw is one process for the
//! whole song, shared by every track, but each track's clip is played on its own. So every clip is first played to note what
//! its steps draw and reset and when; a timeline then draws them in time order, and at one moment in track order, from where
//! the draws stand as the scene starts; and every clip is played again reading it, each step seeing the values at its own
//! moment, after its own draws.

use std::cell::RefCell;
use std::rc::Rc;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::{MersenneTwister, Rational};
use llamatron_model::file::constants::file_format::DRAW_NAMES;
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::song::draw_settings::{
    DrawDirection, CONDITIONS_REDRAW, DIRECTION, SLOTS,
};
use llamatron_model::objects::song::Draw;

use crate::order::{chosen_move, walk_order};
use crate::statements::Statement;
use crate::units::DRAW_COUNT;

/// How far before a track's own change a step takes its draws, and its statements read the values, as numerators over
/// denominators: for the first step of a pass, and for a later one; and how far before a clip's start its resets fall.
const DRAWS_PLACES: ((i128, i128), (i128, i128)) = ((2, 5), (3, 4));
const READS_PLACES: ((i128, i128), (i128, i128)) = ((3, 10), (1, 2));
const CLIP_START_PLACE: (i128, i128) = (9, 10);

/// Every draw's value, in the draws' order.
pub(crate) type Values = [i64; DRAW_COUNT];

/// The place of a draw by its name, AD first.
pub(crate) fn draw_place(name: &str) -> Option<usize> {
    DRAW_NAMES.iter().position(|found| *found == name)
}

/// What one step does to the draws: at a time in its scene, from the track at a place in the song, the draws it takes, each
/// once, and the draws it resets before it draws.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StepDrawEvent {
    pub(crate) time: Rational,
    pub(crate) place: Rational,
    pub(crate) draws: Vec<usize>,
    pub(crate) resets: Vec<usize>,
}

/// What one step does to the song's draws, before its statements read the values: the draws it resets, then those it
/// takes.
#[derive(Clone, Debug, Default)]
pub(crate) struct StepDraws {
    pub(crate) resets: Vec<usize>,
    pub(crate) drawn: Vec<usize>,
}

impl StepDraws {
    /// Whether the step neither resets nor takes a draw.
    pub(crate) fn is_empty(&self) -> bool {
        self.resets.is_empty() && self.drawn.is_empty()
    }
}

/// A draw as the set holds it: its direction and its slots.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DrawSlots {
    direction: DrawDirection,
    slots: Vec<Option<i64>>,
    pub(crate) redraws_in_conditions: bool,
}

impl DrawSlots {
    pub(crate) fn of(draw: &Draw) -> DrawSlots {
        DrawSlots {
            direction: draw.get(&DIRECTION),
            slots: draw.own(&SLOTS).unwrap_or_default(),
            redraws_in_conditions: draw.get(&CONDITIONS_REDRAW),
        }
    }

    pub(crate) fn filled_places(&self) -> Vec<usize> {
        (0..self.slots.len()).filter(|place| self.slots[*place].is_some()).collect()
    }
}

/// Where each of the song's draws stands: how far one that repeats exactly has gone, where one that chooses as it goes is,
/// which slots a serial draw has left this round, and each draw's last slot.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DrawPositions {
    draws: Rc<Vec<DrawSlots>>,
    taken: [Option<usize>; DRAW_COUNT],
    places: [Option<i64>; DRAW_COUNT],
    rounds: [Option<Vec<usize>>; DRAW_COUNT],
    last: [Option<usize>; DRAW_COUNT],
}

impl DrawPositions {
    pub(crate) fn new(draws: Rc<Vec<DrawSlots>>) -> DrawPositions {
        DrawPositions {
            draws,
            taken: [None; DRAW_COUNT],
            places: [None; DRAW_COUNT],
            rounds: Default::default(),
            last: [None; DRAW_COUNT],
        }
    }

    /// Send a draw back to its first slot, or a serial draw to a new round.
    pub(crate) fn reset(&mut self, name: usize) {
        self.taken[name] = None;
        self.places[name] = None;
        self.rounds[name] = None;
    }

    /// Take a draw's next value, by its direction, from the slots that hold one.
    pub(crate) fn draw(&mut self, name: usize, chooser: &mut MersenneTwister) -> i64 {
        let draw = self.draws[name].clone();
        let filled = draw.filled_places();
        if filled.is_empty() {
            return 0;
        }
        let place = filled[self.next_of(name, filled.len(), chooser)];
        self.last[name] = Some(place);
        draw.slots[place].unwrap_or(0)
    }

    /// The place among a draw's filled slots, of a count, that it takes next, by its direction.
    fn next_of(&mut self, name: usize, count: usize, chooser: &mut MersenneTwister) -> usize {
        let DrawPositions { draws, rounds, taken, places, .. } = self;
        let direction = match draws[name].direction {
            DrawDirection::Any | DrawDirection::Walk(StepDirection::Random) => {
                return chooser.randrange_to(count as i128) as usize;
            }
            DrawDirection::Serial => {
                let mut left = rounds[name]
                    .take()
                    .filter(|left| !left.is_empty())
                    .unwrap_or((0..count).collect());
                let next = left.remove(chooser.randrange_to(left.len() as i128) as usize);
                rounds[name] = Some(left);
                return next;
            }
            DrawDirection::Walk(walk) => walk.word(),
        };
        if let Some(order) = walk_order(count, direction) {
            let done = taken[name].unwrap_or(0);
            taken[name] = Some(done + 1);
            return order[done % order.len()];
        }
        let place = match places[name] {
            None => 0,
            Some(place) => (place + chosen_move(direction, chooser)).rem_euclid(count as i64),
        };
        places[name] = Some(place);
        place as usize
    }

    /// Each draw's last value, 0 for one that has drawn nothing yet.
    pub(crate) fn values(&self) -> Values {
        std::array::from_fn(|name| {
            self.last[name].and_then(|place| self.draws[name].slots[place]).unwrap_or(0)
        })
    }

    fn places(&self) -> [Option<usize>; DRAW_COUNT] {
        self.last
    }
}

/// The values of every draw through one scene, from what its steps draw.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Timeline {
    start: Values,
    moments: Vec<(Rational, Rational)>,
    values: Vec<Values>,
    draws: Option<DrawPositions>,
    /// Each moment a draw drew, and where every draw then stood, for the Draws page's lights.
    draw_moments: Vec<(Rational, DrawPlaces)>,
}

/// The slot each of the eight draws last took its value from, None for one that has drawn nothing yet.
pub type DrawPlaces = [Option<usize>; DRAW_COUNT];

impl Timeline {
    /// The timeline the changes make from the values the scene starts with and where its draws stand, None in a song whose
    /// draws hold no value, drawn in time order and at the same time in track order.
    pub(crate) fn new(
        start: Values,
        changes: &[StepDrawEvent],
        chooser: &mut MersenneTwister,
        draws: Option<&DrawPositions>,
    ) -> Timeline {
        let mut sorted: Vec<&StepDrawEvent> = changes.iter().collect();
        sorted.sort_by_key(|change| (change.time, change.place));
        let mut values = start;
        let mut draws = draws.cloned();
        let mut timeline = Timeline {
            start,
            moments: Vec::new(),
            values: Vec::new(),
            draws: None,
            draw_moments: Vec::new(),
        };
        for change in sorted {
            if let Some(draws) = &mut draws {
                for name in &change.resets {
                    draws.reset(*name);
                }
                for name in &change.draws {
                    values[*name] = draws.draw(*name, chooser);
                }
                if !change.draws.is_empty() {
                    timeline.draw_moments.push((change.time, draws.places()));
                }
            }
            timeline.moments.push((change.time, change.place));
            timeline.values.push(values);
        }
        timeline.draws = draws;
        timeline
    }

    /// Every draw's value as a track at a place sees it at a time, after any draw it takes then.
    pub(crate) fn values_at(&self, time: Rational, place: Rational) -> Values {
        let found = self.moments.partition_point(|moment| *moment <= (time, place));
        if found == 0 {
            return self.start;
        }
        self.values[found - 1]
    }

    /// Each moment in the scene at which a draw drew, in whole notes from its start, with where every draw then stood.
    pub(crate) fn draw_moments(&self) -> &[(Rational, DrawPlaces)] {
        &self.draw_moments
    }

    pub(crate) fn end_values(&self) -> Values {
        self.values.last().copied().unwrap_or(self.start)
    }

    pub(crate) fn end_draws(&self) -> Option<&DrawPositions> {
        self.draws.as_ref()
    }
}

/// How far before a track's own change a step takes its draws, and its statements read the values: the first step of a pass
/// after any step before it, and after its own draws.
fn draws_place(first: bool) -> Rational {
    let (first_place, later_place) = DRAWS_PLACES;
    let (numerator, denominator) = if first { first_place } else { later_place };
    Rational::new(numerator, denominator)
}

fn reads_place(first: bool) -> Rational {
    let (first_place, later_place) = READS_PLACES;
    let (numerator, denominator) = if first { first_place } else { later_place };
    Rational::new(numerator, denominator)
}

/// How a clip's steps meet the draws.
pub(crate) enum DrawAccess {
    /// Played to note what its steps draw: every step sees no value, which doesn't matter, since what a step draws never
    /// depends on a value.
    Recorder { place: Rational, changes: RefCell<Vec<StepDrawEvent>> },
    /// A finished clip, reading its scene's timeline.
    Reader { place: Rational, timeline: Rc<Timeline> },
    /// The first guess for a clip a statement can end: played as if no other track drew, keeping the values itself.
    Solo {
        place: Rational,
        changes: RefCell<Vec<StepDrawEvent>>,
        values: RefCell<Values>,
        draws: RefCell<Option<Box<DrawPositions>>>,
        chooser: Rc<RefCell<MersenneTwister>>,
    },
    /// A later guess, deciding whether it goes on from a guess at the scene's timeline.
    Trial { place: Rational, changes: RefCell<Vec<StepDrawEvent>>, timeline: Rc<Timeline> },
}

impl DrawAccess {
    pub(crate) fn is_counting(&self) -> bool {
        !matches!(self, DrawAccess::Reader { .. })
    }

    fn place(&self) -> Rational {
        match self {
            DrawAccess::Recorder { place, .. }
            | DrawAccess::Reader { place, .. }
            | DrawAccess::Solo { place, .. }
            | DrawAccess::Trial { place, .. } => *place,
        }
    }

    fn changes(&self) -> Option<&RefCell<Vec<StepDrawEvent>>> {
        match self {
            DrawAccess::Recorder { changes, .. }
            | DrawAccess::Solo { changes, .. }
            | DrawAccess::Trial { changes, .. } => Some(changes),
            DrawAccess::Reader { .. } => None,
        }
    }

    /// Every change noted, for a clip played to count them.
    pub(crate) fn recorded_changes(&self) -> Vec<StepDrawEvent> {
        self.changes().map(|changes| changes.borrow().clone()).unwrap_or_default()
    }

    /// The values a step sees at a time in the scene.
    pub(crate) fn at_step(&self, time: Rational) -> Values {
        match self {
            DrawAccess::Reader { timeline, place } => timeline.values_at(time, *place),
            _ => [0; DRAW_COUNT],
        }
    }

    /// The values as a step's statements read them, after its own draws and every earlier track's then; None while nothing
    /// is known of them.
    pub(crate) fn before_step(&self, time: Rational, first: bool) -> Option<Values> {
        match self {
            DrawAccess::Recorder { .. } => None,
            DrawAccess::Reader { timeline, place } | DrawAccess::Trial { timeline, place, .. } => {
                Some(timeline.values_at(time, *place - reads_place(first)))
            }
            DrawAccess::Solo { values, .. } => Some(*values.borrow()),
        }
    }

    /// Note the draws a clip resets as it starts.
    pub(crate) fn as_clip_starts(&self, resets: &[usize]) {
        let Some(changes) = self.changes() else {
            return;
        };
        changes.borrow_mut().push(StepDrawEvent {
            time: Rational::ZERO,
            place: self.place() - Rational::new(CLIP_START_PLACE.0, CLIP_START_PLACE.1),
            draws: Vec::new(),
            resets: resets.to_vec(),
        });
        if let DrawAccess::Solo { draws, .. } = self {
            if let Some(draws) = draws.borrow_mut().as_mut() {
                for name in resets {
                    draws.reset(*name);
                }
            }
        }
    }

    /// Note the draws a step resets and then takes at a time in the scene, just before its statements read the values.
    pub(crate) fn before_statements(&self, time: Rational, step: &StepDraws, first: bool) {
        let Some(changes) = self.changes() else {
            return;
        };
        changes.borrow_mut().push(StepDrawEvent {
            time,
            place: self.place() - draws_place(first),
            draws: step.drawn.clone(),
            resets: step.resets.clone(),
        });
        if let DrawAccess::Solo { draws, values, chooser, .. } = self {
            if let Some(draws) = draws.borrow_mut().as_mut() {
                for name in &step.resets {
                    draws.reset(*name);
                }
                for name in &step.drawn {
                    values.borrow_mut()[*name] = draws.draw(*name, &mut chooser.borrow_mut());
                }
            }
        }
    }
}

/// Whether a step's statement holds for the values as the step is reached, which is never while they are not known.
pub(crate) fn holds(statement: &Statement, values: Option<Values>) -> bool {
    values.is_some_and(|values| statement.is_true(&values))
}
