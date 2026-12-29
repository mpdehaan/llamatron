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
use llamatron_math::{MersenneTwister, Rational};
use llamatron_model::file::constants::file_format::DRAW_NAMES;
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::song::draw_settings::{DrawDirection, DIRECTION, SLOTS};
use llamatron_model::objects::song::Draw;

use crate::order::{chosen_move, walk_order};
use crate::units::DRAW_COUNT;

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
    pub(crate) place: i128,
    pub(crate) draws: Vec<usize>,
    pub(crate) resets: Vec<usize>,
}

/// What one step does to the song's draws: the draws it resets, then those it takes.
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
}

impl DrawSlots {
    pub(crate) fn of(draw: &Draw) -> DrawSlots {
        DrawSlots { direction: draw.get(&DIRECTION), slots: draw.own(&SLOTS).unwrap_or_default() }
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
            DrawDirection::Walk(walk) => walk,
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
}

/// The values of every draw through one scene, from what its steps draw.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Timeline {
    start: Values,
    moments: Vec<(Rational, i128)>,
    values: Vec<Values>,
    draws: Option<DrawPositions>,
}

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
        let mut timeline = Timeline { start, moments: Vec::new(), values: Vec::new(), draws: None };
        for change in sorted {
            if let Some(draws) = &mut draws {
                for name in &change.resets {
                    draws.reset(*name);
                }
                for name in &change.draws {
                    values[*name] = draws.draw(*name, chooser);
                }
            }
            timeline.moments.push((change.time, change.place));
            timeline.values.push(values);
        }
        timeline.draws = draws;
        timeline
    }

    /// Every draw's value as a track at a place sees it at a time, after any draw it takes then.
    pub(crate) fn values_at(&self, time: Rational, place: i128) -> Values {
        let found = self.moments.partition_point(|moment| *moment <= (time, place));
        if found == 0 {
            return self.start;
        }
        self.values[found - 1]
    }

    pub(crate) fn end_values(&self) -> Values {
        self.values.last().copied().unwrap_or(self.start)
    }

    pub(crate) fn end_draws(&self) -> Option<&DrawPositions> {
        self.draws.as_ref()
    }
}

/// How a clip's steps meet the draws.
pub(crate) enum DrawAccess {
    /// Played to note what its steps draw: every step sees no value, which doesn't matter, since what a step draws never
    /// depends on a value.
    Recorder { place: i128, changes: RefCell<Vec<StepDrawEvent>> },
    /// A finished clip, reading its scene's timeline.
    Reader { place: i128, timeline: Rc<Timeline> },
}

impl DrawAccess {
    pub(crate) fn is_counting(&self) -> bool {
        matches!(self, DrawAccess::Recorder { .. })
    }

    /// Every change noted, for a clip played to count them.
    pub(crate) fn recorded_changes(&self) -> Vec<StepDrawEvent> {
        match self {
            DrawAccess::Recorder { changes, .. } => changes.borrow().clone(),
            DrawAccess::Reader { .. } => Vec::new(),
        }
    }

    /// The values a step sees at a time in the scene.
    pub(crate) fn at_step(&self, time: Rational) -> Values {
        match self {
            DrawAccess::Reader { timeline, place } => timeline.values_at(time, *place),
            DrawAccess::Recorder { .. } => [0; DRAW_COUNT],
        }
    }

    /// Note the draws a step resets and then takes at a time in the scene, for a clip played to count them.
    pub(crate) fn record_draws(&self, time: Rational, step: &StepDraws) {
        if let DrawAccess::Recorder { place, changes } = self {
            changes.borrow_mut().push(StepDrawEvent {
                time,
                place: *place,
                draws: step.drawn.clone(),
                resets: step.resets.clone(),
            });
        }
    }
}
